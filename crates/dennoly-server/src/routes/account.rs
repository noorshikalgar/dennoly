//! First-run setup, sign in and out, the user's own profile, and the list of
//! family members (for "paid by").

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::USER_AGENT;
use axum_extra::extract::CookieJar;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;

use crate::auth::{self, CurrentUser};
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

pub const LOCALES: &[&str] = &["en", "hi", "mr"];
pub const THEMES: &[&str] = &["system", "light", "dark", "saffron"];

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))
}

async fn user_count(state: &AppState) -> AppResult<i64> {
    Ok(sqlx::query_scalar("SELECT count(*) FROM users").fetch_one(&state.db).await?)
}

pub async fn setup_status(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let needs_setup = user_count(&state).await? == 0;
    Ok(Json(json!({ "needs_setup": needs_setup, "version": env!("CARGO_PKG_VERSION") })))
}

#[derive(Deserialize)]
pub struct SetupRequest {
    username: String,
    display_name: String,
    password: String,
    #[serde(default)]
    locale: Option<String>,
    #[serde(default)]
    household: Option<String>,
}

pub fn clean_locale(locale: Option<&str>) -> &'static str {
    locale.and_then(|l| LOCALES.iter().find(|x| **x == l).copied()).unwrap_or("en")
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers.get(USER_AGENT).and_then(|v| v.to_str().ok()).map(String::from)
}

/// First-run setup: creates the admin account. Only works while there are
/// no accounts; a second attempt (even at the same moment) is refused.
pub async fn setup(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<SetupRequest>,
) -> AppResult<(CookieJar, Json<MeResponse>)> {
    let username = auth::normalize_username(&req.username)?;
    let display_name = auth::clean_display_name(&req.display_name)?;
    auth::check_password_strength(&req.password)?;
    let household = req.household.as_deref().map(|h| dennoly_core::clean_label(h, 60)).transpose()?;
    let hash = auth::hash_password(req.password).await?;

    let id = new_id();
    let mut tx = state.db.begin().await?;
    // One statement: it inserts only while the table is empty, so two setups
    // racing each other cannot both create an admin.
    let created = sqlx::query(
        "INSERT INTO users (id, username, display_name, password_hash, role, locale, avatar_color, created_at)
         SELECT ?, ?, ?, ?, 'admin', ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM users)",
    )
    .bind(&id)
    .bind(&username)
    .bind(&display_name)
    .bind(&hash)
    .bind(clean_locale(req.locale.as_deref()))
    .bind(auth::avatar_color(&username))
    .bind(now_ms())
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if created == 0 {
        return Err(AppError::Conflict("setup is already complete".into()));
    }
    if let Some(name) = household {
        sqlx::query("INSERT INTO settings (key, value) VALUES ('household', ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value")
            .bind(name)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    let cookie = auth::start_session(&state, &id, user_agent(&headers)).await?;
    let me = me_for(&state, &id).await?;
    Ok((jar.add(cookie), Json(me)))
}

#[derive(Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> AppResult<(CookieJar, Json<MeResponse>)> {
    let username = req.username.trim().to_lowercase();
    if state.login_locked(&username) {
        return Err(AppError::TooManyRequests);
    }
    let row: Option<(String, String, Option<i64>)> =
        sqlx::query_as("SELECT id, password_hash, disabled_at FROM users WHERE username = ?")
            .bind(&username)
            .fetch_optional(&state.db)
            .await?;
    // Verify even for unknown users so timing does not reveal who exists.
    let (user_id, hash, disabled) = match row {
        Some((id, hash, disabled)) => (Some(id), hash, disabled.is_some()),
        None => (None, auth::DUMMY_HASH.to_string(), false),
    };
    let ok = auth::verify_password(req.password, hash).await?;
    match user_id {
        Some(id) if ok && !disabled => {
            state.clear_login_failures(&username);
            let cookie = auth::start_session(&state, &id, user_agent(&headers)).await?;
            let me = me_for(&state, &id).await?;
            Ok((jar.add(cookie), Json(me)))
        }
        _ => {
            state.record_login_failure(&username);
            Err(AppError::bad("wrong username or password"))
        }
    }
}

pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> AppResult<(CookieJar, Json<Value>)> {
    auth::end_session(&state, &jar).await?;
    Ok((jar.add(auth::clear_cookie(&state)), Json(json!({ "ok": true }))))
}

#[derive(Serialize)]
pub struct MeResponse {
    #[serde(flatten)]
    pub user: CurrentUser,
    pub household: Option<String>,
    pub currency: String,
    /// The welcome tour has been seen (or skipped).
    pub tour_seen: bool,
    /// The getting-started checklist was put away.
    pub checklist_hidden: bool,
}

pub async fn me_for(state: &AppState, user_id: &str) -> AppResult<MeResponse> {
    let user: CurrentUser = sqlx::query_as(
        "SELECT id, username, display_name, role, locale, theme, avatar_color, '' AS session_id FROM users WHERE id = ?",
    )
    .bind(user_id)
    .fetch_one(&state.db)
    .await?;
    let household: Option<String> =
        sqlx::query_scalar("SELECT value FROM settings WHERE key = 'household'").fetch_optional(&state.db).await?;
    let currency: String = sqlx::query_scalar("SELECT value FROM settings WHERE key = 'currency'")
        .fetch_optional(&state.db)
        .await?
        .unwrap_or_else(|| "INR".into());
    let (tour, checklist): (Option<i64>, Option<i64>) =
        sqlx::query_as("SELECT tour_seen_at, checklist_hidden_at FROM users WHERE id = ?").bind(user_id).fetch_one(&state.db).await?;
    Ok(MeResponse { user, household, currency, tour_seen: tour.is_some(), checklist_hidden: checklist.is_some() })
}

pub async fn me(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<MeResponse>> {
    Ok(Json(me_for(&state, &user.id).await?))
}

#[derive(Deserialize)]
pub struct UpdateMe {
    display_name: Option<String>,
    locale: Option<String>,
    theme: Option<String>,
    /// true: the tour is done; false: show it again.
    tour_seen: Option<bool>,
    checklist_hidden: Option<bool>,
}

pub async fn update_me(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<UpdateMe>,
) -> AppResult<Json<MeResponse>> {
    if let Some(locale) = &req.locale {
        if !LOCALES.contains(&locale.as_str()) {
            return Err(AppError::bad("unsupported language"));
        }
    }
    if let Some(theme) = &req.theme {
        if !THEMES.contains(&theme.as_str()) {
            return Err(AppError::bad("unknown theme"));
        }
    }
    let name = req.display_name.as_deref().map(auth::clean_display_name).transpose()?;
    sqlx::query(
        "UPDATE users SET display_name = coalesce(?, display_name), locale = coalesce(?, locale),
             theme = coalesce(?, theme) WHERE id = ?",
    )
    .bind(name)
    .bind(req.locale)
    .bind(req.theme)
    .bind(&user.id)
    .execute(&state.db)
    .await?;
    let now = crate::db::now_ms();
    if let Some(seen) = req.tour_seen {
        sqlx::query("UPDATE users SET tour_seen_at = ? WHERE id = ?").bind(seen.then_some(now)).bind(&user.id).execute(&state.db).await?;
    }
    if let Some(hidden) = req.checklist_hidden {
        sqlx::query("UPDATE users SET checklist_hidden_at = ? WHERE id = ?")
            .bind(hidden.then_some(now))
            .bind(&user.id)
            .execute(&state.db)
            .await?;
    }
    Ok(Json(me_for(&state, &user.id).await?))
}

#[derive(Deserialize)]
pub struct ChangePassword {
    current: String,
    new: String,
}

/// Changes the password and signs out every other device.
pub async fn change_password(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<ChangePassword>,
) -> AppResult<Json<Value>> {
    auth::check_password_strength(&req.new)?;
    if state.login_locked(&user.username) {
        return Err(AppError::TooManyRequests);
    }
    let hash: String =
        sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?").bind(&user.id).fetch_one(&state.db).await?;
    if !auth::verify_password(req.current, hash).await? {
        state.record_login_failure(&user.username);
        return Err(AppError::bad("current password is wrong"));
    }
    let new_hash = auth::hash_password(req.new).await?;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?").bind(new_hash).bind(&user.id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM sessions WHERE user_id = ? AND id <> ?")
        .bind(&user.id)
        .bind(&user.session_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Serialize, FromRow)]
pub struct Member {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub avatar_color: String,
}

/// The family's members, for "paid by" and avatars.
pub async fn members(State(state): State<AppState>, _user: CurrentUser) -> AppResult<Json<Vec<Member>>> {
    Ok(Json(
        sqlx::query_as(
            "SELECT id, username, display_name, avatar_color FROM users WHERE disabled_at IS NULL
             ORDER BY display_name COLLATE NOCASE",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Serialize)]
pub struct Progress {
    members: i64,
    helpers: i64,
    deliveries: i64,
}

/// How far the family has got, for the getting-started checklist.
pub async fn progress(State(state): State<AppState>, _user: CurrentUser) -> AppResult<Json<Progress>> {
    let members = sqlx::query_scalar("SELECT count(*) FROM users WHERE disabled_at IS NULL").fetch_one(&state.db).await?;
    let helpers = sqlx::query_scalar("SELECT count(*) FROM helpers").fetch_one(&state.db).await?;
    let deliveries = sqlx::query_scalar("SELECT count(*) FROM delivery_items").fetch_one(&state.db).await?;
    Ok(Json(Progress { members, helpers, deliveries }))
}

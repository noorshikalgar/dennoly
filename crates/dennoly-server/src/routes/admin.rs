//! Admin: the family's accounts and household settings.

use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::{self, AdminUser};
use crate::db::{iso, iso_opt, new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(FromRow)]
struct UserRow {
    id: String,
    username: String,
    display_name: String,
    role: String,
    avatar_color: String,
    created_at: i64,
    disabled_at: Option<i64>,
    last_seen_at: Option<i64>,
}

#[derive(Serialize)]
pub struct AdminUserDto {
    id: String,
    username: String,
    display_name: String,
    role: String,
    avatar_color: String,
    disabled: bool,
    created_at: DateTime<Utc>,
    last_seen_at: Option<DateTime<Utc>>,
}

impl From<UserRow> for AdminUserDto {
    fn from(u: UserRow) -> Self {
        AdminUserDto {
            id: u.id,
            username: u.username,
            display_name: u.display_name,
            role: u.role,
            avatar_color: u.avatar_color,
            disabled: u.disabled_at.is_some(),
            created_at: iso(u.created_at),
            last_seen_at: iso_opt(u.last_seen_at),
        }
    }
}

async fn fetch_users(state: &AppState, only: Option<&str>) -> AppResult<Vec<AdminUserDto>> {
    let rows: Vec<UserRow> = sqlx::query_as(
        "SELECT u.id, u.username, u.display_name, u.role, u.avatar_color, u.created_at, u.disabled_at,
                (SELECT max(last_seen_at) FROM sessions WHERE user_id = u.id) AS last_seen_at
         FROM users u WHERE ?1 IS NULL OR u.id = ?1 ORDER BY u.created_at",
    )
    .bind(only)
    .fetch_all(&state.db)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn list(State(state): State<AppState>, _admin: AdminUser) -> AppResult<Json<Vec<AdminUserDto>>> {
    Ok(Json(fetch_users(&state, None).await?))
}

#[derive(Deserialize)]
pub struct CreateUser {
    username: String,
    display_name: String,
    password: String,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    locale: Option<String>,
}

fn clean_role(role: Option<&str>) -> AppResult<&'static str> {
    match role.unwrap_or("member") {
        "member" => Ok("member"),
        "admin" => Ok("admin"),
        _ => Err(AppError::bad("role must be admin or member")),
    }
}

pub async fn create(
    State(state): State<AppState>,
    _admin: AdminUser,
    Json(req): Json<CreateUser>,
) -> AppResult<Json<AdminUserDto>> {
    let username = auth::normalize_username(&req.username)?;
    let display_name = auth::clean_display_name(&req.display_name)?;
    auth::check_password_strength(&req.password)?;
    let role = clean_role(req.role.as_deref())?;
    let locale = super::account::clean_locale(req.locale.as_deref());
    let hash = auth::hash_password(req.password).await?;
    let id = new_id();
    let result = sqlx::query(
        "INSERT INTO users (id, username, display_name, password_hash, role, locale, avatar_color, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&username)
    .bind(&display_name)
    .bind(&hash)
    .bind(role)
    .bind(locale)
    .bind(auth::avatar_color(&username))
    .bind(now_ms())
    .execute(&state.db)
    .await;
    match result {
        Err(sqlx::Error::Database(db)) if db.is_unique_violation() => {
            return Err(AppError::Conflict("this username is taken".into()));
        }
        other => {
            other?;
        }
    }
    let row = fetch_users(&state, Some(&id)).await?.pop().ok_or(AppError::NotFound)?;
    Ok(Json(row))
}

#[derive(Deserialize)]
pub struct UpdateUser {
    display_name: Option<String>,
    role: Option<String>,
    disabled: Option<bool>,
    /// Sets a new password and signs the user out everywhere.
    password: Option<String>,
}

async fn active_admin_count(state: &AppState) -> AppResult<i64> {
    Ok(sqlx::query_scalar("SELECT count(*) FROM users WHERE role = 'admin' AND disabled_at IS NULL")
        .fetch_one(&state.db)
        .await?)
}

pub async fn update(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUser>,
) -> AppResult<Json<AdminUserDto>> {
    let id = id.to_string();
    let current_role: String = sqlx::query_scalar("SELECT role FROM users WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    let demoting = req.role.as_deref() == Some("member") && current_role == "admin";
    let disabling = req.disabled == Some(true);
    if id == admin.id && (demoting || disabling) {
        return Err(AppError::bad("you cannot demote or disable your own account"));
    }
    if (demoting || disabling) && current_role == "admin" && active_admin_count(&state).await? <= 1 {
        return Err(AppError::bad("the family needs at least one admin"));
    }
    let name = req.display_name.as_deref().map(auth::clean_display_name).transpose()?;
    let role = req.role.as_deref().map(|r| clean_role(Some(r))).transpose()?;
    let hash = match req.password {
        Some(p) => {
            auth::check_password_strength(&p)?;
            Some(auth::hash_password(p).await?)
        }
        None => None,
    };

    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE users SET display_name = coalesce(?, display_name), role = coalesce(?, role) WHERE id = ?")
        .bind(name)
        .bind(role)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    if let Some(disabled) = req.disabled {
        sqlx::query("UPDATE users SET disabled_at = CASE WHEN ? THEN coalesce(disabled_at, ?) ELSE NULL END WHERE id = ?")
            .bind(disabled)
            .bind(now_ms())
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        if disabled {
            sqlx::query("DELETE FROM sessions WHERE user_id = ?").bind(&id).execute(&mut *tx).await?;
        }
    }
    if let Some(hash) = hash {
        sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?").bind(hash).bind(&id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM sessions WHERE user_id = ?").bind(&id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    let row = fetch_users(&state, Some(&id)).await?.pop().ok_or(AppError::NotFound)?;
    Ok(Json(row))
}

/// Deletes an account and everything in their personal book.
pub async fn remove(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    let id = id.to_string();
    if id == admin.id {
        return Err(AppError::bad("you cannot delete your own account"));
    }
    let role: String = sqlx::query_scalar("SELECT role FROM users WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    if role == "admin" && active_admin_count(&state).await? <= 1 {
        return Err(AppError::bad("the family needs at least one admin"));
    }
    sqlx::query("DELETE FROM users WHERE id = ?").bind(&id).execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct UpdateSettings {
    household: Option<String>,
}

pub async fn update_settings(
    State(state): State<AppState>,
    _admin: AdminUser,
    Json(req): Json<UpdateSettings>,
) -> AppResult<Json<Value>> {
    if let Some(name) = req.household {
        let name = dennoly_core::clean_label(&name, 60)?;
        sqlx::query("INSERT INTO settings (key, value) VALUES ('household', ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value")
            .bind(name)
            .execute(&state.db)
            .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

// ---- backups ----------------------------------------------------------------------

#[derive(Serialize)]
pub struct BackupInfo {
    /// Hours between automatic snapshots (0: off).
    every_hours: u32,
    keep: usize,
    items: Vec<crate::backup::BackupFile>,
}

pub async fn backups(State(state): State<AppState>, _admin: AdminUser) -> AppResult<Json<BackupInfo>> {
    let items = crate::backup::list(&state.cfg.backup_dir).await.map_err(AppError::Internal)?;
    Ok(Json(BackupInfo { every_hours: state.cfg.backup_hours, keep: state.cfg.backup_keep, items }))
}

/// Takes a snapshot now.
pub async fn backup_now(State(state): State<AppState>, AdminUser(admin): AdminUser) -> AppResult<Json<crate::backup::BackupFile>> {
    let file = crate::backup::snapshot(&state.db, &state.cfg.backup_dir).await.map_err(AppError::Internal)?;
    crate::backup::prune(&state.cfg.backup_dir, state.cfg.backup_keep.max(1)).await.map_err(AppError::Internal)?;
    tracing::info!(by = %admin.username, name = %file.name, "backup taken");
    Ok(Json(file))
}

/// Downloads one snapshot. Only names the backup folder could hold are
/// accepted, so nothing outside it can be asked for.
pub async fn backup_download(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(name): Path<String>,
) -> AppResult<axum::response::Response> {
    use axum::http::header;
    use axum::response::IntoResponse;
    let path = crate::backup::backup_path(&state.cfg.backup_dir, &name).ok_or(AppError::NotFound)?;
    let bytes = tokio::fs::read(&path).await.map_err(|_| AppError::NotFound)?;
    tracing::info!(by = %admin.username, %name, "backup downloaded");
    Ok((
        [
            (header::CONTENT_TYPE, "application/vnd.sqlite3".to_owned()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\"")),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        bytes,
    )
        .into_response())
}

//! Passwords, sessions and the `CurrentUser` / `AdminUser` extractors.

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use serde::Serialize;
use sqlx::FromRow;

use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

pub const SESSION_COOKIE: &str = "dennoly_session";
const SESSION_DAYS: i64 = 30;
const DAY_MS: i64 = 86_400_000;
pub const MIN_PASSWORD_LEN: usize = 8;

pub async fn hash_password(password: String) -> AppResult<String> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AppError::Internal(anyhow::anyhow!("hashing failed: {e}")))
    })
    .await?
}

pub async fn verify_password(password: String, hash: String) -> AppResult<bool> {
    Ok(tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .map(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
            .unwrap_or(false)
    })
    .await?)
}

/// A real Argon2 hash of a random password, verified for unknown usernames
/// so that sign-in takes as long for them as for real accounts.
pub const DUMMY_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$ZHVtbXlzYWx0ZHVtbXk$7l4Uw6t0Yt3Zq8J0Yk0n8B2Ue5sB3R5d6mH1j4o2c0E";

pub fn check_password_strength(password: &str) -> AppResult<()> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(AppError::bad(format!("password must be at least {MIN_PASSWORD_LEN} characters")));
    }
    if password.chars().count() > 256 {
        return Err(AppError::bad("password is too long"));
    }
    Ok(())
}

/// Usernames are short and lower-case: letters a-z, digits, dot, dash, underscore.
pub fn normalize_username(raw: &str) -> AppResult<String> {
    let name = raw.trim().to_lowercase();
    let ok_len = (2..=32).contains(&name.chars().count());
    let ok_chars = name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'));
    let ok_ends = name.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && name.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());
    if ok_len && ok_chars && ok_ends {
        Ok(name)
    } else {
        Err(AppError::bad("username must be 2-32 characters: letters a-z, digits, dot, dash or underscore"))
    }
}

pub fn clean_display_name(raw: &str) -> AppResult<String> {
    Ok(dennoly_core::clean_label(raw, 64)?)
}

/// A pleasant, stable avatar colour for a username.
pub fn avatar_color(username: &str) -> &'static str {
    const COLORS: [&str; 10] =
        ["#4f46e5", "#0ea5e9", "#10b981", "#f59e0b", "#ef4444", "#8b5cf6", "#ec4899", "#14b8a6", "#f97316", "#6366f1"];
    let hash = blake3::hash(username.as_bytes());
    COLORS[hash.as_bytes()[0] as usize % COLORS.len()]
}

fn token_hash(token: &str) -> Vec<u8> {
    blake3::hash(token.as_bytes()).as_bytes().to_vec()
}

/// Creates a session and returns the cookie that carries its token.
pub async fn start_session(state: &AppState, user_id: &str, user_agent: Option<String>) -> AppResult<Cookie<'static>> {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let now = now_ms();
    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash, user_agent, created_at, expires_at, last_seen_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(user_id)
    .bind(token_hash(&token))
    .bind(user_agent.map(|ua| ua.chars().take(200).collect::<String>()))
    .bind(now)
    .bind(now + SESSION_DAYS * DAY_MS)
    .bind(now)
    .execute(&state.db)
    .await?;
    Ok(session_cookie(state, token, time::Duration::days(SESSION_DAYS)))
}

fn session_cookie(state: &AppState, value: String, max_age: time::Duration) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, value))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(state.cfg.secure_cookies)
        .max_age(max_age)
        .build()
}

pub fn clear_cookie(state: &AppState) -> Cookie<'static> {
    session_cookie(state, String::new(), time::Duration::ZERO)
}

pub async fn end_session(state: &AppState, jar: &CookieJar) -> AppResult<()> {
    if let Some(c) = jar.get(SESSION_COOKIE) {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?").bind(token_hash(c.value())).execute(&state.db).await?;
    }
    Ok(())
}

/// The signed-in user making the request.
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CurrentUser {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub locale: String,
    pub theme: String,
    pub avatar_color: String,
    #[serde(skip)]
    pub session_id: String,
}

impl CurrentUser {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar.get(SESSION_COOKIE).ok_or(AppError::Unauthorized)?.value().to_string();
        let now = now_ms();
        let user: CurrentUser = sqlx::query_as(
            "SELECT u.id, u.username, u.display_name, u.role, u.locale, u.theme, u.avatar_color, s.id AS session_id
             FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ? AND s.expires_at > ? AND u.disabled_at IS NULL",
        )
        .bind(token_hash(&token))
        .bind(now)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::Unauthorized)?;
        // Touch the session at most every five minutes to keep writes low.
        sqlx::query("UPDATE sessions SET last_seen_at = ? WHERE id = ? AND last_seen_at < ?")
            .bind(now)
            .bind(&user.session_id)
            .bind(now - 5 * 60_000)
            .execute(&state.db)
            .await?;
        Ok(user)
    }
}

/// A signed-in admin.
pub struct AdminUser(pub CurrentUser);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let user = CurrentUser::from_request_parts(parts, state).await?;
        if user.is_admin() { Ok(AdminUser(user)) } else { Err(AppError::Forbidden) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usernames() {
        assert_eq!(normalize_username(" Asha ").unwrap(), "asha");
        assert!(normalize_username("rohan.k-1").is_ok());
        assert!(normalize_username("a").is_err());
        assert!(normalize_username("-asha").is_err());
        assert!(normalize_username("asha.").is_err());
        assert!(normalize_username("आशा").is_err());
        assert!(normalize_username("a b").is_err());
    }

    #[tokio::test]
    async fn dummy_hash_is_a_real_hash() {
        // An unparsable dummy would make unknown users fail instantly and
        // reveal which usernames exist.
        assert!(PasswordHash::new(DUMMY_HASH).is_ok());
        let start = std::time::Instant::now();
        assert!(!verify_password("x".into(), DUMMY_HASH.into()).await.unwrap());
        assert!(start.elapsed() > std::time::Duration::from_millis(5));
    }
}

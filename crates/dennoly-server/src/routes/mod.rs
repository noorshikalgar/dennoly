//! The HTTP API, mounted under `/api`.

use axum::Router;
use axum::routing::{get, patch, post};
use tower_http::compression::CompressionLayer;

use crate::state::AppState;

mod account;
mod admin;

pub fn api() -> Router<AppState> {
    Router::new()
        .route("/health", get(account::health))
        .route("/setup", get(account::setup_status).post(account::setup))
        .route("/auth/login", post(account::login))
        .route("/auth/logout", post(account::logout))
        .route("/me", get(account::me).patch(account::update_me))
        .route("/me/password", post(account::change_password))
        .route("/me/progress", get(account::progress))
        .route("/members", get(account::members))
        .route("/admin/users", get(admin::list).post(admin::create))
        .route("/admin/users/{id}", patch(admin::update).delete(admin::remove))
        .route("/admin/settings", patch(admin::update_settings))
        .route("/admin/backups", get(admin::backups).post(admin::backup_now))
        .route("/admin/backups/{name}", get(admin::backup_download))
        .layer(CompressionLayer::new())
        // Unknown API paths are a JSON 404, never the web app's index.html.
        .fallback(|| async { crate::error::AppError::NotFound })
}

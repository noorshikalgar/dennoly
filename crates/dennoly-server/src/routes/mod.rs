//! The HTTP API, mounted under `/api`.

use axum::Router;
use axum::routing::{get, patch, post, put};
use tower_http::compression::CompressionLayer;

use crate::state::AppState;

mod account;
mod admin;
mod attendance;
mod helpers;
mod money;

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
        .route("/helpers", get(helpers::list))
        .route("/helpers/{id}", get(helpers::get_one).put(helpers::put).delete(helpers::remove))
        .route("/helpers/{id}/days/{day}", put(attendance::put).delete(attendance::remove))
        .route("/attendance", get(attendance::list))
        .route("/helpers/{id}/money", get(money::list))
        .route("/helpers/{id}/money/{mid}", put(money::put).delete(money::remove))
        .route("/helpers/{id}/slip", get(money::get_slip))
        .route("/helpers/{id}/payouts/{month}", put(money::pay).delete(money::reopen))
        .route("/slips", get(money::month_slips))
        .route("/helpers/{id}/terms/{month}", put(helpers::put_terms).delete(helpers::remove_terms))
        .route("/admin/users", get(admin::list).post(admin::create))
        .route("/admin/users/{id}", patch(admin::update).delete(admin::remove))
        .route("/admin/settings", patch(admin::update_settings))
        .route("/admin/backups", get(admin::backups).post(admin::backup_now))
        .route("/admin/backups/{name}", get(admin::backup_download))
        .layer(CompressionLayer::new())
        // Unknown API paths are a JSON 404, never the web app's index.html.
        .fallback(|| async { crate::error::AppError::NotFound })
}

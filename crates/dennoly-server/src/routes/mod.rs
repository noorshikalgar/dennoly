//! The HTTP API, mounted under `/api`.

use axum::Router;
use axum::routing::{get, patch, post, put};
use tower_http::compression::CompressionLayer;

use crate::state::AppState;

mod account;
mod admin;
mod attendance;
mod deliveries;
mod export;
mod helpers;
mod money;
mod year;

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
        .route("/deliveries", get(deliveries::list))
        .route("/deliveries/{id}", get(deliveries::get_one).put(deliveries::put).delete(deliveries::remove))
        .route("/deliveries/{id}/usual/{date}", put(deliveries::put_usual).delete(deliveries::remove_usual))
        .route("/deliveries/{id}/days/{date}", put(deliveries::put_day).delete(deliveries::remove_day))
        .route("/deliveries/{id}/pauses/{pid}", put(deliveries::put_pause).delete(deliveries::remove_pause))
        .route("/deliveries/{id}/payments/{month}", put(deliveries::pay).delete(deliveries::reopen))
        .route("/bills", get(deliveries::month_bills))
        .route("/export/payments.csv", get(export::payments_csv))
        .route("/year", get(year::year))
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

/// A slip or bill language: en, hi, mr, or none (empty).
pub(crate) fn clean_language(raw: Option<&str>) -> crate::error::AppResult<Option<String>> {
    match raw.map(str::trim).filter(|l| !l.is_empty()) {
        None => Ok(None),
        Some(l @ ("en" | "hi" | "mr")) => Ok(Some(l.to_owned())),
        Some(_) => Err(crate::error::AppError::bad("unsupported language")),
    }
}

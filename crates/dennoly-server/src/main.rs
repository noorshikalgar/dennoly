//! Dennoly server.

mod auth;
mod backup;
mod config;
mod db;
mod error;
mod routes;
mod state;

use axum::Router;
use axum::http::{HeaderName, HeaderValue};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::state::AppState;

/// `dennoly healthcheck`: asks the running server for /api/health and exits
/// 0 or 1. For container health checks, without curl in the image.
fn healthcheck() -> std::process::ExitCode {
    use std::io::{Read, Write};
    use std::time::Duration;
    let port = Config::from_env().map(|c| c.bind.port()).unwrap_or(8890);
    let ok = (|| -> std::io::Result<bool> {
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        let mut stream = std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(3))?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        stream.write_all(b"GET /api/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
        let mut reply = String::new();
        stream.take(4096).read_to_string(&mut reply)?;
        Ok(reply.starts_with("HTTP/1.1 200"))
    })()
    .unwrap_or(false);
    if ok { std::process::ExitCode::SUCCESS } else { std::process::ExitCode::FAILURE }
}

fn main() -> anyhow::Result<std::process::ExitCode> {
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        return Ok(healthcheck());
    }
    tokio::runtime::Builder::new_multi_thread().enable_all().build()?.block_on(serve())?;
    Ok(std::process::ExitCode::SUCCESS)
}

async fn serve() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    if cfg!(debug_assertions) {
        let repo_env = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env");
        let _ = dotenvy::from_path(repo_env);
    }
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "dennoly=info,tower_http=info".into()))
        .init();

    let cfg = Config::from_env()?;
    let db = db::open(&cfg.data_dir).await?;
    let state = AppState::new(db, cfg.clone());
    backup::schedule(state.clone());

    let app = app(state, &cfg);
    let listener = tokio::net::TcpListener::bind(cfg.bind).await?;
    tracing::info!("Dennoly {} listening on http://{}", env!("CARGO_PKG_VERSION"), cfg.bind);
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

fn header(name: &'static str, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(HeaderName::from_static(name), HeaderValue::from_static(value))
}

fn app(state: AppState, cfg: &Config) -> Router {
    let mut app = Router::new().nest("/api", routes::api());
    if let Some(dir) = &cfg.web_dir {
        // The web app is a single-page app: unknown paths get index.html.
        let index = ServeFile::new(dir.join("index.html"));
        app = app.fallback_service(ServeDir::new(dir).fallback(index));
    }
    if cfg.secure_cookies {
        app = app.layer(header("strict-transport-security", "max-age=31536000"));
    }
    app.layer(header("x-content-type-options", "nosniff"))
        .layer(header("referrer-policy", "same-origin"))
        .layer(header("x-frame-options", "SAMEORIGIN"))
        // The web app adds its full policy (with script hashes) as a <meta>
        // tag; this header adds what a meta tag cannot.
        .layer(header("content-security-policy", "frame-ancestors 'self'; object-src 'none'; base-uri 'self'; form-action 'self'"))
        .layer(header("permissions-policy", "camera=(), microphone=(), geolocation=(), payment=(), usb=()"))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

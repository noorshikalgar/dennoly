//! The SQLite database: one file, `dennoly.db`, in the data folder.

use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use anyhow::Context;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};

pub const DB_FILE: &str = "dennoly.db";

/// Opens (creating if needed) the database and applies migrations.
pub async fn open(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    std::fs::create_dir_all(data_dir).with_context(|| format!("could not create {}", data_dir.display()))?;
    let path = data_dir.join(DB_FILE);
    let options = SqliteConnectOptions::from_str(&format!("sqlite://{}", path.to_string_lossy()))?
        .create_if_missing(true)
        // Write-ahead logging: readers never wait for the writer.
        .journal_mode(SqliteJournalMode::Wal)
        // Safe with WAL: a power cut can lose the last moment, never corrupt.
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(10));
    let pool = SqlitePoolOptions::new().max_connections(8).connect_with(options).await?;
    sqlx::migrate!("./migrations").run(&pool).await.context("database migration failed")?;
    Ok(pool)
}

/// Milliseconds since 1970: how Dennoly stores moments in time. Integers
/// compare and sort correctly, which text timestamps in SQLite do not
/// always do.
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// Converts stored milliseconds for JSON (ISO 8601 in UTC).
pub fn iso(ms: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp_millis(ms).unwrap_or_default()
}

/// Like [`iso`] for optional moments.
pub fn iso_opt(ms: Option<i64>) -> Option<chrono::DateTime<chrono::Utc>> {
    ms.map(iso)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

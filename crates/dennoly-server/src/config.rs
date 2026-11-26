//! Server configuration, read from `DENNOLY_*` environment variables
//! (and a `.env` file during development).

use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Context;

#[derive(Debug, Clone)]
pub struct Config {
    /// Folder for the database (`dennoly.db`) and backups.
    pub data_dir: PathBuf,
    pub bind: SocketAddr,
    /// Built web app to serve (`web/build`). When unset only the API is served.
    pub web_dir: Option<PathBuf>,
    /// Mark cookies `Secure`. Turn on when Dennoly is served over HTTPS.
    pub secure_cookies: bool,
    /// Where snapshots go (default: `<data>/backups`).
    pub backup_dir: PathBuf,
    /// Hours between automatic snapshots; 0 turns them off. Default 24.
    pub backup_hours: u32,
    /// How many snapshots to keep. Default 14.
    pub backup_keep: usize,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let data_dir = PathBuf::from(var("DENNOLY_DATA_DIR").unwrap_or_else(|| "./data".into()));
        let mut bind: SocketAddr = var("DENNOLY_BIND")
            .unwrap_or_else(|| "0.0.0.0:8890".into())
            .parse()
            .context("DENNOLY_BIND must look like 0.0.0.0:8890")?;
        if let Some(port) = var("PORT").and_then(|p| p.parse().ok()) {
            bind.set_port(port);
        }
        let web_dir = var("DENNOLY_WEB_DIR").map(PathBuf::from);
        let secure_cookies = var("DENNOLY_SECURE_COOKIES").is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes"));
        let backup_dir = var("DENNOLY_BACKUP_DIR").map(PathBuf::from).unwrap_or_else(|| data_dir.join("backups"));
        let backup_hours = match var("DENNOLY_BACKUP_HOURS") {
            Some(h) => h.parse().context("DENNOLY_BACKUP_HOURS must be a whole number of hours (0 turns backups off)")?,
            None => 24,
        };
        let backup_keep = match var("DENNOLY_BACKUP_KEEP") {
            Some(k) => k.parse::<usize>().ok().filter(|k| *k >= 1).context("DENNOLY_BACKUP_KEEP must be 1 or more")?,
            None => 14,
        };
        Ok(Config { data_dir, bind, web_dir, secure_cookies, backup_dir, backup_hours, backup_keep })
    }
}

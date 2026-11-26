//! Backups: whole-database snapshots in a folder.
//!
//! `VACUUM INTO` writes a consistent copy of the live database (no need to
//! stop the server) into a new file. A snapshot is an ordinary SQLite file:
//! restoring is stopping Dennoly and putting it in place of `dennoly.db`.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::SqlitePool;

use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct BackupFile {
    pub name: String,
    pub size: u64,
    pub created_at: DateTime<Utc>,
}

/// Snapshot file names: `dennoly-20261126-213005.db`. Only names of this
/// shape are ever listed, served or deleted.
pub fn is_backup_name(name: &str) -> bool {
    let Some(stamp) = name.strip_prefix("dennoly-").and_then(|n| n.strip_suffix(".db")) else { return false };
    let bytes = stamp.as_bytes();
    bytes.len() == 15 && bytes[8] == b'-' && bytes.iter().enumerate().all(|(i, b)| i == 8 || b.is_ascii_digit())
}

/// Writes a new snapshot and returns it.
pub async fn snapshot(db: &SqlitePool, dir: &Path) -> anyhow::Result<BackupFile> {
    tokio::fs::create_dir_all(dir).await.with_context(|| format!("could not create {}", dir.display()))?;
    let mut now = Utc::now();
    let mut path;
    loop {
        path = dir.join(format!("dennoly-{}.db", now.format("%Y%m%d-%H%M%S")));
        if !tokio::fs::try_exists(&path).await? {
            break;
        }
        // Two in the same second: take the next free second.
        now += chrono::Duration::seconds(1);
    }
    sqlx::query("VACUUM INTO ?").bind(path.to_string_lossy().into_owned()).execute(db).await.context("snapshot failed")?;
    let meta = tokio::fs::metadata(&path).await?;
    Ok(BackupFile { name: file_name(&path), size: meta.len(), created_at: now })
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Snapshots in the folder, newest first.
pub async fn list(dir: &Path) -> anyhow::Result<Vec<BackupFile>> {
    let mut out = Vec::new();
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(e.into()),
    };
    while let Some(entry) = entries.next_entry().await? {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_backup_name(&name) {
            continue;
        }
        let meta = entry.metadata().await?;
        let created_at = meta.modified().map(DateTime::<Utc>::from).unwrap_or_else(|_| Utc::now());
        out.push(BackupFile { name, size: meta.len(), created_at });
    }
    // The name holds the time, so it sorts by time.
    out.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(out)
}

/// Keeps the newest `keep` snapshots and deletes the rest.
pub async fn prune(dir: &Path, keep: usize) -> anyhow::Result<usize> {
    let mut removed = 0;
    for old in list(dir).await?.into_iter().skip(keep) {
        tokio::fs::remove_file(dir.join(&old.name)).await?;
        removed += 1;
    }
    Ok(removed)
}

/// Snapshots every `every` hours while the server runs (and once at start
/// when the newest is older than that).
pub fn schedule(state: AppState) {
    let hours = state.cfg.backup_hours;
    if hours == 0 {
        tracing::info!("scheduled backups are off (DENNOLY_BACKUP_HOURS=0)");
        return;
    }
    let every = Duration::from_secs(u64::from(hours) * 3600);
    tokio::spawn(async move {
        let dir = state.cfg.backup_dir.clone();
        let newest_age = list(&dir).await.ok().and_then(|l| l.first().map(|b| b.name.clone())).and_then(|name| {
            std::fs::metadata(dir.join(name)).and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok())
        });
        let first_wait = match newest_age {
            Some(age) if age < every => every - age,
            _ => Duration::from_secs(60),
        };
        tokio::time::sleep(first_wait).await;
        loop {
            match snapshot(&state.db, &dir).await {
                Ok(b) => {
                    let pruned = prune(&dir, state.cfg.backup_keep).await.unwrap_or(0);
                    tracing::info!(name = %b.name, size = b.size, pruned, "backup written");
                }
                Err(e) => tracing::error!("backup failed: {e:#}"),
            }
            tokio::time::sleep(every).await;
        }
    });
}

pub fn backup_path(dir: &Path, name: &str) -> Option<PathBuf> {
    is_backup_name(name).then(|| dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_snapshot_names_are_accepted() {
        assert!(is_backup_name("dennoly-20261126-213005.db"));
        assert!(!is_backup_name("dennoly.db"));
        assert!(!is_backup_name("dennoly-2026112-213005.db"));
        assert!(!is_backup_name("dennoly-20261126-21300a.db"));
        assert!(!is_backup_name("../dennoly-20261126-213005.db"));
        assert!(!is_backup_name("dennoly-20261126-213005.db/../../x"));
        assert!(!is_backup_name("dennoly-20261126x213005.db"));
    }

    #[tokio::test]
    async fn snapshots_are_listed_newest_first_and_pruned() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(dir.path()).await.unwrap();
        let backups = dir.path().join("backups");
        let a = snapshot(&pool, &backups).await.unwrap();
        let b = snapshot(&pool, &backups).await.unwrap();
        assert_ne!(a.name, b.name);
        assert!(a.size > 0);
        tokio::fs::write(backups.join("notes.txt"), "not a backup").await.unwrap();
        let listed = list(&backups).await.unwrap();
        assert_eq!(listed.iter().map(|x| x.name.clone()).collect::<Vec<_>>(), vec![b.name.clone(), a.name.clone()]);
        assert_eq!(prune(&backups, 1).await.unwrap(), 1);
        assert_eq!(list(&backups).await.unwrap().len(), 1);
        assert!(backups.join("notes.txt").exists(), "other files are left alone");
        // A snapshot is a working database.
        let copy = sqlx::SqlitePool::connect(&format!("sqlite://{}", backups.join(&b.name).display())).await.unwrap();
        let currency: String = sqlx::query_scalar("SELECT value FROM settings WHERE key = 'currency'").fetch_one(&copy).await.unwrap();
        assert_eq!(currency, "INR");
    }
}

//! Shared application state.

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sqlx::SqlitePool;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState(Arc<Inner>);

pub struct Inner {
    pub db: SqlitePool,
    pub cfg: Config,
    login_failures: Mutex<HashMap<String, (u32, Instant)>>,
}

impl Deref for AppState {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

const MAX_LOGIN_FAILURES: u32 = 5;
/// Failures are forgotten after an hour without a new one.
const FAILURE_MEMORY: Duration = Duration::from_secs(3600);
/// Bound on remembered names, so floods of made-up names cannot eat memory.
const MAX_TRACKED_NAMES: usize = 10_000;

/// How long a name stays locked after `n` failures: 1 minute after the 5th,
/// doubling with every further failure, up to 16 minutes.
pub fn lockout_for(n: u32) -> Duration {
    if n < MAX_LOGIN_FAILURES {
        return Duration::ZERO;
    }
    Duration::from_secs(60 << (n - MAX_LOGIN_FAILURES).min(4))
}

impl AppState {
    pub fn new(db: SqlitePool, cfg: Config) -> Self {
        AppState(Arc::new(Inner { db, cfg, login_failures: Mutex::new(HashMap::new()) }))
    }
}

impl Inner {
    pub fn login_locked(&self, key: &str) -> bool {
        let map = self.login_failures.lock().expect("lock poisoned");
        map.get(key).is_some_and(|(n, at)| at.elapsed() < lockout_for(*n))
    }

    pub fn record_login_failure(&self, key: &str) {
        let mut map = self.login_failures.lock().expect("lock poisoned");
        if map.len() >= MAX_TRACKED_NAMES && !map.contains_key(key) {
            map.retain(|_, (_, at)| at.elapsed() < FAILURE_MEMORY);
            if map.len() >= MAX_TRACKED_NAMES {
                map.retain(|_, (n, _)| *n >= MAX_LOGIN_FAILURES);
            }
        }
        let entry = map.entry(key.to_string()).or_insert((0, Instant::now()));
        if entry.1.elapsed() >= FAILURE_MEMORY {
            *entry = (0, Instant::now());
        }
        entry.0 += 1;
        entry.1 = Instant::now();
    }

    pub fn clear_login_failures(&self, key: &str) {
        self.login_failures.lock().expect("lock poisoned").remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lockouts_grow_and_stop_growing() {
        assert_eq!(lockout_for(4), Duration::ZERO);
        assert_eq!(lockout_for(5), Duration::from_secs(60));
        assert_eq!(lockout_for(6), Duration::from_secs(120));
        assert_eq!(lockout_for(40), Duration::from_secs(960));
    }
}

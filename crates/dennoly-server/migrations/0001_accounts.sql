-- Accounts and sessions. Moments in time are milliseconds since 1970 (UTC).
CREATE TABLE users (
    id            TEXT PRIMARY KEY,
    username      TEXT NOT NULL UNIQUE,
    display_name  TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('admin', 'member')),
    locale        TEXT NOT NULL DEFAULT 'en',
    theme         TEXT NOT NULL DEFAULT 'system',
    avatar_color  TEXT NOT NULL,
    created_at    INTEGER NOT NULL,
    disabled_at   INTEGER
) STRICT;

CREATE TABLE sessions (
    id           TEXT PRIMARY KEY,
    user_id      TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash   BLOB NOT NULL UNIQUE,
    user_agent   TEXT,
    created_at   INTEGER NOT NULL,
    expires_at   INTEGER NOT NULL,
    last_seen_at INTEGER NOT NULL
) STRICT;
CREATE INDEX sessions_user ON sessions (user_id);

-- Household-wide settings (name, currency).
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;
INSERT INTO settings (key, value) VALUES ('currency', 'INR');

-- First steps: the welcome tour each person sees once, and the admin's
-- getting-started checklist.
ALTER TABLE users ADD COLUMN tour_seen_at INTEGER;
ALTER TABLE users ADD COLUMN checklist_hidden_at INTEGER;

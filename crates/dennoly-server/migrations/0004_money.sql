-- Advances, loans, bonuses and one-off deductions; and paid months.
CREATE TABLE helper_money (
    id         TEXT PRIMARY KEY,
    helper_id  TEXT NOT NULL REFERENCES helpers (id) ON DELETE CASCADE,
    date       TEXT NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('advance', 'loan', 'bonus', 'deduction')),
    amount     INTEGER NOT NULL CHECK (amount > 0),
    -- The month it counts in, or (advances, loans) starts coming back.
    month      TEXT NOT NULL,
    instalment INTEGER NOT NULL CHECK (instalment > 0),
    note       TEXT,
    created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX helper_money_helper ON helper_money (helper_id);

-- A paid month. The slip is stored as it was when paid (JSON), so it never
-- changes afterwards; while a month is paid, nothing that would change its
-- slip can be edited.
CREATE TABLE payouts (
    helper_id  TEXT NOT NULL REFERENCES helpers (id) ON DELETE CASCADE,
    month      TEXT NOT NULL,
    amount     INTEGER NOT NULL CHECK (amount >= 0),
    paid_on    TEXT NOT NULL,
    method     TEXT NOT NULL CHECK (method IN ('cash', 'upi', 'bank')),
    slip       TEXT NOT NULL,
    -- When more came off than was earned, the rest became an advance for
    -- the next month: its id, removed again if the month is reopened.
    carried_id TEXT REFERENCES helper_money (id) ON DELETE SET NULL,
    paid_by    TEXT REFERENCES users (id) ON DELETE SET NULL,
    paid_at    INTEGER NOT NULL,
    PRIMARY KEY (helper_id, month)
) STRICT;

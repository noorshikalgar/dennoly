-- People who work for the household, and the terms they are paid on.
-- Dates are 'YYYY-MM-DD', months 'YYYY-MM', money integer paise.
CREATE TABLE helpers (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    work       TEXT NOT NULL CHECK (work IN ('maid', 'cook', 'cook_clean', 'driver', 'cleaner', 'nanny', 'gardener', 'watchman', 'other')),
    phone      TEXT,
    color      TEXT NOT NULL,
    start_date TEXT NOT NULL,
    end_date   TEXT,
    note       TEXT,
    created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    CHECK (end_date IS NULL OR end_date >= start_date)
) STRICT;

-- Terms apply from `from_month` until the next row. The first row always
-- starts in the month of the helper's start date.
CREATE TABLE helper_terms (
    helper_id   TEXT NOT NULL REFERENCES helpers (id) ON DELETE CASCADE,
    from_month  TEXT NOT NULL,
    pay_kind    TEXT NOT NULL CHECK (pay_kind IN ('monthly', 'per_visit')),
    amount      INTEGER NOT NULL CHECK (amount > 0),
    week_offs   INTEGER NOT NULL CHECK (week_offs BETWEEN 0 AND 126),
    paid_leaves INTEGER NOT NULL CHECK (paid_leaves BETWEEN 0 AND 10),
    extra_rate  INTEGER CHECK (extra_rate IS NULL OR extra_rate > 0),
    created_at  INTEGER NOT NULL,
    PRIMARY KEY (helper_id, from_month)
) STRICT;

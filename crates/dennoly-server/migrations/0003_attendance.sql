-- Attendance, exceptions only: a row exists only for a day that was not a
-- normal working day. No row means present (or a week off).
CREATE TABLE attendance (
    helper_id TEXT NOT NULL REFERENCES helpers (id) ON DELETE CASCADE,
    date      TEXT NOT NULL,
    kind      TEXT NOT NULL CHECK (kind IN ('absent', 'half', 'extra')),
    note      TEXT,
    marked_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    marked_at INTEGER NOT NULL,
    PRIMARY KEY (helper_id, date)
) STRICT;
CREATE INDEX attendance_date ON attendance (date);

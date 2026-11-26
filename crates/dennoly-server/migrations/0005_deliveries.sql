-- Home deliveries: milk, newspaper, ironing, water...
CREATE TABLE delivery_items (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    kind         TEXT NOT NULL CHECK (kind IN ('milk', 'curd', 'newspaper', 'ironing', 'water', 'flowers', 'eggs', 'bread', 'other')),
    unit         TEXT NOT NULL CHECK (unit IN ('litre', 'kg', 'packet', 'piece', 'can', 'bunch')),
    vendor       TEXT,
    vendor_phone TEXT,
    price_kind   TEXT NOT NULL CHECK (price_kind IN ('per_unit', 'monthly')),
    start_date   TEXT NOT NULL,
    end_date     TEXT,
    note         TEXT,
    created_by   TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL,
    CHECK (end_date IS NULL OR end_date >= start_date)
) STRICT;

-- The usual quantity (thousandths of the unit), delivery days (bits,
-- Monday = 1) and price, from a date onwards. The first row starts on the
-- item's start date.
CREATE TABLE delivery_usual (
    item_id    TEXT NOT NULL REFERENCES delivery_items (id) ON DELETE CASCADE,
    from_date  TEXT NOT NULL,
    qty        INTEGER NOT NULL CHECK (qty BETWEEN 1 AND 100000),
    days       INTEGER NOT NULL CHECK (days BETWEEN 1 AND 127),
    price      INTEGER NOT NULL CHECK (price > 0),
    created_at INTEGER NOT NULL,
    PRIMARY KEY (item_id, from_date)
) STRICT;

-- A day with its own quantity (0 = skipped).
CREATE TABLE delivery_days (
    item_id   TEXT NOT NULL REFERENCES delivery_items (id) ON DELETE CASCADE,
    date      TEXT NOT NULL,
    qty       INTEGER NOT NULL CHECK (qty BETWEEN 0 AND 100000),
    marked_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    marked_at INTEGER NOT NULL,
    PRIMARY KEY (item_id, date)
) STRICT;

CREATE TABLE delivery_pauses (
    id         TEXT PRIMARY KEY,
    item_id    TEXT NOT NULL REFERENCES delivery_items (id) ON DELETE CASCADE,
    from_date  TEXT NOT NULL,
    to_date    TEXT NOT NULL,
    note       TEXT,
    created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    CHECK (to_date >= from_date)
) STRICT;
CREATE INDEX delivery_pauses_item ON delivery_pauses (item_id);

-- A paid month, with the bill as it was (JSON). Locks that month.
CREATE TABLE delivery_payments (
    item_id  TEXT NOT NULL REFERENCES delivery_items (id) ON DELETE CASCADE,
    month    TEXT NOT NULL,
    amount   INTEGER NOT NULL CHECK (amount >= 0),
    paid_on  TEXT NOT NULL,
    method   TEXT NOT NULL CHECK (method IN ('cash', 'upi', 'bank')),
    bill     TEXT NOT NULL,
    paid_by  TEXT REFERENCES users (id) ON DELETE SET NULL,
    paid_at  INTEGER NOT NULL,
    PRIMARY KEY (item_id, month)
) STRICT;

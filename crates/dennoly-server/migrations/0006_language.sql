-- The language a helper's slip or a vendor's bill is sent in (NULL: the
-- language of whoever sends it).
ALTER TABLE helpers ADD COLUMN language TEXT CHECK (language IS NULL OR language IN ('en', 'hi', 'mr'));
ALTER TABLE delivery_items ADD COLUMN language TEXT CHECK (language IS NULL OR language IN ('en', 'hi', 'mr'));

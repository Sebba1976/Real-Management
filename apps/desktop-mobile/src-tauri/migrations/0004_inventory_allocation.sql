CREATE TABLE IF NOT EXISTS stock_reservations (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    quantity TEXT NOT NULL,
    location TEXT NOT NULL DEFAULT 'Unassigned',
    purpose TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'released', 'fulfilled')),
    source_reference TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_local_stock_reservations_product_status
    ON stock_reservations(product_id, status);

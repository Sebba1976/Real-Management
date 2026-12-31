CREATE TABLE purchase_orders (
    id TEXT PRIMARY KEY,
    order_number TEXT NOT NULL UNIQUE,
    supplier_party_id TEXT NOT NULL REFERENCES parties(id),
    order_date TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'ordered', 'partially_received', 'received', 'cancelled')),
    currency TEXT NOT NULL DEFAULT 'AUD',
    notes TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE purchase_order_lines (
    id TEXT PRIMARY KEY,
    purchase_order_id TEXT NOT NULL REFERENCES purchase_orders(id) ON DELETE CASCADE,
    product_id TEXT NOT NULL REFERENCES products(id),
    description TEXT NOT NULL,
    supplier_item_number TEXT,
    quantity TEXT NOT NULL,
    unit_cost TEXT NOT NULL,
    tax_rate TEXT NOT NULL DEFAULT '0',
    received_quantity TEXT NOT NULL DEFAULT '0',
    created_at TEXT NOT NULL
);

CREATE INDEX idx_local_purchase_orders_supplier ON purchase_orders(supplier_party_id, order_date DESC);
CREATE INDEX idx_local_purchase_orders_status ON purchase_orders(status, order_date DESC);
CREATE INDEX idx_local_purchase_order_lines_order ON purchase_order_lines(purchase_order_id);

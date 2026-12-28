CREATE TABLE stock_movements (
    id UUID PRIMARY KEY,
    product_id UUID NOT NULL REFERENCES products(id),
    movement_type TEXT NOT NULL CHECK (movement_type IN ('receipt', 'issue', 'return', 'adjustment')),
    quantity NUMERIC(20, 4) NOT NULL CHECK (quantity <> 0),
    location TEXT NOT NULL DEFAULT 'Unassigned',
    unit_cost NUMERIC(20, 4) CHECK (unit_cost >= 0),
    source_reference TEXT,
    idempotency_key TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE stock_reservations (
    id UUID PRIMARY KEY,
    product_id UUID NOT NULL REFERENCES products(id),
    quantity NUMERIC(20, 4) NOT NULL CHECK (quantity > 0),
    location TEXT NOT NULL DEFAULT 'Unassigned',
    purpose TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'released', 'fulfilled')),
    source_reference TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_stock_movements_product ON stock_movements(product_id, created_at);
CREATE INDEX idx_stock_reservations_active ON stock_reservations(product_id, status) WHERE status = 'active';

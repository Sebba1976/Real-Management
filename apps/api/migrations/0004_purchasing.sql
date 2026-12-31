CREATE SEQUENCE purchase_order_number_seq START WITH 1 INCREMENT BY 1;

CREATE TABLE purchase_orders (
    id UUID PRIMARY KEY,
    order_number TEXT NOT NULL UNIQUE,
    supplier_party_id UUID NOT NULL REFERENCES parties(id),
    order_date TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'ordered', 'partially_received', 'received', 'cancelled')),
    currency CHAR(3) NOT NULL DEFAULT 'AUD',
    notes TEXT,
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT purchase_orders_currency_length CHECK (char_length(currency) = 3)
);

CREATE TABLE purchase_order_lines (
    id UUID PRIMARY KEY,
    purchase_order_id UUID NOT NULL REFERENCES purchase_orders(id) ON DELETE CASCADE,
    product_id UUID NOT NULL REFERENCES products(id),
    description TEXT NOT NULL,
    supplier_item_number TEXT,
    quantity NUMERIC(20, 4) NOT NULL CHECK (quantity > 0),
    unit_cost NUMERIC(20, 4) NOT NULL CHECK (unit_cost >= 0),
    tax_rate NUMERIC(9, 6) NOT NULL DEFAULT 0 CHECK (tax_rate >= 0),
    received_quantity NUMERIC(20, 4) NOT NULL DEFAULT 0 CHECK (received_quantity >= 0 AND received_quantity <= quantity),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_purchase_orders_supplier ON purchase_orders(supplier_party_id, order_date DESC);
CREATE INDEX idx_purchase_orders_status ON purchase_orders(status, order_date DESC);
CREATE INDEX idx_purchase_order_lines_order ON purchase_order_lines(purchase_order_id);

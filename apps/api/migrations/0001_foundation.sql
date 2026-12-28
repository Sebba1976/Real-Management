CREATE TABLE parties (
    id UUID PRIMARY KEY,
    display_name TEXT NOT NULL,
    legal_name TEXT,
    trading_name TEXT,
    email TEXT,
    phone TEXT,
    abn TEXT,
    currency CHAR(3) NOT NULL DEFAULT 'AUD',
    tax_code TEXT,
    notes TEXT,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    archived_at TIMESTAMPTZ,
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT parties_currency_length CHECK (char_length(currency) = 3)
);

CREATE TABLE party_roles (
    party_id UUID NOT NULL REFERENCES parties(id),
    role TEXT NOT NULL CHECK (role IN ('customer', 'supplier')),
    PRIMARY KEY (party_id, role)
);

CREATE TABLE products (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    sku TEXT NOT NULL UNIQUE,
    brand TEXT,
    model_part_number TEXT,
    category TEXT,
    description TEXT,
    unit_of_measure TEXT NOT NULL DEFAULT 'each',
    condition TEXT NOT NULL DEFAULT 'new' CHECK (condition IN ('new', 'refurbished', 'used', 'nos')),
    selling_price NUMERIC(20, 4) NOT NULL DEFAULT 0 CHECK (selling_price >= 0),
    currency CHAR(3) NOT NULL DEFAULT 'AUD',
    tax_code TEXT,
    tax_override_rate NUMERIC(9, 6) CHECK (tax_override_rate >= 0),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    archived_at TIMESTAMPTZ,
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT products_currency_length CHECK (char_length(currency) = 3)
);

CREATE TABLE product_suppliers (
    id UUID PRIMARY KEY,
    product_id UUID NOT NULL REFERENCES products(id),
    supplier_party_id UUID NOT NULL REFERENCES parties(id),
    supplier_item_number TEXT,
    cost NUMERIC(20, 4) NOT NULL CHECK (cost >= 0),
    currency CHAR(3) NOT NULL DEFAULT 'AUD',
    preferred BOOLEAN NOT NULL DEFAULT FALSE,
    pack_size NUMERIC(20, 4) NOT NULL DEFAULT 1 CHECK (pack_size > 0),
    minimum_order_quantity NUMERIC(20, 4) NOT NULL DEFAULT 1 CHECK (minimum_order_quantity >= 0),
    lead_time_days INTEGER CHECK (lead_time_days >= 0),
    cost_updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (product_id, supplier_party_id),
    CONSTRAINT product_suppliers_currency_length CHECK (char_length(currency) = 3)
);

CREATE INDEX idx_parties_display_name ON parties(display_name) WHERE archived_at IS NULL;
CREATE INDEX idx_products_name ON products(name) WHERE archived_at IS NULL;
CREATE INDEX idx_products_brand ON products(brand) WHERE archived_at IS NULL;
CREATE INDEX idx_product_suppliers_supplier ON product_suppliers(supplier_party_id);

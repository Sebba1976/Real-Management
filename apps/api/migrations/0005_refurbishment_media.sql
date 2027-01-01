CREATE TABLE IF NOT EXISTS business_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    business_name TEXT NOT NULL DEFAULT '',
    legal_name TEXT NOT NULL DEFAULT '',
    trading_name TEXT NOT NULL DEFAULT '',
    abn TEXT NOT NULL DEFAULT '',
    email TEXT NOT NULL DEFAULT '',
    phone TEXT NOT NULL DEFAULT '',
    address TEXT NOT NULL DEFAULT '',
    currency CHAR(3) NOT NULL DEFAULT 'AUD',
    timezone TEXT NOT NULL DEFAULT 'Australia/Sydney',
    default_tax_code TEXT NOT NULL DEFAULT 'GST',
    default_tax_rate NUMERIC(9, 6) NOT NULL DEFAULT 10,
    logo_data_url TEXT,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE product_photos (
    id UUID PRIMARY KEY,
    product_id UUID NOT NULL REFERENCES products(id),
    data_url TEXT NOT NULL,
    caption TEXT,
    primary_photo BOOLEAN NOT NULL DEFAULT FALSE,
    publication_approved BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_product_photos_product ON product_photos(product_id, created_at);

CREATE TABLE refurbishment_jobs (
    id UUID PRIMARY KEY,
    job_number TEXT NOT NULL UNIQUE,
    product_id UUID NOT NULL REFERENCES products(id),
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'diagnosing', 'repairing', 'testing', 'ready_for_sale', 'completed', 'cancelled')),
    priority TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low', 'normal', 'high', 'urgent')),
    fault TEXT NOT NULL,
    estimate NUMERIC(20, 4) CHECK (estimate >= 0),
    internal_notes TEXT,
    intake_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE SEQUENCE refurbishment_job_number_seq START WITH 1 INCREMENT BY 1;
CREATE INDEX idx_refurbishment_jobs_product ON refurbishment_jobs(product_id, updated_at DESC);
CREATE INDEX idx_refurbishment_jobs_status ON refurbishment_jobs(status, updated_at DESC);

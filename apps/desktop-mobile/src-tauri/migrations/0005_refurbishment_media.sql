ALTER TABLE business_settings ADD COLUMN logo_data_url TEXT;

CREATE TABLE IF NOT EXISTS product_photos (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    data_url TEXT NOT NULL,
    caption TEXT,
    primary_photo INTEGER NOT NULL DEFAULT 0,
    publication_approved INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_local_product_photos_product ON product_photos(product_id, created_at);

CREATE TABLE IF NOT EXISTS refurbishment_jobs (
    id TEXT PRIMARY KEY NOT NULL,
    job_number TEXT NOT NULL UNIQUE,
    product_id TEXT NOT NULL REFERENCES products(id),
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'diagnosing', 'repairing', 'testing', 'ready_for_sale', 'completed', 'cancelled')),
    priority TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low', 'normal', 'high', 'urgent')),
    fault TEXT NOT NULL,
    estimate TEXT,
    internal_notes TEXT,
    intake_at TEXT NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_local_refurbishment_jobs_product ON refurbishment_jobs(product_id, updated_at);
CREATE INDEX IF NOT EXISTS idx_local_refurbishment_jobs_status ON refurbishment_jobs(status, updated_at);

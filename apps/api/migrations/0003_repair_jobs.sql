CREATE SEQUENCE job_number_seq START WITH 1 INCREMENT BY 1;

CREATE TABLE repair_assets (
    id UUID PRIMARY KEY,
    customer_party_id UUID NOT NULL REFERENCES parties(id),
    product_id UUID REFERENCES products(id),
    description TEXT NOT NULL,
    brand TEXT,
    model TEXT,
    identifier_type TEXT NOT NULL CHECK (identifier_type IN ('manufacturer_serial', 'custom_id', 'na')),
    identifier_value TEXT,
    intake_condition TEXT,
    accessories TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT repair_assets_identifier_required CHECK (
        (identifier_type = 'na' AND identifier_value IS NULL)
        OR (identifier_type <> 'na' AND identifier_value IS NOT NULL AND char_length(trim(identifier_value)) > 0)
    )
);

CREATE UNIQUE INDEX idx_repair_assets_identifiers ON repair_assets(customer_party_id, identifier_type, identifier_value)
    WHERE identifier_type <> 'na';

CREATE TABLE repair_jobs (
    id UUID PRIMARY KEY,
    job_number TEXT NOT NULL UNIQUE,
    customer_party_id UUID NOT NULL REFERENCES parties(id),
    repair_asset_id UUID NOT NULL REFERENCES repair_assets(id),
    intake_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    promised_at TIMESTAMPTZ,
    technician_party_id UUID REFERENCES parties(id),
    priority TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low', 'normal', 'high', 'urgent')),
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'booked', 'received', 'diagnosing', 'awaiting_approval', 'awaiting_parts', 'repairing', 'testing', 'ready_for_collection', 'completed', 'collected', 'cancelled')),
    client_fault TEXT NOT NULL,
    observations TEXT,
    estimate NUMERIC(20, 4) CHECK (estimate >= 0),
    customer_approved BOOLEAN,
    agreed_estimate NUMERIC(20, 4) CHECK (agreed_estimate >= 0),
    internal_notes TEXT,
    customer_notes TEXT,
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE repair_job_status_history (
    id UUID PRIMARY KEY,
    job_id UUID NOT NULL REFERENCES repair_jobs(id),
    status TEXT NOT NULL,
    note TEXT,
    changed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_repair_jobs_customer ON repair_jobs(customer_party_id, updated_at DESC);
CREATE INDEX idx_repair_jobs_status ON repair_jobs(status, updated_at DESC);
CREATE INDEX idx_repair_job_history_job ON repair_job_status_history(job_id, changed_at);

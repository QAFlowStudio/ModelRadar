CREATE TABLE catalog_meta (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    catalog_version INTEGER NOT NULL,
    schema_version TEXT NOT NULL,
    generated_at TEXT,
    active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE providers (
    provider_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    official_url TEXT NOT NULL,
    docs_url TEXT,
    pricing_url TEXT,
    status TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE models (
    model_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    provider_id TEXT NOT NULL REFERENCES providers(provider_id),
    description TEXT,
    capabilities TEXT NOT NULL,
    context_window INTEGER,
    input_modalities TEXT NOT NULL,
    output_modalities TEXT NOT NULL,
    lifecycle_status TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE model_providers (
    model_id TEXT NOT NULL REFERENCES models(model_id) ON DELETE CASCADE,
    provider_id TEXT NOT NULL REFERENCES providers(provider_id) ON DELETE CASCADE,
    PRIMARY KEY (model_id, provider_id)
);

CREATE TABLE access_options (
    access_option_id TEXT PRIMARY KEY,
    model_id TEXT NOT NULL REFERENCES models(model_id),
    provider_id TEXT NOT NULL REFERENCES providers(provider_id),
    access_type TEXT NOT NULL,
    free_type TEXT NOT NULL,
    official_url TEXT NOT NULL,
    api_protocol TEXT,
    base_url TEXT,
    quota TEXT,
    regions TEXT NOT NULL,
    account_requirement TEXT,
    verification_status TEXT NOT NULL,
    service_status TEXT NOT NULL,
    eligibility_status TEXT NOT NULL,
    quota_status TEXT NOT NULL,
    last_verified_at TEXT,
    evidence_ids TEXT NOT NULL,
    confidence REAL,
    updated_at TEXT
);

CREATE TABLE evidence (
    evidence_id TEXT PRIMARY KEY,
    subject_type TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    source_url TEXT NOT NULL,
    source_type TEXT NOT NULL,
    claim TEXT NOT NULL,
    evidence_status TEXT NOT NULL,
    checked_at TEXT,
    region TEXT,
    notes TEXT
);

CREATE TABLE changelog (
    catalog_version INTEGER PRIMARY KEY,
    published_at TEXT,
    summary TEXT NOT NULL
);

CREATE INDEX idx_models_provider ON models(provider_id);
CREATE INDEX idx_access_options_model ON access_options(model_id);
CREATE INDEX idx_access_options_provider ON access_options(provider_id);
CREATE INDEX idx_evidence_subject ON evidence(subject_type, subject_id);

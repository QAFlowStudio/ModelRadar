CREATE TABLE provider_configs (
    config_id TEXT PRIMARY KEY,
    provider_id TEXT NOT NULL REFERENCES providers(provider_id),
    display_name TEXT NOT NULL,
    base_url TEXT NOT NULL,
    protocol TEXT NOT NULL,
    credential_ref TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE active_model (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    provider_config_id TEXT NOT NULL REFERENCES provider_configs(config_id) ON DELETE CASCADE,
    model_id TEXT NOT NULL REFERENCES models(model_id),
    updated_at TEXT NOT NULL
);

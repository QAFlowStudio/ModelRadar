CREATE TABLE library_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    target_type TEXT NOT NULL CHECK (target_type IN ('model', 'access_option')),
    target_id TEXT NOT NULL,
    is_favorite INTEGER NOT NULL DEFAULT 0,
    note TEXT,
    tags TEXT NOT NULL DEFAULT '[]',
    updated_at TEXT NOT NULL,
    UNIQUE (target_type, target_id)
);

CREATE TABLE app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE catalog_sync_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    last_successful_sync TEXT,
    last_error TEXT,
    last_attempt_at TEXT
);

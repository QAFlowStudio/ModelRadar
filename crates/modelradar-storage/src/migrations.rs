use rusqlite::{params, Connection};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("catalog validation failed: {0:?}")]
    Validation(Vec<modelradar_domain::ValidationError>),
    #[error("invalid library target: {0}")]
    InvalidTarget(String),
}

#[derive(Debug, Clone, Copy)]
pub struct Migration {
    pub version: u64,
    pub name: &'static str,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "initial_catalog",
        sql: include_str!("../migrations/001_initial_catalog.sql"),
    },
    Migration {
        version: 2,
        name: "user_library",
        sql: include_str!("../migrations/002_user_library.sql"),
    },
    Migration {
        version: 3,
        name: "provider_config_metadata",
        sql: include_str!("../migrations/003_provider_config_metadata.sql"),
    },
];

/// Applies all pending migrations in version order, each inside its own transaction.
/// A failed migration is rolled back completely and leaves no half-applied schema.
pub fn apply_migrations(conn: &mut Connection) -> Result<usize, StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    let current: u64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;

    let mut applied = 0;
    for migration in MIGRATIONS.iter().filter(|m| m.version > current) {
        let tx = conn.transaction()?;
        tx.execute_batch(migration.sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, CURRENT_TIMESTAMP)",
            params![migration.version, migration.name],
        )?;
        tx.commit()?;
        applied += 1;
    }
    Ok(applied)
}

pub fn current_version(conn: &Connection) -> Result<u64, StorageError> {
    let version: u64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;
    Ok(version)
}

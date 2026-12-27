use std::path::Path;

use modelradar_domain::{
    validate_catalog, AccessOption, AccessType, ActiveModelRef, ApiProtocol, Catalog,
    CatalogDetail, CatalogListItem, CatalogQuery, EligibilityStatus, EvidenceRecord,
    EvidenceStatus, FreeType, Model, ModelLifecycleStatus, Provider, ProviderConfig,
    ProviderStatus, QuotaStatus, ServiceStatus, SourceType, SubjectType, VerificationStatus,
};
use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::migrations::{apply_migrations, StorageError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibraryTarget {
    Model,
    AccessOption,
}

impl LibraryTarget {
    fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::AccessOption => "access_option",
        }
    }

    fn from_str(raw: &str) -> Result<Self, StorageError> {
        match raw {
            "model" => Ok(Self::Model),
            "access_option" => Ok(Self::AccessOption),
            other => Err(StorageError::InvalidTarget(other.to_owned())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryItem {
    pub target_type: LibraryTarget,
    pub target_id: String,
    pub is_favorite: bool,
    pub note: Option<String>,
    pub tags: Vec<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogSyncState {
    pub last_successful_sync: Option<String>,
    pub last_error: Option<String>,
    pub last_attempt_at: Option<String>,
}

pub struct CatalogRepository {
    conn: Connection,
}

impl CatalogRepository {
    #[cfg(test)]
    pub(crate) fn connection(&self) -> &Connection {
        &self.conn
    }
}

fn to_json<T: Serialize>(value: &T) -> Result<String, StorageError> {
    Ok(serde_json::to_string(value)?)
}

fn from_json<T: DeserializeOwned>(raw: &str) -> Result<T, StorageError> {
    Ok(serde_json::from_str(raw)?)
}

fn escape_like(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn row_provider(row: &Row<'_>) -> Result<Provider, rusqlite::Error> {
    Ok(Provider {
        provider_id: row.get(0)?,
        name: row.get(1)?,
        official_url: row.get(2)?,
        docs_url: row.get(3)?,
        pricing_url: row.get(4)?,
        status: from_json(&row.get::<_, String>(5)?).unwrap_or(ProviderStatus::Unknown),
        updated_at: row.get(6)?,
    })
}

fn row_model(row: &Row<'_>) -> Result<Model, rusqlite::Error> {
    Ok(Model {
        model_id: row.get(0)?,
        name: row.get(1)?,
        provider_id: row.get(2)?,
        description: row.get(3)?,
        capabilities: from_json(&row.get::<_, String>(4)?).unwrap_or_default(),
        context_window: row.get(5)?,
        input_modalities: from_json(&row.get::<_, String>(6)?).unwrap_or_default(),
        output_modalities: from_json(&row.get::<_, String>(7)?).unwrap_or_default(),
        lifecycle_status: from_json(&row.get::<_, String>(8)?)
            .unwrap_or(ModelLifecycleStatus::Unknown),
        updated_at: row.get(9)?,
    })
}

fn row_access_option(row: &Row<'_>) -> Result<AccessOption, rusqlite::Error> {
    Ok(AccessOption {
        access_option_id: row.get(0)?,
        model_id: row.get(1)?,
        provider_id: row.get(2)?,
        access_type: from_json(&row.get::<_, String>(3)?).unwrap_or(AccessType::Web),
        free_type: from_json(&row.get::<_, String>(4)?).unwrap_or(FreeType::Unknown),
        official_url: row.get(5)?,
        api_protocol: row
            .get::<_, Option<String>>(6)?
            .as_deref()
            .and_then(|s| from_json(s).ok()),
        base_url: row.get(7)?,
        quota: row
            .get::<_, Option<String>>(8)?
            .as_deref()
            .and_then(|s| from_json(s).ok()),
        regions: from_json(&row.get::<_, String>(9)?).unwrap_or_default(),
        account_requirement: row.get(10)?,
        verification_status: from_json(&row.get::<_, String>(11)?)
            .unwrap_or(VerificationStatus::Unverified),
        service_status: from_json(&row.get::<_, String>(12)?).unwrap_or(ServiceStatus::Unknown),
        eligibility_status: from_json(&row.get::<_, String>(13)?)
            .unwrap_or(EligibilityStatus::Unknown),
        quota_status: from_json(&row.get::<_, String>(14)?).unwrap_or(QuotaStatus::Unknown),
        last_verified_at: row.get(15)?,
        evidence_ids: from_json(&row.get::<_, String>(16)?).unwrap_or_default(),
        confidence: row.get(17)?,
        updated_at: row.get(18)?,
    })
}

fn subject_type_as_str(value: SubjectType) -> &'static str {
    match value {
        SubjectType::Provider => "provider",
        SubjectType::Model => "model",
        SubjectType::AccessOption => "access_option",
    }
}

fn subject_type_from_str(raw: &str) -> SubjectType {
    match raw {
        "model" => SubjectType::Model,
        "access_option" => SubjectType::AccessOption,
        _ => SubjectType::Provider,
    }
}

fn row_evidence(row: &Row<'_>) -> Result<EvidenceRecord, rusqlite::Error> {
    Ok(EvidenceRecord {
        evidence_id: row.get(0)?,
        subject_type: subject_type_from_str(&row.get::<_, String>(1)?),
        subject_id: row.get(2)?,
        source_url: row.get(3)?,
        source_type: from_json(&row.get::<_, String>(4)?).unwrap_or(SourceType::OtherPublicSource),
        claim: row.get(5)?,
        evidence_status: from_json(&row.get::<_, String>(6)?).unwrap_or(EvidenceStatus::Unverified),
        checked_at: row.get(7)?,
        region: row.get(8)?,
        notes: row.get(9)?,
    })
}

fn row_library_item(row: &Row<'_>) -> Result<LibraryItem, rusqlite::Error> {
    let target_type: String = row.get(0)?;
    Ok(LibraryItem {
        target_type: LibraryTarget::from_str(&target_type).unwrap_or(LibraryTarget::Model),
        target_id: row.get(1)?,
        is_favorite: row.get::<_, i64>(2)? != 0,
        note: row.get(3)?,
        tags: from_json(&row.get::<_, String>(4)?).unwrap_or_default(),
        updated_at: row.get(5)?,
    })
}

impl CatalogRepository {
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        Self::from_connection(conn)
    }

    pub fn in_memory() -> Result<Self, StorageError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(mut conn: Connection) -> Result<Self, StorageError> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
        apply_migrations(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn apply_pending_migrations(&mut self) -> Result<usize, StorageError> {
        apply_migrations(&mut self.conn)
    }

    pub fn catalog_version(&self) -> Result<Option<u64>, StorageError> {
        Ok(self
            .conn
            .query_row(
                "SELECT catalog_version FROM catalog_meta WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Atomically replaces the entire public catalog without touching user library tables.
    pub fn replace_catalog(&mut self, catalog: &Catalog) -> Result<(), StorageError> {
        validate_catalog(catalog).map_err(StorageError::Validation)?;
        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "DELETE FROM changelog;
             DELETE FROM access_options;
             DELETE FROM evidence;
             DELETE FROM model_providers;
             DELETE FROM models;
             DELETE FROM providers;",
        )?;

        for provider in &catalog.providers {
            tx.execute(
                "INSERT INTO providers (provider_id, name, official_url, docs_url, pricing_url, status, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    provider.provider_id,
                    provider.name,
                    provider.official_url,
                    provider.docs_url,
                    provider.pricing_url,
                    to_json(&provider.status)?,
                    provider.updated_at,
                ],
            )?;
        }
        for model in &catalog.models {
            tx.execute(
                "INSERT INTO models (model_id, name, provider_id, description, capabilities, context_window,
                 input_modalities, output_modalities, lifecycle_status, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    model.model_id,
                    model.name,
                    model.provider_id,
                    model.description,
                    to_json(&model.capabilities)?,
                    model.context_window,
                    to_json(&model.input_modalities)?,
                    to_json(&model.output_modalities)?,
                    to_json(&model.lifecycle_status)?,
                    model.updated_at,
                ],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO model_providers (model_id, provider_id) VALUES (?1, ?2)",
                params![model.model_id, model.provider_id],
            )?;
        }
        for option in &catalog.access_options {
            tx.execute(
                "INSERT INTO access_options (access_option_id, model_id, provider_id, access_type, free_type,
                 official_url, api_protocol, base_url, quota, regions, account_requirement,
                 verification_status, service_status, eligibility_status, quota_status,
                 last_verified_at, evidence_ids, confidence, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
                params![
                    option.access_option_id,
                    option.model_id,
                    option.provider_id,
                    to_json(&option.access_type)?,
                    to_json(&option.free_type)?,
                    option.official_url,
                    option.api_protocol.as_ref().map(to_json).transpose()?,
                    option.base_url,
                    option.quota.as_ref().map(to_json).transpose()?,
                    to_json(&option.regions)?,
                    option.account_requirement,
                    to_json(&option.verification_status)?,
                    to_json(&option.service_status)?,
                    to_json(&option.eligibility_status)?,
                    to_json(&option.quota_status)?,
                    option.last_verified_at,
                    to_json(&option.evidence_ids)?,
                    option.confidence,
                    option.updated_at,
                ],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO model_providers (model_id, provider_id) VALUES (?1, ?2)",
                params![option.model_id, option.provider_id],
            )?;
        }
        for record in &catalog.evidence {
            tx.execute(
                "INSERT INTO evidence (evidence_id, subject_type, subject_id, source_url, source_type,
                 claim, evidence_status, checked_at, region, notes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    record.evidence_id,
                    subject_type_as_str(record.subject_type),
                    record.subject_id,
                    record.source_url,
                    to_json(&record.source_type)?,
                    record.claim,
                    to_json(&record.evidence_status)?,
                    record.checked_at,
                    record.region,
                    record.notes,
                ],
            )?;
        }
        for entry in &catalog.changelog {
            tx.execute(
                "INSERT INTO changelog (catalog_version, published_at, summary) VALUES (?1, ?2, ?3)",
                params![entry.catalog_version, entry.published_at, entry.summary],
            )?;
        }
        tx.execute(
            "INSERT OR REPLACE INTO catalog_meta (id, catalog_version, schema_version, generated_at, active)
             VALUES (1, ?1, ?2, ?3, 1)",
            params![
                catalog.manifest.catalog_version,
                catalog.manifest.schema_version,
                catalog.manifest.generated_at,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn list_items(&self, query: &CatalogQuery) -> Result<Vec<CatalogListItem>, StorageError> {
        let mut sql = String::from(
            "SELECT m.model_id, m.name AS model_name, p.provider_id, p.name AS provider_name,
                    a.access_option_id, a.access_type, a.free_type, a.verification_status,
                    a.service_status, a.regions, m.capabilities, a.last_verified_at
             FROM access_options a
             JOIN models m ON m.model_id = a.model_id
             JOIN providers p ON p.provider_id = a.provider_id
             WHERE 1 = 1",
        );
        let mut values: Vec<String> = Vec::new();

        if let Some(text) = query
            .text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let pattern = format!("%{}%", escape_like(&text.to_lowercase()));
            sql.push_str(
                " AND (LOWER(m.name) LIKE ? ESCAPE '\\' OR LOWER(m.model_id) LIKE ? ESCAPE '\\' \
                 OR LOWER(p.name) LIKE ? ESCAPE '\\')",
            );
            values.extend([pattern.clone(), pattern.clone(), pattern]);
        }
        if let Some(provider_id) = &query.provider_id {
            sql.push_str(" AND a.provider_id = ?");
            values.push(provider_id.clone());
        }
        if let Some(free_type) = query.free_type {
            sql.push_str(" AND a.free_type = ?");
            values.push(to_json(&free_type)?);
        }
        if let Some(region) = &query.region {
            sql.push_str(" AND EXISTS (SELECT 1 FROM json_each(a.regions) WHERE value = ?)");
            values.push(region.clone());
        }
        if let Some(capability) = query.capability {
            sql.push_str(" AND EXISTS (SELECT 1 FROM json_each(m.capabilities) WHERE value = ?)");
            values.push(to_json(&capability)?);
        }
        if let Some(status) = query.verification_status {
            sql.push_str(" AND a.verification_status = ?");
            values.push(to_json(&status)?);
        }
        sql.push_str(" ORDER BY m.name, a.access_option_id LIMIT ? OFFSET ?");
        let limit = query.limit.clamp(1, 200) as i64;
        let offset = query.offset as i64;
        values.push(limit.to_string());
        values.push(offset.to_string());

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(values.iter().map(String::as_str)), |row| {
            Ok(CatalogListItem {
                model_id: row.get(0)?,
                model_name: row.get(1)?,
                provider_id: row.get(2)?,
                provider_name: row.get(3)?,
                access_option_id: row.get(4)?,
                access_type: from_json(&row.get::<_, String>(5)?).unwrap_or(AccessType::Web),
                free_type: from_json(&row.get::<_, String>(6)?).unwrap_or(FreeType::Unknown),
                verification_status: from_json(&row.get::<_, String>(7)?)
                    .unwrap_or(VerificationStatus::Unverified),
                service_status: from_json(&row.get::<_, String>(8)?)
                    .unwrap_or(ServiceStatus::Unknown),
                regions: from_json(&row.get::<_, String>(9)?).unwrap_or_default(),
                capabilities: from_json(&row.get::<_, String>(10)?).unwrap_or_default(),
                last_verified_at: row.get(11)?,
            })
        })?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    pub fn get_detail(&self, model_id: &str) -> Result<Option<CatalogDetail>, StorageError> {
        let model = self
            .conn
            .query_row(
                "SELECT model_id, name, provider_id, description, capabilities, context_window,
                        input_modalities, output_modalities, lifecycle_status, updated_at
                 FROM models WHERE model_id = ?1",
                params![model_id],
                row_model,
            )
            .optional()?;
        let Some(model) = model else {
            return Ok(None);
        };

        let mut stmt = self.conn.prepare(
            "SELECT p.provider_id, p.name, p.official_url, p.docs_url, p.pricing_url, p.status, p.updated_at
             FROM providers p
             JOIN model_providers mp ON mp.provider_id = p.provider_id
             WHERE mp.model_id = ?1
             ORDER BY p.name",
        )?;
        let providers = stmt
            .query_map(params![model_id], row_provider)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut stmt = self.conn.prepare(
            "SELECT access_option_id, model_id, provider_id, access_type, free_type, official_url,
                    api_protocol, base_url, quota, regions, account_requirement, verification_status,
                    service_status, eligibility_status, quota_status, last_verified_at, evidence_ids,
                    confidence, updated_at
             FROM access_options WHERE model_id = ?1 ORDER BY access_option_id",
        )?;
        let access_options = stmt
            .query_map(params![model_id], row_access_option)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut subject_keys: Vec<(String, String)> = vec![
            ("model".to_owned(), model_id.to_owned()),
            ("provider".to_owned(), model.provider_id.clone()),
        ];
        for option in &access_options {
            subject_keys.push(("access_option".to_owned(), option.access_option_id.clone()));
            subject_keys.push(("provider".to_owned(), option.provider_id.clone()));
        }
        let mut evidence = Vec::new();
        for (subject_type, subject_id) in &subject_keys {
            let mut stmt = self.conn.prepare(
                "SELECT evidence_id, subject_type, subject_id, source_url, source_type, claim,
                        evidence_status, checked_at, region, notes
                 FROM evidence WHERE subject_type = ?1 AND subject_id = ?2 ORDER BY evidence_id",
            )?;
            let found = stmt
                .query_map(params![subject_type, subject_id], row_evidence)?
                .collect::<Result<Vec<_>, _>>()?;
            evidence.extend(found);
        }
        evidence.sort_by(|a, b| a.evidence_id.cmp(&b.evidence_id));
        evidence.dedup_by(|a, b| a.evidence_id == b.evidence_id);

        Ok(Some(CatalogDetail {
            model,
            providers,
            access_options,
            evidence,
        }))
    }

    pub fn upsert_library_item(&self, item: &LibraryItem) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO library_items (target_type, target_id, is_favorite, note, tags, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(target_type, target_id) DO UPDATE SET
                 is_favorite = excluded.is_favorite,
                 note = excluded.note,
                 tags = excluded.tags,
                 updated_at = excluded.updated_at",
            params![
                item.target_type.as_str(),
                item.target_id,
                i64::from(item.is_favorite),
                item.note,
                to_json(&item.tags)?,
                item.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_library_item(
        &self,
        target_type: LibraryTarget,
        target_id: &str,
    ) -> Result<Option<LibraryItem>, StorageError> {
        Ok(self
            .conn
            .query_row(
                "SELECT target_type, target_id, is_favorite, note, tags, updated_at
                 FROM library_items WHERE target_type = ?1 AND target_id = ?2",
                params![target_type.as_str(), target_id],
                row_library_item,
            )
            .optional()?)
    }

    pub fn list_favorites(&self) -> Result<Vec<LibraryItem>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT target_type, target_id, is_favorite, note, tags, updated_at
             FROM library_items WHERE is_favorite = 1
             ORDER BY target_type, target_id",
        )?;
        let items = stmt
            .query_map([], row_library_item)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(items)
    }

    pub fn sync_state(&self) -> Result<CatalogSyncState, StorageError> {
        let state = self
            .conn
            .query_row(
                "SELECT last_successful_sync, last_error, last_attempt_at
                 FROM catalog_sync_state WHERE id = 1",
                [],
                |row| {
                    Ok(CatalogSyncState {
                        last_successful_sync: row.get(0)?,
                        last_error: row.get(1)?,
                        last_attempt_at: row.get(2)?,
                    })
                },
            )
            .optional()?;
        Ok(state.unwrap_or(CatalogSyncState {
            last_successful_sync: None,
            last_error: None,
            last_attempt_at: None,
        }))
    }

    pub fn update_sync_state(&self, state: &CatalogSyncState) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO catalog_sync_state (id, last_successful_sync, last_error, last_attempt_at)
             VALUES (1, ?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET
                 last_successful_sync = excluded.last_successful_sync,
                 last_error = excluded.last_error,
                 last_attempt_at = excluded.last_attempt_at",
            params![
                state.last_successful_sync,
                state.last_error,
                state.last_attempt_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_provider_configs(&self) -> Result<Vec<ProviderConfig>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT config_id, provider_id, display_name, base_url, protocol, credential_ref,
                    enabled, created_at, updated_at
             FROM provider_configs ORDER BY display_name, config_id",
        )?;
        let configs = stmt
            .query_map([], row_provider_config)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(configs)
    }

    pub fn get_provider_config(
        &self,
        config_id: &str,
    ) -> Result<Option<ProviderConfig>, StorageError> {
        Ok(self
            .conn
            .query_row(
                "SELECT config_id, provider_id, display_name, base_url, protocol, credential_ref,
                        enabled, created_at, updated_at
                 FROM provider_configs WHERE config_id = ?1",
                params![config_id],
                row_provider_config,
            )
            .optional()?)
    }

    pub fn upsert_provider_config(&self, config: &ProviderConfig) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO provider_configs (config_id, provider_id, display_name, base_url, protocol,
                 credential_ref, enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(config_id) DO UPDATE SET
                 display_name = excluded.display_name,
                 base_url = excluded.base_url,
                 protocol = excluded.protocol,
                 credential_ref = excluded.credential_ref,
                 enabled = excluded.enabled,
                 updated_at = excluded.updated_at",
            params![
                config.config_id,
                config.provider_id,
                config.display_name,
                config.base_url,
                to_json(&config.protocol)?,
                config.credential_ref,
                i64::from(config.enabled),
                config.created_at,
                config.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn delete_provider_config(&self, config_id: &str) -> Result<bool, StorageError> {
        let removed = self.conn.execute(
            "DELETE FROM provider_configs WHERE config_id = ?1",
            params![config_id],
        )?;
        Ok(removed > 0)
    }

    pub fn get_active_model(&self) -> Result<Option<ActiveModelRef>, StorageError> {
        Ok(self
            .conn
            .query_row(
                "SELECT provider_config_id, model_id FROM active_model WHERE id = 1",
                [],
                |row| {
                    Ok(ActiveModelRef {
                        provider_config_id: row.get(0)?,
                        model_id: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn set_active_model(&self, active: &ActiveModelRef) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO active_model (id, provider_config_id, model_id, updated_at)
             VALUES (1, ?1, ?2, CURRENT_TIMESTAMP)
             ON CONFLICT(id) DO UPDATE SET
                 provider_config_id = excluded.provider_config_id,
                 model_id = excluded.model_id,
                 updated_at = excluded.updated_at",
            params![active.provider_config_id, active.model_id],
        )?;
        Ok(())
    }
}

fn row_provider_config(row: &Row<'_>) -> Result<ProviderConfig, rusqlite::Error> {
    Ok(ProviderConfig {
        config_id: row.get(0)?,
        provider_id: row.get(1)?,
        display_name: row.get(2)?,
        base_url: row.get(3)?,
        protocol: from_json(&row.get::<_, String>(4)?).unwrap_or(ApiProtocol::OpenaiChat),
        credential_ref: row.get(5)?,
        enabled: row.get::<_, i64>(6)? != 0,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

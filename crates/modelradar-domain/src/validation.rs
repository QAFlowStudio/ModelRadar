use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::enums::{AccessType, EvidenceStatus, FreeType, SubjectType, VerificationStatus};
use crate::models::{AccessOption, Catalog, EvidenceRecord};

pub const SUPPORTED_SCHEMA_VERSION: &str = "1.0.0";
pub const MAX_CATALOG_FILE_BYTES: u64 = 5 * 1024 * 1024;
pub const ALLOWED_MANIFEST_PATHS: [&str; 5] = [
    "providers.json",
    "models.json",
    "access-options.json",
    "evidence.json",
    "changelog.json",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationError {
    pub path: String,
    pub message: String,
}

impl ValidationError {
    pub(crate) fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

pub fn is_valid_stable_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() < 3 || bytes.len() > 64 {
        return false;
    }
    let is_lower_alnum = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    if !is_lower_alnum(bytes[0]) || !is_lower_alnum(bytes[bytes.len() - 1]) {
        return false;
    }
    bytes.iter().all(|b| is_lower_alnum(*b) || *b == b'-')
}

fn check_unique_ids<'a>(
    items: impl Iterator<Item = (&'a str, &'a str)>,
    errors: &mut Vec<ValidationError>,
) {
    let mut seen = HashSet::new();
    for (collection, id) in items {
        if !is_valid_stable_id(id) {
            errors.push(ValidationError::new(
                format!("{collection}.{id}"),
                "identifier must be 3-64 lowercase alphanumeric or hyphen characters",
            ));
        }
        if !seen.insert((collection, id.to_owned())) {
            errors.push(ValidationError::new(
                format!("{collection}.{id}"),
                "duplicate identifier within collection",
            ));
        }
    }
}

pub fn validate_catalog(catalog: &Catalog) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();
    let manifest = &catalog.manifest;

    if manifest.schema_version != SUPPORTED_SCHEMA_VERSION {
        errors.push(ValidationError::new(
            "manifest.schema_version",
            format!("unsupported schema version: {}", manifest.schema_version),
        ));
    }
    if manifest.catalog_version == 0 {
        errors.push(ValidationError::new(
            "manifest.catalog_version",
            "catalog version must be >= 1",
        ));
    }

    let mut seen_paths = HashSet::new();
    for file in &manifest.files {
        if !ALLOWED_MANIFEST_PATHS.contains(&file.path.as_str()) {
            errors.push(ValidationError::new(
                format!("manifest.files.{}", file.path),
                "manifest path is outside the allowed static catalog whitelist",
            ));
        }
        if !seen_paths.insert(file.path.as_str()) {
            errors.push(ValidationError::new(
                format!("manifest.files.{}", file.path),
                "duplicate manifest path",
            ));
        }
        if file.sha256.len() != 64
            || !file
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            errors.push(ValidationError::new(
                format!("manifest.files.{}.sha256", file.path),
                "sha256 must be a 64-character lowercase hex digest",
            ));
        }
        if file.size_bytes == 0 || file.size_bytes > MAX_CATALOG_FILE_BYTES {
            errors.push(ValidationError::new(
                format!("manifest.files.{}.size_bytes", file.path),
                "size_bytes must be between 1 and 5242880",
            ));
        }
    }
    for expected in ALLOWED_MANIFEST_PATHS {
        if !seen_paths.contains(expected) {
            errors.push(ValidationError::new(
                format!("manifest.files.{expected}"),
                "required catalog file is missing from manifest",
            ));
        }
    }

    check_unique_ids(
        catalog
            .providers
            .iter()
            .map(|p| ("providers", p.provider_id.as_str())),
        &mut errors,
    );
    check_unique_ids(
        catalog
            .models
            .iter()
            .map(|m| ("models", m.model_id.as_str())),
        &mut errors,
    );
    check_unique_ids(
        catalog
            .access_options
            .iter()
            .map(|o| ("access-options", o.access_option_id.as_str())),
        &mut errors,
    );
    check_unique_ids(
        catalog
            .evidence
            .iter()
            .map(|e| ("evidence", e.evidence_id.as_str())),
        &mut errors,
    );

    let providers: HashSet<&str> = catalog
        .providers
        .iter()
        .map(|p| p.provider_id.as_str())
        .collect();
    let models: HashMap<&str, &str> = catalog
        .models
        .iter()
        .map(|m| (m.model_id.as_str(), m.provider_id.as_str()))
        .collect();
    let evidence: HashMap<&str, &EvidenceRecord> = catalog
        .evidence
        .iter()
        .map(|e| (e.evidence_id.as_str(), e))
        .collect();
    let options: HashSet<&str> = catalog
        .access_options
        .iter()
        .map(|o| o.access_option_id.as_str())
        .collect();

    for (model_id, provider_id) in &models {
        if !providers.contains(provider_id) {
            errors.push(ValidationError::new(
                format!("models.{model_id}.provider_id"),
                format!("unknown provider '{provider_id}'"),
            ));
        }
    }
    for record in &catalog.evidence {
        let exists = match record.subject_type {
            SubjectType::Provider => providers.contains(record.subject_id.as_str()),
            SubjectType::Model => models.contains_key(record.subject_id.as_str()),
            SubjectType::AccessOption => options.contains(record.subject_id.as_str()),
        };
        if !exists {
            errors.push(ValidationError::new(
                format!("evidence.{}.subject_id", record.evidence_id),
                format!(
                    "unknown {:?} subject '{}'",
                    record.subject_type, record.subject_id
                ),
            ));
        }
    }

    for option in &catalog.access_options {
        validate_access_option(option, &providers, &models, &evidence, &mut errors);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn validate_access_option(
    option: &AccessOption,
    providers: &HashSet<&str>,
    models: &HashMap<&str, &str>,
    evidence: &HashMap<&str, &EvidenceRecord>,
    errors: &mut Vec<ValidationError>,
) {
    let path = format!("access-options.{}", option.access_option_id);
    if !models.contains_key(option.model_id.as_str()) {
        errors.push(ValidationError::new(
            format!("{path}.model_id"),
            format!("unknown model '{}'", option.model_id),
        ));
    }
    if !providers.contains(option.provider_id.as_str()) {
        errors.push(ValidationError::new(
            format!("{path}.provider_id"),
            format!("unknown provider '{}'", option.provider_id),
        ));
    }
    if option.free_type == FreeType::FreeWebOnly && option.access_type == AccessType::Api {
        errors.push(ValidationError::new(
            format!("{path}.free_type"),
            "free_web_only cannot describe an API access route",
        ));
    }
    if option.api_protocol.is_some() {
        if option.access_type != AccessType::Api {
            errors.push(ValidationError::new(
                format!("{path}.api_protocol"),
                "api_protocol requires access_type=api",
            ));
        }
        if option.base_url.is_none() {
            errors.push(ValidationError::new(
                format!("{path}.base_url"),
                "api_protocol requires a public official base_url",
            ));
        }
    }
    if let Some(quota) = &option.quota {
        for (field, value) in [
            ("requests", quota.requests),
            ("tokens", quota.tokens),
            ("rpm", quota.rpm),
            ("tpm", quota.tpm),
        ] {
            if value == Some(0) {
                errors.push(ValidationError::new(
                    format!("{path}.quota.{field}"),
                    "unknown quota must be null, never 0",
                ));
            }
        }
    }

    let mut direct_verified_evidence = false;
    for eid in &option.evidence_ids {
        let Some(record) = evidence.get(eid.as_str()) else {
            errors.push(ValidationError::new(
                format!("{path}.evidence_ids"),
                format!("unknown evidence '{eid}'"),
            ));
            continue;
        };
        let related = match record.subject_type {
            SubjectType::AccessOption => record.subject_id == option.access_option_id,
            SubjectType::Provider => record.subject_id == option.provider_id,
            SubjectType::Model => record.subject_id == option.model_id,
        };
        if !related {
            errors.push(ValidationError::new(
                format!("{path}.evidence_ids"),
                format!("evidence '{eid}' is unrelated to this option, provider or model"),
            ));
        }
        if record.subject_type == SubjectType::AccessOption
            && record.subject_id == option.access_option_id
            && record.evidence_status == EvidenceStatus::Verified
            && record.checked_at.is_some()
        {
            direct_verified_evidence = true;
        }
    }
    if option.verification_status == VerificationStatus::Verified {
        if option.last_verified_at.is_none() {
            errors.push(ValidationError::new(
                format!("{path}.last_verified_at"),
                "verified status requires last_verified_at",
            ));
        }
        if !direct_verified_evidence {
            errors.push(ValidationError::new(
                format!("{path}.evidence_ids"),
                "verified status requires direct verified evidence with checked_at",
            ));
        }
    }
}

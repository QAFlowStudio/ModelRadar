use std::collections::{HashMap, HashSet};

use modelradar_domain::{
    validate_catalog, Catalog, CatalogManifest, ALLOWED_MANIFEST_PATHS, MAX_CATALOG_FILE_BYTES,
    SUPPORTED_SCHEMA_VERSION,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const DEFAULT_CATALOG_BASE_URL: &str = "https://qaflowstudio.github.io/ModelRadar/catalog/";
pub const TRUSTED_CATALOG_HOSTS: [&str; 1] = ["qaflowstudio.github.io"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncErrorCategory {
    InvalidSource,
    Network,
    Integrity,
    Schema,
    Storage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncError {
    pub category: SyncErrorCategory,
    pub user_message: String,
    pub safe_diagnostic: String,
}

impl SyncError {
    fn new(
        category: SyncErrorCategory,
        user_message: impl Into<String>,
        diagnostic: impl Into<String>,
    ) -> Self {
        Self {
            category,
            user_message: user_message.into(),
            safe_diagnostic: diagnostic.into(),
        }
    }
}

/// Only trusted HTTPS static catalog origins are accepted. No userinfo, query, fragment,
/// path traversal or localhost/private address is allowed.
pub fn validate_catalog_base_url(raw: &str) -> Result<String, SyncError> {
    let trimmed = raw.trim();
    if trimmed.len() > 256 {
        return Err(SyncError::new(
            SyncErrorCategory::InvalidSource,
            "Catalog source URL is too long.",
            "url_length_exceeded",
        ));
    }
    let without_scheme = trimmed.strip_prefix("https://").ok_or_else(|| {
        SyncError::new(
            SyncErrorCategory::InvalidSource,
            "Catalog source must use HTTPS.",
            "https_required",
        )
    })?;
    if without_scheme.contains(['?', '#', '@', '\\', ' ']) || without_scheme.contains("..") {
        return Err(SyncError::new(
            SyncErrorCategory::InvalidSource,
            "Catalog source URL contains unsupported characters.",
            "unsafe_url_characters",
        ));
    }
    let (authority, path) = without_scheme
        .split_once('/')
        .unwrap_or((without_scheme, ""));
    let host = authority
        .rsplit(':')
        .next()
        .unwrap_or(authority)
        .to_ascii_lowercase();
    if !TRUSTED_CATALOG_HOSTS.contains(&host.as_str()) {
        return Err(SyncError::new(
            SyncErrorCategory::InvalidSource,
            "Catalog source host is not in the trusted static catalog list.",
            "untrusted_host",
        ));
    }
    if !path.ends_with('/') {
        return Ok(format!("https://{authority}{path}/"));
    }
    Ok(trimmed.to_owned())
}

pub fn verify_catalog_file(
    path: &str,
    bytes: &[u8],
    expected_sha256: &str,
    expected_size: u64,
) -> Result<(), SyncError> {
    if !ALLOWED_MANIFEST_PATHS.contains(&path) {
        return Err(SyncError::new(
            SyncErrorCategory::Integrity,
            "Catalog contains a disallowed file path.",
            "path_not_whitelisted",
        ));
    }
    if bytes.is_empty() || bytes.len() as u64 > MAX_CATALOG_FILE_BYTES {
        return Err(SyncError::new(
            SyncErrorCategory::Integrity,
            "Catalog file size is outside the allowed limit.",
            "size_out_of_bounds",
        ));
    }
    if bytes.len() as u64 != expected_size {
        return Err(SyncError::new(
            SyncErrorCategory::Integrity,
            "Catalog file size does not match the manifest.",
            "size_mismatch",
        ));
    }
    let digest = hex::encode(Sha256::digest(bytes));
    if digest != expected_sha256 {
        return Err(SyncError::new(
            SyncErrorCategory::Integrity,
            "Catalog file failed SHA-256 verification.",
            "sha256_mismatch",
        ));
    }
    Ok(())
}

/// Verifies manifest, file hashes, schema and domain rules before returning a catalog.
/// No caller may persist a catalog without passing this function.
pub fn assemble_catalog(
    manifest_bytes: &[u8],
    files: &HashMap<String, Vec<u8>>,
) -> Result<Catalog, SyncError> {
    let manifest: CatalogManifest = serde_json::from_slice(manifest_bytes).map_err(|_| {
        SyncError::new(
            SyncErrorCategory::Schema,
            "Catalog manifest is not valid JSON.",
            "manifest_json_invalid",
        )
    })?;
    if manifest.schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(SyncError::new(
            SyncErrorCategory::Schema,
            "Catalog schema version is not supported by this application.",
            "unsupported_schema_version",
        ));
    }
    let listed: HashSet<&str> = manifest.files.iter().map(|f| f.path.as_str()).collect();
    if listed.len() != manifest.files.len()
        || !ALLOWED_MANIFEST_PATHS.iter().all(|p| listed.contains(p))
    {
        return Err(SyncError::new(
            SyncErrorCategory::Schema,
            "Catalog manifest file list is incomplete or contains duplicates.",
            "manifest_file_list_invalid",
        ));
    }
    for entry in &manifest.files {
        let bytes = files.get(&entry.path).ok_or_else(|| {
            SyncError::new(
                SyncErrorCategory::Integrity,
                "A catalog file declared in the manifest is missing.",
                "missing_catalog_file",
            )
        })?;
        verify_catalog_file(&entry.path, bytes, &entry.sha256, entry.size_bytes)?;
    }

    let providers = parse_array(&files["providers.json"])?;
    let models = parse_array(&files["models.json"])?;
    let access_options = parse_array(&files["access-options.json"])?;
    let evidence = parse_array(&files["evidence.json"])?;
    let changelog = parse_array(&files["changelog.json"])?;

    let catalog = Catalog {
        manifest,
        providers,
        models,
        access_options,
        evidence,
        changelog,
    };
    validate_catalog(&catalog).map_err(|errors| {
        SyncError::new(
            SyncErrorCategory::Schema,
            "Catalog failed schema or business-rule validation; previous catalog kept.",
            format!("catalog_rules_failed:{}", errors.len()),
        )
    })?;
    Ok(catalog)
}

fn parse_array<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>, SyncError> {
    serde_json::from_slice(bytes).map_err(|_| {
        SyncError::new(
            SyncErrorCategory::Schema,
            "Catalog data failed JSON schema parsing.",
            "catalog_array_invalid",
        )
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn fixture_files() -> (Vec<u8>, HashMap<String, Vec<u8>>) {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog");
        let manifest = std::fs::read(format!("{root}/manifest.json")).unwrap();
        let mut files = HashMap::new();
        for path in ALLOWED_MANIFEST_PATHS {
            files.insert(
                path.to_owned(),
                std::fs::read(format!("{root}/{path}")).unwrap(),
            );
        }
        (manifest, files)
    }

    #[test]
    fn seed_catalog_passes_full_integrity_verification() {
        let (manifest, files) = fixture_files();
        let catalog = assemble_catalog(&manifest, &files).unwrap();
        assert_eq!(catalog.manifest.catalog_version, 1);
        assert_eq!(catalog.providers.len(), 3);
    }

    #[test]
    fn corrupted_file_is_rejected() {
        let (manifest, mut files) = fixture_files();
        let bytes = files.get_mut("providers.json").unwrap();
        // Mutate in place so the byte size still matches and SHA-256 is exercised.
        bytes[0] = b'X';
        let err = assemble_catalog(&manifest, &files).unwrap_err();
        assert_eq!(err.category, SyncErrorCategory::Integrity);
        assert_eq!(err.safe_diagnostic, "sha256_mismatch");
    }

    #[test]
    fn unknown_file_path_is_rejected() {
        let err = verify_catalog_file("../secret.json", b"{}", &"0".repeat(64), 2).unwrap_err();
        assert_eq!(err.safe_diagnostic, "path_not_whitelisted");
    }

    #[test]
    fn base_url_policy_allows_only_trusted_https_origins() {
        assert!(validate_catalog_base_url(DEFAULT_CATALOG_BASE_URL).is_ok());
        assert!(
            validate_catalog_base_url("http://qaflowstudio.github.io/ModelRadar/catalog/").is_err()
        );
        assert!(validate_catalog_base_url("https://evil.example.com/catalog/").is_err());
        assert!(validate_catalog_base_url("https://qaflowstudio.github.io/../catalog/").is_err());
        assert!(validate_catalog_base_url("https://user@qaflowstudio.github.io/catalog/").is_err());
    }

    #[test]
    fn unsupported_schema_version_is_rejected() {
        let (mut manifest, files) = fixture_files();
        let mut value: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
        value["schema_version"] = serde_json::json!("9.0.0");
        manifest = serde_json::to_vec(&value).unwrap();
        let err = assemble_catalog(&manifest, &files).unwrap_err();
        assert_eq!(err.category, SyncErrorCategory::Schema);
    }
}

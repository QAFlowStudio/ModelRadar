use std::collections::HashMap;
use std::io::Read;
use std::sync::Mutex;
use std::time::Duration;

use modelradar_catalog_sync::{
    assemble_catalog, validate_catalog_base_url, SyncError, SyncErrorCategory,
    DEFAULT_CATALOG_BASE_URL, TRUSTED_CATALOG_HOSTS,
};
use modelradar_domain::{
    CatalogManifest, ALLOWED_MANIFEST_PATHS, MAX_CATALOG_FILE_BYTES, SUPPORTED_SCHEMA_VERSION,
};
use modelradar_storage::{CatalogRepository, CatalogSyncState};
use serde::Serialize;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_DOWNLOAD_BYTES: usize = MAX_CATALOG_FILE_BYTES as usize + 1;

#[derive(Debug, Clone, Serialize)]
pub struct SyncReport {
    pub catalog_version: u64,
    pub providers: usize,
    pub models: usize,
    pub access_options: usize,
    pub completed_at: String,
}

pub fn now_rfc3339() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn error(category: SyncErrorCategory, message: &str, diagnostic: &str) -> SyncError {
    SyncError {
        category,
        user_message: message.to_owned(),
        safe_diagnostic: diagnostic.to_owned(),
    }
}

fn fetch_static_file(client: &reqwest::blocking::Client, url: &str) -> Result<Vec<u8>, SyncError> {
    let response = client.get(url).send().map_err(|err| {
        error(
            SyncErrorCategory::Network,
            "Unable to reach the public catalog source. Local cached catalog is still available.",
            &format!("network_request_failed:{}", err.status().is_some()),
        )
    })?;
    if !response.status().is_success() {
        return Err(error(
            SyncErrorCategory::Network,
            "The public catalog source returned an error. Local cached catalog is unchanged.",
            &format!("http_status_{}", response.status().as_u16()),
        ));
    }
    let final_host = response
        .url()
        .host_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !TRUSTED_CATALOG_HOSTS.contains(&final_host.as_str()) {
        return Err(error(
            SyncErrorCategory::InvalidSource,
            "Catalog download was redirected to an untrusted host.",
            "redirect_untrusted_host",
        ));
    }
    let mut bytes = Vec::new();
    response
        .take(MAX_DOWNLOAD_BYTES as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| {
            error(
                SyncErrorCategory::Network,
                "Catalog download was interrupted.",
                "download_interrupted",
            )
        })?;
    if bytes.is_empty() || bytes.len() as u64 > MAX_CATALOG_FILE_BYTES {
        return Err(error(
            SyncErrorCategory::Integrity,
            "Catalog download exceeded the allowed size limit.",
            "download_size_invalid",
        ));
    }
    Ok(bytes)
}

/// Downloads static public catalog files, verifies integrity and domain rules, then
/// swaps the local catalog inside one SQLite transaction. Any failure leaves the
/// last-known-good catalog untouched.
pub fn sync_catalog_blocking(
    repository: &Mutex<CatalogRepository>,
    base_url: &str,
) -> Result<SyncReport, SyncError> {
    let base_url = validate_catalog_base_url(base_url)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .map_err(|_| {
            error(
                SyncErrorCategory::Network,
                "Unable to initialize the catalog HTTP client.",
                "client_init_failed",
            )
        })?;

    let manifest_bytes = fetch_static_file(&client, &format!("{base_url}manifest.json"))?;
    let manifest: CatalogManifest = serde_json::from_slice(&manifest_bytes).map_err(|_| {
        error(
            SyncErrorCategory::Schema,
            "Catalog manifest is invalid.",
            "manifest_json_invalid",
        )
    })?;
    if manifest.schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(error(
            SyncErrorCategory::Schema,
            "Catalog schema version is not supported.",
            "unsupported_schema_version",
        ));
    }

    let mut files = HashMap::new();
    for entry in &manifest.files {
        if !ALLOWED_MANIFEST_PATHS.contains(&entry.path.as_str()) {
            return Err(error(
                SyncErrorCategory::Integrity,
                "Catalog manifest contains a disallowed file path.",
                "path_not_whitelisted",
            ));
        }
        let bytes = fetch_static_file(&client, &format!("{base_url}{}", entry.path))?;
        files.insert(entry.path.clone(), bytes);
    }

    let catalog = assemble_catalog(&manifest_bytes, &files)?;
    let report = SyncReport {
        catalog_version: catalog.manifest.catalog_version,
        providers: catalog.providers.len(),
        models: catalog.models.len(),
        access_options: catalog.access_options.len(),
        completed_at: now_rfc3339(),
    };

    let mut repo = repository.lock().map_err(|_| {
        error(
            SyncErrorCategory::Storage,
            "Local database is busy; catalog was not updated.",
            "repository_lock_poisoned",
        )
    })?;
    repo.replace_catalog(&catalog).map_err(|_| {
        error(
            SyncErrorCategory::Storage,
            "Local database rejected the catalog update; previous version kept.",
            "catalog_replace_failed",
        )
    })?;
    repo.update_sync_state(&CatalogSyncState {
        last_successful_sync: Some(report.completed_at.clone()),
        last_error: None,
        last_attempt_at: Some(report.completed_at.clone()),
    })
    .map_err(|_| {
        error(
            SyncErrorCategory::Storage,
            "Unable to record sync status.",
            "sync_state_update_failed",
        )
    })?;
    Ok(report)
}

pub fn record_sync_failure(repository: &Mutex<CatalogRepository>, err: &SyncError) {
    if let Ok(repo) = repository.lock() {
        let now = now_rfc3339();
        let _ = repo.update_sync_state(&CatalogSyncState {
            last_successful_sync: repo.sync_state().ok().and_then(|s| s.last_successful_sync),
            last_error: Some(format!("{:?}: {}", err.category, err.safe_diagnostic)),
            last_attempt_at: Some(now),
        });
    }
}

pub fn default_catalog_base_url() -> String {
    DEFAULT_CATALOG_BASE_URL.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_catalog_base_url_passes_trusted_source_policy() {
        assert!(validate_catalog_base_url(&default_catalog_base_url()).is_ok());
    }

    #[test]
    fn timestamp_is_rfc3339_utc() {
        let value = now_rfc3339();
        assert_eq!(value.len(), 20);
        assert!(value.ends_with('Z'));
    }
}

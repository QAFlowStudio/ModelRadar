use modelradar_domain::{CatalogDetail, CatalogListItem, CatalogQuery};
use modelradar_storage::{CatalogSyncState, LibraryItem, LibraryTarget};
use serde::Serialize;
use tauri::State;

use crate::app_state::AppState;
use crate::sync::{
    default_catalog_base_url, record_sync_failure, sync_catalog_blocking, SyncReport,
};

#[derive(Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub platform: &'static str,
}

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        name: "ModelRadar",
        version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS,
    }
}

#[derive(Serialize)]
pub struct CatalogSyncStatus {
    pub catalog_version: Option<u64>,
    pub source_url: String,
    pub state: CatalogSyncState,
}

#[tauri::command]
pub fn catalog_list(
    query: CatalogQuery,
    state: State<'_, AppState>,
) -> Result<Vec<CatalogListItem>, String> {
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.list_items(&query)
        .map_err(|err| format!("catalog_query_failed: {err}"))
}

#[tauri::command]
pub fn catalog_get_detail(
    model_id: String,
    state: State<'_, AppState>,
) -> Result<Option<CatalogDetail>, String> {
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.get_detail(&model_id)
        .map_err(|err| format!("catalog_detail_failed: {err}"))
}

#[tauri::command]
pub fn catalog_sync_status(state: State<'_, AppState>) -> Result<CatalogSyncStatus, String> {
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    Ok(CatalogSyncStatus {
        catalog_version: repo
            .catalog_version()
            .map_err(|err| format!("catalog_version_failed: {err}"))?,
        source_url: state.catalog_base_url.clone(),
        state: repo
            .sync_state()
            .map_err(|err| format!("sync_state_failed: {err}"))?,
    })
}

#[tauri::command]
pub async fn catalog_sync_now(state: State<'_, AppState>) -> Result<SyncReport, String> {
    let repository = state.repository.clone();
    let base_url = state.catalog_base_url.clone();
    let result =
        tauri::async_runtime::spawn_blocking(move || sync_catalog_blocking(&repository, &base_url))
            .await
            .map_err(|_| "Catalog sync task failed to complete".to_owned())?;

    match result {
        Ok(report) => Ok(report),
        Err(err) => {
            record_sync_failure(&state.repository, &err);
            Err(format!("{}: {}", err.user_message, err.safe_diagnostic))
        }
    }
}

#[tauri::command]
pub fn library_upsert(item: LibraryItem, state: State<'_, AppState>) -> Result<(), String> {
    if !modelradar_domain::is_valid_stable_id(&item.target_id) {
        return Err("Invalid library target identifier".to_owned());
    }
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.upsert_library_item(&item)
        .map_err(|err| format!("library_upsert_failed: {err}"))
}

#[tauri::command]
pub fn library_get(
    target_type: String,
    target_id: String,
    state: State<'_, AppState>,
) -> Result<Option<LibraryItem>, String> {
    let target = match target_type.as_str() {
        "model" => LibraryTarget::Model,
        "access_option" => LibraryTarget::AccessOption,
        _ => return Err("Unsupported library target type".to_owned()),
    };
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.get_library_item(target, &target_id)
        .map_err(|err| format!("library_get_failed: {err}"))
}

#[tauri::command]
pub fn library_list_favorites(state: State<'_, AppState>) -> Result<Vec<LibraryItem>, String> {
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.list_favorites()
        .map_err(|err| format!("library_list_failed: {err}"))
}

pub fn resolve_catalog_base_url() -> String {
    std::env::var("MODELRADAR_CATALOG_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(default_catalog_base_url)
}

#[cfg(test)]
mod tests {
    use super::get_app_info;

    #[test]
    fn app_info_exposes_package_name_version_and_runtime_platform() {
        let info = get_app_info();
        assert_eq!(info.name, "ModelRadar");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.platform, std::env::consts::OS);
    }
}

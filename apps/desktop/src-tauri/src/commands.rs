use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

use modelradar_credentials::{validate_api_key, CredentialRef, CredentialStore};
use modelradar_domain::{
    validate_provider_config_draft, ActiveModelRef, CatalogDetail, CatalogListItem, CatalogQuery,
    ProviderConfig, ProviderConfigDraft, ProviderConfigView,
};
use modelradar_runtime::{ChatRequest, ChatResponse, ConnectionStatus, StreamEvent};
use modelradar_storage::{CatalogSyncState, LibraryItem, LibraryTarget};
use serde::Serialize;
use tauri::ipc::Channel;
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

fn to_view(config: &ProviderConfig, has_credential: bool) -> ProviderConfigView {
    ProviderConfigView {
        config_id: config.config_id.clone(),
        provider_id: config.provider_id.clone(),
        display_name: config.display_name.clone(),
        base_url: config.base_url.clone(),
        protocol: config.protocol,
        enabled: config.enabled,
        has_credential,
        updated_at: config.updated_at.clone(),
    }
}

fn new_config_id(draft: &ProviderConfigDraft) -> String {
    let mut hasher = DefaultHasher::new();
    draft.provider_id.hash(&mut hasher);
    draft.base_url.hash(&mut hasher);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    nanos.hash(&mut hasher);
    format!("cfg-{:016x}", hasher.finish())
}

#[tauri::command]
pub fn provider_config_list(state: State<'_, AppState>) -> Result<Vec<ProviderConfigView>, String> {
    let configs = {
        let repo = state
            .repository
            .lock()
            .map_err(|_| "Local database is busy".to_owned())?;
        repo.list_provider_configs()
            .map_err(|err| format!("provider_config_list_failed: {err}"))?
    };
    let mut views = Vec::new();
    for config in configs {
        let has_credential = match CredentialRef::for_provider_config(&config.config_id) {
            Ok(reference) => state
                .credentials
                .exists(&reference)
                .map_err(|err| err.user_message)?,
            Err(err) => return Err(err.user_message),
        };
        views.push(to_view(&config, has_credential));
    }
    Ok(views)
}

#[tauri::command]
pub fn provider_config_save(
    draft: ProviderConfigDraft,
    api_key: String,
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<ProviderConfigView, String> {
    let canonical_url = validate_provider_config_draft(&draft).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| error.message)
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    let secret = validate_api_key(&api_key).map_err(|err| err.user_message)?;
    let config_id = new_config_id(&draft);
    let reference =
        CredentialRef::for_provider_config(&config_id).map_err(|err| err.user_message)?;

    // Write OS credential first, then metadata; compensate if metadata persistence fails.
    state
        .credentials
        .set(&reference, &secret)
        .map_err(|err| err.user_message)?;

    let now = crate::sync::now_rfc3339();
    let config = ProviderConfig {
        config_id: config_id.clone(),
        provider_id: draft.provider_id.clone(),
        display_name: draft.display_name.trim().to_owned(),
        base_url: canonical_url,
        protocol: draft.protocol,
        credential_ref: reference.as_str().to_owned(),
        enabled,
        created_at: now.clone(),
        updated_at: now,
    };
    let save_result = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())
        .and_then(|repo| {
            repo.upsert_provider_config(&config)
                .map_err(|err| err.to_string())
        });
    if let Err(err) = save_result {
        let _ = state.credentials.delete(&reference);
        return Err(format!("Unable to save provider configuration: {err}"));
    }
    Ok(to_view(&config, true))
}

#[tauri::command]
pub fn provider_config_delete(config_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let reference =
        CredentialRef::for_provider_config(&config_id).map_err(|err| err.user_message)?;
    let removed = {
        let repo = state
            .repository
            .lock()
            .map_err(|_| "Local database is busy".to_owned())?;
        repo.delete_provider_config(&config_id)
            .map_err(|err| format!("provider_config_delete_failed: {err}"))?
    };
    if !removed {
        return Err("Provider configuration was not found.".to_owned());
    }
    state.credentials.delete(&reference).map_err(|err| {
        format!(
            "Configuration deleted, but credential cleanup failed: {}",
            err.user_message
        )
    })?;
    Ok(())
}

#[tauri::command]
pub async fn provider_test_connection(
    config_id: String,
    state: State<'_, AppState>,
) -> Result<ConnectionStatus, String> {
    let config = {
        let repo = state
            .repository
            .lock()
            .map_err(|_| "Local database is busy".to_owned())?;
        repo.get_provider_config(&config_id)
            .map_err(|err| format!("provider_config_get_failed: {err}"))?
    };
    let config = config.ok_or_else(|| "Provider configuration was not found.".to_owned())?;
    let runtime = state.runtime.clone();
    let credentials = state.credentials.clone();
    tauri::async_runtime::spawn_blocking(move || {
        runtime.test_connection(&config, credentials.as_ref())
    })
    .await
    .map_err(|_| "Connection test task failed to complete".to_owned())?
    .map_err(|err| format!("{} ({})", err.user_message, err.safe_diagnostic))
}

#[tauri::command]
pub fn model_get_active(state: State<'_, AppState>) -> Result<Option<ActiveModelRef>, String> {
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.get_active_model()
        .map_err(|err| format!("active_model_get_failed: {err}"))
}

#[tauri::command]
pub fn model_set_active(active: ActiveModelRef, state: State<'_, AppState>) -> Result<(), String> {
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.set_active_model(&active)
        .map_err(|err| format!("active_model_set_failed: {err}"))
}

fn load_chat_config(config_id: &str, state: &AppState) -> Result<ProviderConfig, String> {
    let repo = state
        .repository
        .lock()
        .map_err(|_| "Local database is busy".to_owned())?;
    repo.get_provider_config(config_id)
        .map_err(|err| format!("provider_config_get_failed: {err}"))?
        .ok_or_else(|| "Provider configuration was not found.".to_owned())
}

#[tauri::command]
pub async fn model_chat(
    config_id: String,
    request: ChatRequest,
    state: State<'_, AppState>,
) -> Result<ChatResponse, String> {
    let config = load_chat_config(&config_id, &state)?;
    let runtime = state.runtime.clone();
    let credentials = state.credentials.clone();
    tauri::async_runtime::spawn_blocking(move || {
        runtime.chat(&config, &request, credentials.as_ref())
    })
    .await
    .map_err(|_| "Model call task failed to complete".to_owned())?
    .map_err(|err| format!("{} ({})", err.user_message, err.safe_diagnostic))
}

#[tauri::command]
pub async fn model_chat_stream(
    config_id: String,
    request: ChatRequest,
    channel: Channel<StreamEvent>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let config = load_chat_config(&config_id, &state)?;
    let runtime = state.runtime.clone();
    let credentials = state.credentials.clone();
    let cancel = state.cancels.register(request.request_id.clone());
    let request_id = request.request_id.clone();

    let result = tauri::async_runtime::spawn_blocking(move || {
        runtime.stream_chat(
            &config,
            &request,
            credentials.as_ref(),
            &cancel,
            &mut |event| {
                let _ = channel.send(event);
            },
        )
    })
    .await
    .map_err(|_| "Model streaming task failed to complete".to_owned())?;
    state.cancels.unregister(&request_id);
    result.map_err(|err| format!("{} ({})", err.user_message, err.safe_diagnostic))
}

#[tauri::command]
pub fn model_chat_cancel(request_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.cancels.cancel(&request_id))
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

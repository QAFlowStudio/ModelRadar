mod app_state;
mod bootstrap;
mod commands;
mod sync;

use tauri::Manager;

use app_state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| -> Result<(), Box<dyn std::error::Error>> {
            let data_dir = app.path().app_data_dir()?;
            let repository =
                bootstrap::bootstrap_repository(&data_dir).map_err(std::io::Error::other)?;
            app.manage(AppState::new(
                repository,
                commands::resolve_catalog_base_url(),
                app_state::default_credential_store(),
                app_state::default_runtime(),
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::catalog_list,
            commands::catalog_get_detail,
            commands::catalog_sync_status,
            commands::catalog_sync_now,
            commands::library_upsert,
            commands::library_get,
            commands::library_list_favorites,
            commands::provider_config_list,
            commands::provider_config_save,
            commands::provider_config_delete,
            commands::provider_test_connection,
            commands::model_get_active,
            commands::model_set_active,
            commands::model_chat,
            commands::model_chat_stream,
            commands::model_chat_cancel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ModelRadar desktop application");
}

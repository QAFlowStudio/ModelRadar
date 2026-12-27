mod app_state;
mod bootstrap;
mod commands;
mod sync;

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
        ])
        .run(tauri::generate_context!())
        .expect("error while running ModelRadar desktop application");
}

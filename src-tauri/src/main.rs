#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clipboard;
mod config;
mod database;
mod hotkeys;
mod notes;
mod tray;
mod websites;
mod window_manager;

use database::Database;
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    db: Arc<Database>,
}

#[tauri::command]
async fn get_config_value(state: tauri::State<'_, AppState>, key: String) -> Result<Option<String>, String> {
    state.db.get_config(&key).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_config_value(state: tauri::State<'_, AppState>, key: String, value: String) -> Result<(), String> {
    state.db.set_config(&key, &value).await.map_err(|e| e.to_string())
}

#[tokio::main]
async fn main() {
    // Initialize database
    // For MVP, store in current directory's .data folder
    let data_dir = std::env::current_dir()
        .unwrap()
        .join(".data");

    let db = Database::new(&data_dir)
        .await
        .expect("Failed to initialize database");

    let state = AppState { db: Arc::new(db) };

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_config_value,
            set_config_value,
        ])
        .setup(|app| {
            // Set up system tray
            // TODO: tray::setup_tray(app)?;

            // Register global hotkeys
            // TODO: hotkeys::register_hotkeys(app)?;

            // Start clipboard listener
            // TODO: clipboard::start_listener(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

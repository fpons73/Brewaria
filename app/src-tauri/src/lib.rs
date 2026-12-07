pub mod db;
pub mod error;
pub mod import;
pub mod models;
pub mod paths;
pub mod repo;

use std::sync::Mutex;

use rusqlite::Connection;
use tauri::Manager;

use crate::paths::DataPaths;

/// Shared application state managed by Tauri.
pub struct AppState {
    pub paths: DataPaths,
    pub db: Mutex<Connection>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let root = app.path().app_data_dir()?;
            let paths = DataPaths::ensure(&root)?;
            let conn = db::open(&paths.database)?;
            app.manage(AppState {
                paths,
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

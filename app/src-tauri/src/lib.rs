pub mod commands;
pub mod db;
pub mod error;
pub mod import;
pub mod models;
pub mod paths;
pub mod repo;
pub mod services;

use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;
use tauri::Manager;

use crate::error::{AppError, AppResult};
use crate::paths::DataPaths;

/// Shared application state managed by Tauri.
pub struct AppState {
    pub paths: DataPaths,
    pub db: Mutex<Connection>,
}

impl AppState {
    /// Locks the single SQLite connection.
    pub fn db(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.db.lock().map_err(|_| {
            AppError::Io(std::io::Error::other(
                "La conexión con la base de datos quedó bloqueada",
            ))
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let root = app.path().app_data_dir()?;
            let paths = DataPaths::ensure(&root)?;
            let conn = db::open(&paths.database)?;
            repo::countries::backfill_flag_codes(&conn)?;
            app.manage(AppState {
                paths,
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::beers::list_beers,
            commands::beers::get_beer,
            commands::beers::create_beer,
            commands::beers::update_beer,
            commands::beers::delete_beer,
            commands::beers::restore_beer,
            commands::items::list_items,
            commands::items::get_item,
            commands::items::create_item,
            commands::items::update_item,
            commands::items::delete_item,
            commands::items::restore_item,
            commands::catalog::list_countries,
            commands::catalog::list_breweries,
            commands::catalog::list_families,
            commands::trash::list_trash,
            commands::trash::empty_trash,
            commands::photos::list_photos,
            commands::photos::add_photo_from_path,
            commands::photos::pick_and_add_photos,
            commands::photos::reorder_photos,
            commands::photos::delete_photo,
            commands::photos::get_data_root,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

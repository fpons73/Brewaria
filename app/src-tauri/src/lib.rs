pub mod commands;
pub mod db;
pub mod error;
pub mod import;
pub mod models;
pub mod paths;
pub mod repo;
pub mod services;

use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;
use tauri::Manager;

use crate::error::{AppError, AppResult};
use crate::paths::DataPaths;

/// Shared application state managed by Tauri.
pub struct AppState {
    pub paths: DataPaths,
    pub db: Mutex<Connection>,
    /// Set by `cancel_import`; checked by the running import between rows.
    pub import_cancel: AtomicBool,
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

/// Data folder: `%APPDATA%\com.fpons.brewaria`. Debug builds honour `BREWARIA_DATA_DIR` so
/// development can use a throwaway catalog without touching the real one.
fn data_root(app: &tauri::App) -> tauri::Result<std::path::PathBuf> {
    if cfg!(debug_assertions)
        && let Some(dir) = std::env::var_os("BREWARIA_DATA_DIR")
    {
        return Ok(std::path::PathBuf::from(dir));
    }
    app.path().app_data_dir()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let root = data_root(app)?;
            let paths = DataPaths::ensure(&root)?;
            // Photos are served through the `asset:` protocol; only this folder is readable.
            app.asset_protocol_scope()
                .allow_directory(&paths.photos, true)?;
            let conn = db::open(&paths.database)?;
            repo::countries::backfill_flag_codes(&conn)?;
            app.manage(AppState {
                paths,
                db: Mutex::new(conn),
                import_cancel: AtomicBool::new(false),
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
            commands::import::pick_import_file,
            commands::import::preview_import,
            commands::import::run_import,
            commands::import::cancel_import,
            commands::import::list_imports,
            commands::export::export_catalog,
            commands::export::export_import_errors,
            commands::stats::get_stats,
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

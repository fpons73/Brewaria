//! Settings, backups and app information (04-API-Y-FLUJOS §3.6, 05-UI-UX §2.8).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::AppState;
use crate::db;
use crate::error::{AppError, AppResult};
use crate::repo::settings::{self, SettingsDto};
use crate::services::backup::{self, BackupSummary};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPathsDto {
    pub root: String,
    pub database: String,
    pub photos: String,
    pub backups: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub schema_version: i64,
    pub read_only: bool,
    pub restored_from: Option<String>,
    pub startup_warning: Option<String>,
    pub paths: DataPathsDto,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Folder {
    Data,
    Photos,
    Backups,
}

async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|e| AppError::Io(std::io::Error::other(e.to_string())))?
}

#[tauri::command]
pub fn get_app_info(app: AppHandle, state: State<'_, AppState>) -> AppResult<AppInfo> {
    let conn = state.db()?;
    let display = |p: &std::path::Path| p.display().to_string();
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        schema_version: db::schema_version(&conn)?,
        read_only: state.read_only,
        restored_from: state.restored_from.clone(),
        startup_warning: state.startup_warning.clone(),
        paths: DataPathsDto {
            root: display(&state.paths.root),
            database: display(&state.paths.database),
            photos: display(&state.paths.photos),
            backups: display(&state.paths.backups),
        },
    })
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<SettingsDto> {
    let conn = state.db()?;
    settings::all(&conn)
}

#[tauri::command]
pub fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> AppResult<SettingsDto> {
    let conn = state.db()?;
    settings::set(&conn, &key, &value)?;
    settings::all(&conn)
}

#[tauri::command]
pub fn open_data_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    which: Folder,
) -> AppResult<()> {
    let path = match which {
        Folder::Data => &state.paths.root,
        Folder::Photos => &state.paths.photos,
        Folder::Backups => &state.paths.backups,
    };
    app.opener()
        .open_path(path.display().to_string(), None::<&str>)
        .map_err(|e| AppError::Io(std::io::Error::other(e.to_string())))
}

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> AppResult<Vec<BackupSummary>> {
    backup::list(&state.paths)
}

/// Manual backup, or the automatic one at start (`manual: false`), which only runs when the
/// last backup is older than 24 h and returns `null` otherwise. A read-only instance never
/// backs up automatically.
#[tauri::command]
pub async fn run_backup(app: AppHandle, manual: bool) -> AppResult<Option<BackupSummary>> {
    blocking(move || {
        let state = app.state::<AppState>();
        if !manual && state.read_only {
            return Ok(None);
        }
        state.ensure_writable()?;
        let conn = state.db()?;
        if !manual && !backup::is_due(&conn)? {
            return Ok(None);
        }
        backup::run(&conn, &state.paths).map(Some)
    })
    .await
}

/// Opens the file dialog for a backup ZIP outside the list. Returns `null` when cancelled.
#[tauri::command]
pub async fn pick_backup_file(app: AppHandle) -> AppResult<Option<BackupSummary>> {
    let backups = app.state::<AppState>().paths.backups.clone();
    let picked = app
        .dialog()
        .file()
        .set_title("Elegir backup")
        .set_directory(backups)
        .add_filter("Backup de Brewaria", &["zip"])
        .blocking_pick_file()
        .and_then(|f| f.into_path().ok());
    match picked {
        Some(path) => backup::list_one(&path).map(Some),
        None => Ok(None),
    }
}

/// Checks the backup, stages it and restarts the app, which swaps the data in at start.
#[tauri::command]
pub async fn restore_backup(app: AppHandle, path: String) -> AppResult<()> {
    let handle = app.clone();
    blocking(move || {
        let state = handle.state::<AppState>();
        state.ensure_writable()?;
        backup::stage_restore(&state.paths, &PathBuf::from(path))?;
        Ok(())
    })
    .await?;
    app.restart()
}

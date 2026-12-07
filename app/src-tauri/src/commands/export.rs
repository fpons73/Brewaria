//! Export commands (PRD H7, 04-API-Y-FLUJOS §3.6). Without `path`, a save dialog asks for one;
//! cancelling it returns `null` and writes nothing.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::models::BeerFilter;
use crate::services::export::{self, ExportFormat, ExportResult};
use crate::services::import;

fn ask_path(app: &AppHandle, title: &str, file_name: &str, extension: &str) -> Option<PathBuf> {
    app.dialog()
        .file()
        .set_title(title)
        .set_file_name(file_name)
        .add_filter(extension.to_uppercase(), &[extension])
        .blocking_save_file()
        .and_then(|f| f.into_path().ok())
}

async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|e| AppError::Io(std::io::Error::other(e.to_string())))?
}

#[tauri::command]
pub async fn export_catalog(
    app: AppHandle,
    format: ExportFormat,
    filter: Option<BeerFilter>,
    path: Option<String>,
) -> AppResult<Option<ExportResult>> {
    blocking(move || {
        let extension = format.extension();
        let path = match path {
            Some(path) => PathBuf::from(path),
            None => match ask_path(
                &app,
                "Exportar catálogo",
                &format!("brewaria.{extension}"),
                extension,
            ) {
                Some(path) => path,
                None => return Ok(None),
            },
        };
        let state = app.state::<AppState>();
        let conn = state.db()?;
        export::export_catalog(&conn, format, &filter.unwrap_or_default(), &path).map(Some)
    })
    .await
}

/// Writes the errors and warnings of an import to CSV. Returns the path, or `null` if cancelled.
#[tauri::command]
pub async fn export_import_errors(
    app: AppHandle,
    import_id: i64,
    path: Option<String>,
) -> AppResult<Option<String>> {
    blocking(move || {
        let path = match path {
            Some(path) => PathBuf::from(path),
            None => match ask_path(
                &app,
                "Exportar errores de importación",
                &format!("importacion-{import_id}-errores.csv"),
                "csv",
            ) {
                Some(path) => path,
                None => return Ok(None),
            },
        };
        let state = app.state::<AppState>();
        let conn = state.db()?;
        let issues = import::issues(&conn, import_id)?;
        export::export_issues(&path, &issues)?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

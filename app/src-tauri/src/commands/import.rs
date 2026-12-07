//! Import commands (PRD H6, 04-API-Y-FLUJOS §3.5). File work runs off the main thread.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::services::import::{self, ImportOptions, ImportPreview, ImportReport, ImportSummary};

/// Payload of the `import-progress` event.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImportProgress {
    done: usize,
    total: usize,
}

async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|e| AppError::Io(std::io::Error::other(e.to_string())))?
}

/// Opens the native file dialog for a CSV or XLSX file. Returns `null` when cancelled.
#[tauri::command]
pub async fn pick_import_file(app: AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .set_title("Importar archivo")
        .add_filter(
            "CSV o Excel",
            &["csv", "xlsx", "xlsm", "xls", "ods", "txt", "tsv"],
        )
        .blocking_pick_file()
        .and_then(|f| f.into_path().ok())
        .map(|p| p.display().to_string())
}

#[tauri::command]
pub async fn preview_import(path: String) -> AppResult<ImportPreview> {
    blocking(move || import::preview(&PathBuf::from(path))).await
}

/// Imports a file in one transaction; emits `import-progress` and stops on `cancel_import`.
#[tauri::command]
pub async fn run_import(
    app: AppHandle,
    path: String,
    options: ImportOptions,
) -> AppResult<ImportReport> {
    blocking(move || {
        let state = app.state::<AppState>();
        state.import_cancel.store(false, Ordering::Relaxed);
        let mut conn = state.db()?;
        let tx = conn.transaction()?;
        let report = import::run(
            &tx,
            &PathBuf::from(path),
            &options,
            &state.import_cancel,
            &mut |done, total| {
                let _ = app.emit("import-progress", ImportProgress { done, total });
            },
        )?;
        tx.commit()?;
        Ok(report)
    })
    .await
}

#[tauri::command]
pub fn cancel_import(state: State<'_, AppState>) {
    state.import_cancel.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub fn list_imports(state: State<'_, AppState>) -> AppResult<Vec<ImportSummary>> {
    let conn = state.db()?;
    import::list(&conn)
}

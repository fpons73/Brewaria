//! Trash commands (05-UI-UX §2.7).

use tauri::State;

use crate::AppState;
use crate::error::AppResult;
use crate::models::{PurgeResult, TrashEntry};
use crate::services::trash;

#[tauri::command]
pub fn list_trash(state: State<'_, AppState>) -> AppResult<Vec<TrashEntry>> {
    let conn = state.db()?;
    trash::list(&conn)
}

/// Permanently deletes the trash. Orphan photo files are removed after the commit.
#[tauri::command]
pub fn empty_trash(state: State<'_, AppState>) -> AppResult<PurgeResult> {
    state.ensure_writable()?;
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    let (mut result, hashes) = trash::purge_rows(&tx)?;
    tx.commit()?;
    result.files_removed = trash::remove_orphan_files(&conn, &state.paths, &hashes)?;
    Ok(result)
}

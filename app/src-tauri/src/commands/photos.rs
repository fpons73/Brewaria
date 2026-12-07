//! Photo commands (04-API-Y-FLUJOS §3.3). Thin wrappers: each opens a transaction, delegates to
//! [`crate::services::photos`] and removes orphan files only after the commit.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::AppState;
use crate::error::AppResult;
use crate::models::PhotoDto;
use crate::services::photos::{self, ALLOWED_EXTENSIONS, AddPhotosResult};

#[tauri::command]
pub fn list_photos(state: State<'_, AppState>, item_id: i64) -> AppResult<Vec<PhotoDto>> {
    let conn = state.db()?;
    photos::list(&conn, item_id)
}

#[tauri::command]
pub fn add_photo_from_path(
    state: State<'_, AppState>,
    item_id: i64,
    path: String,
) -> AppResult<PhotoDto> {
    state.ensure_writable()?;
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    let photo = photos::add_from_path(&tx, &state.paths, item_id, &PathBuf::from(path))?;
    tx.commit()?;
    Ok(photo)
}

/// Opens the native file dialog and adds the chosen images. Cancelling the dialog adds nothing.
#[tauri::command]
pub async fn pick_and_add_photos(app: AppHandle, item_id: i64) -> AppResult<AddPhotosResult> {
    app.state::<AppState>().ensure_writable()?;
    let picked = app
        .dialog()
        .file()
        .set_title("Añadir fotos")
        .add_filter("Imágenes", ALLOWED_EXTENSIONS)
        .blocking_pick_files();
    let Some(files) = picked else {
        return Ok(AddPhotosResult::default());
    };
    let sources: Vec<PathBuf> = files
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .collect();

    let state = app.state::<AppState>();
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    let result = photos::add_many(&tx, &state.paths, item_id, &sources)?;
    tx.commit()?;
    Ok(result)
}

#[tauri::command]
pub fn reorder_photos(
    state: State<'_, AppState>,
    item_id: i64,
    ordered_ids: Vec<i64>,
) -> AppResult<Vec<PhotoDto>> {
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    let result = photos::reorder(&tx, item_id, &ordered_ids)?;
    tx.commit()?;
    Ok(result)
}

#[tauri::command]
pub fn delete_photo(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.ensure_writable()?;
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    let sha256 = photos::delete_row(&tx, id)?;
    tx.commit()?;
    photos::remove_files_if_orphan(&conn, &state.paths, &sha256)?;
    Ok(())
}

/// Absolute data folder, used by the frontend to build `asset:` URLs for photos.
#[tauri::command]
pub fn get_data_root(state: State<'_, AppState>) -> String {
    state.paths.root.to_string_lossy().into_owned()
}

/// Photos of the whole catalog for the gallery (05-UI-UX §2.5).
#[tauri::command]
pub fn list_gallery(
    state: State<'_, AppState>,
    filter: Option<crate::repo::gallery::GalleryFilter>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> AppResult<crate::models::Paged<crate::repo::gallery::GalleryPhoto>> {
    let conn = state.db()?;
    crate::repo::gallery::list(
        &conn,
        &filter.unwrap_or_default(),
        page.unwrap_or(1),
        page_size.unwrap_or(120),
    )
}

//! Item commands (04-API-Y-FLUJOS §3.2).

use rusqlite::Connection;
use tauri::State;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::models::{CreateItemResult, ItemDetail, ItemDto, ItemFilter, ItemInput, Paged};
use crate::repo::items;
use crate::services::photos;

fn detail(conn: &Connection, id: i64) -> AppResult<ItemDetail> {
    let item = items::get(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("Pieza {id} no encontrada")))?;
    let photos = photos::list(conn, id)?;
    Ok(ItemDetail { item, photos })
}

#[tauri::command]
pub fn list_items(
    state: State<'_, AppState>,
    filter: Option<ItemFilter>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> AppResult<Paged<ItemDto>> {
    let conn = state.db()?;
    items::list(
        &conn,
        &filter.unwrap_or_default(),
        page.unwrap_or(1),
        page_size.unwrap_or(100),
    )
}

#[tauri::command]
pub fn get_item(state: State<'_, AppState>, id: i64) -> AppResult<ItemDetail> {
    let conn = state.db()?;
    detail(&conn, id)
}

/// Adds an item. With the same Colnect code as a live item of that beer and kind, the quantity
/// is added to it (`merged: true`) unless `forceNew` is set (H2).
#[tauri::command]
pub fn create_item(
    state: State<'_, AppState>,
    beer_id: i64,
    input: ItemInput,
    force_new: Option<bool>,
) -> AppResult<CreateItemResult> {
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    let created = items::create(&tx, beer_id, &input, force_new.unwrap_or(false))?;
    tx.commit()?;
    Ok(CreateItemResult {
        item: detail(&conn, created.id)?,
        merged: created.merged,
    })
}

#[tauri::command]
pub fn update_item(state: State<'_, AppState>, id: i64, input: ItemInput) -> AppResult<ItemDetail> {
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    items::update(&tx, id, &input)?;
    tx.commit()?;
    detail(&conn, id)
}

#[tauri::command]
pub fn delete_item(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    items::soft_delete(&tx, id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn restore_item(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    items::restore(&tx, id)?;
    tx.commit()?;
    Ok(())
}

//! Beer commands (04-API-Y-FLUJOS §3.1).

use tauri::State;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::models::{BeerDetail, BeerDto, BeerFilter, BeerInput, Paged};
use crate::repo::{beers, items};
use rusqlite::Connection;

fn detail(conn: &Connection, id: i64) -> AppResult<BeerDetail> {
    let beer = beers::get(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("Cerveza {id} no encontrada")))?;
    let items = items::list_by_beer(conn, id)?;
    Ok(BeerDetail { beer, items })
}

#[tauri::command]
pub fn list_beers(
    state: State<'_, AppState>,
    filter: Option<BeerFilter>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> AppResult<Paged<BeerDto>> {
    let conn = state.db()?;
    beers::list(
        &conn,
        &filter.unwrap_or_default(),
        page.unwrap_or(1),
        page_size.unwrap_or(100),
    )
}

#[tauri::command]
pub fn get_beer(state: State<'_, AppState>, id: i64) -> AppResult<BeerDetail> {
    let conn = state.db()?;
    detail(&conn, id)
}

#[tauri::command]
pub fn create_beer(state: State<'_, AppState>, input: BeerInput) -> AppResult<BeerDetail> {
    beers::require_catalog_fields(&input)?;
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    let id = beers::create(&tx, &input)?;
    tx.commit()?;
    detail(&conn, id)
}

#[tauri::command]
pub fn update_beer(state: State<'_, AppState>, id: i64, input: BeerInput) -> AppResult<BeerDetail> {
    beers::require_catalog_fields(&input)?;
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    beers::update(&tx, id, &input)?;
    tx.commit()?;
    detail(&conn, id)
}

#[tauri::command]
pub fn delete_beer(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    beers::soft_delete(&tx, id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn restore_beer(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let mut conn = state.db()?;
    let tx = conn.transaction()?;
    beers::restore(&tx, id)?;
    tx.commit()?;
    Ok(())
}

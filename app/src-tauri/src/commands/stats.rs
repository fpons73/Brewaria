//! Statistics command (04-API-Y-FLUJOS §3.4).

use tauri::State;

use crate::AppState;
use crate::error::AppResult;
use crate::models::StatsDto;
use crate::repo::stats;

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> AppResult<StatsDto> {
    let conn = state.db()?;
    stats::get(&conn)
}

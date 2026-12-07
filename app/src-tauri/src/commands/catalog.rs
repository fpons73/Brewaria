//! Lookup lists for filters and forms.

use tauri::State;

use crate::AppState;
use crate::error::AppResult;
use crate::repo::beers;
use crate::repo::breweries::{self, BreweryDto};
use crate::repo::countries::{self, CountryDto};

#[tauri::command]
pub fn list_countries(state: State<'_, AppState>) -> AppResult<Vec<CountryDto>> {
    let conn = state.db()?;
    countries::list(&conn)
}

#[tauri::command]
pub fn list_breweries(
    state: State<'_, AppState>,
    country_id: Option<i64>,
) -> AppResult<Vec<BreweryDto>> {
    let conn = state.db()?;
    breweries::list(&conn, country_id)
}

#[tauri::command]
pub fn list_families(state: State<'_, AppState>) -> AppResult<Vec<String>> {
    let conn = state.db()?;
    beers::families(&conn)
}

//! Key/value settings (03-MODELO-DATOS §2.7).

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use crate::error::{AppError, AppResult};

pub const BACKUP_RETENTION: &str = "backup.retention";
pub const BACKUP_LAST_RUN: &str = "backup.last_run";
pub const UI_THEME: &str = "ui.theme";

pub const DEFAULT_RETENTION: u32 = 10;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub backup_retention: u32,
    pub backup_last_run: Option<String>,
    pub ui_theme: String,
}

pub fn get(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    Ok(conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
            row.get::<_, Option<String>>(0)
        })
        .optional()?
        .flatten())
}

/// Stores a value without validation; used by the app itself (e.g. `backup.last_run`).
pub(crate) fn put(conn: &Connection, key: &str, value: Option<&str>) -> AppResult<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

/// Stores a user-editable setting after validating it.
pub fn set(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    let value = value.trim();
    match key {
        BACKUP_RETENTION => {
            if !matches!(value.parse::<u32>(), Ok(1..=100)) {
                return Err(AppError::Validation(
                    "La retención debe ser un número entre 1 y 100".into(),
                ));
            }
        }
        UI_THEME => {
            if !matches!(value, "light" | "dark" | "system") {
                return Err(AppError::Validation(format!("Tema \"{value}\" no válido")));
            }
        }
        _ => {
            return Err(AppError::Validation(format!(
                "El ajuste \"{key}\" no se puede cambiar"
            )));
        }
    }
    put(conn, key, Some(value))
}

pub fn retention(conn: &Connection) -> AppResult<u32> {
    Ok(get(conn, BACKUP_RETENTION)?
        .and_then(|v| v.parse().ok())
        .filter(|n| *n >= 1)
        .unwrap_or(DEFAULT_RETENTION))
}

pub fn all(conn: &Connection) -> AppResult<SettingsDto> {
    Ok(SettingsDto {
        backup_retention: retention(conn)?,
        backup_last_run: get(conn, BACKUP_LAST_RUN)?,
        ui_theme: get(conn, UI_THEME)?.unwrap_or_else(|| "system".into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn defaults_come_from_the_migration() {
        let conn = open_in_memory().unwrap();
        assert_eq!(
            all(&conn).unwrap(),
            SettingsDto {
                backup_retention: 10,
                backup_last_run: None,
                ui_theme: "system".into()
            }
        );
    }

    #[test]
    fn validates_user_settings() {
        let conn = open_in_memory().unwrap();
        set(&conn, BACKUP_RETENTION, "5").unwrap();
        set(&conn, UI_THEME, "dark").unwrap();
        assert_eq!(retention(&conn).unwrap(), 5);
        assert_eq!(all(&conn).unwrap().ui_theme, "dark");

        for (key, value) in [
            (BACKUP_RETENTION, "0"),
            (BACKUP_RETENTION, "diez"),
            (UI_THEME, "pink"),
            (BACKUP_LAST_RUN, "2020-01-01"),
        ] {
            assert!(
                matches!(set(&conn, key, value), Err(AppError::Validation(_))),
                "{key}={value}"
            );
        }
        assert_eq!(retention(&conn).unwrap(), 5);
    }
}

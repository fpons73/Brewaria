use rusqlite::{Connection, OptionalExtension, params};

use crate::error::{AppError, AppResult};

/// Returns the id of the country with that name (case-insensitive), creating it if needed.
pub fn upsert(conn: &Connection, name: &str) -> AppResult<i64> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("El país es obligatorio".into()));
    }
    conn.execute(
        "INSERT INTO countries (name) VALUES (?1) ON CONFLICT (name) DO NOTHING",
        params![name],
    )?;
    Ok(conn.query_row(
        "SELECT id FROM countries WHERE name = ?1",
        params![name],
        |row| row.get(0),
    )?)
}

pub fn find_by_name(conn: &Connection, name: &str) -> AppResult<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM countries WHERE name = ?1",
            params![name.trim()],
            |row| row.get(0),
        )
        .optional()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn upsert_reuses_existing_country_ignoring_case_and_spaces() {
        let conn = open_in_memory().unwrap();
        let first = upsert(&conn, "España").unwrap();
        let second = upsert(&conn, "  españa ").unwrap();
        assert_eq!(first, second);
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM countries", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn upsert_rejects_blank_name() {
        let conn = open_in_memory().unwrap();
        assert_eq!(upsert(&conn, "  ").unwrap_err().code(), "VALIDATION");
    }

    #[test]
    fn find_by_name_returns_none_for_unknown_country() {
        let conn = open_in_memory().unwrap();
        assert_eq!(find_by_name(&conn, "Atlántida").unwrap(), None);
    }
}

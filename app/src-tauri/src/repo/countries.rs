use rusqlite::{Connection, OptionalExtension, params};

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::repo::country_codes;

/// A country with the number of live beers it has, for filters and badges.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountryDto {
    pub id: i64,
    pub name: String,
    pub iso2: Option<String>,
    pub beer_count: i64,
}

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
    let id: i64 = conn.query_row(
        "SELECT id FROM countries WHERE name = ?1",
        params![name],
        |row| row.get(0),
    )?;
    assign_flag_code(conn, id, name)?;
    Ok(id)
}

/// Sets the flag code of a country that has none, unless another country already uses it
/// (`iso2` is unique, e.g. "Holanda" and "Países Bajos").
fn assign_flag_code(conn: &Connection, id: i64, name: &str) -> AppResult<()> {
    if let Some(code) = country_codes::code_for(name) {
        conn.execute(
            "UPDATE countries SET iso2 = ?2
              WHERE id = ?1 AND iso2 IS NULL
                AND NOT EXISTS (SELECT 1 FROM countries WHERE iso2 = ?2)",
            params![id, code],
        )?;
    }
    Ok(())
}

/// Fills the flag code of every country created before codes were assigned.
pub fn backfill_flag_codes(conn: &Connection) -> AppResult<()> {
    let mut stmt = conn.prepare("SELECT id, name FROM countries WHERE iso2 IS NULL")?;
    let pending = stmt
        .query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (id, name) in pending {
        assign_flag_code(conn, id, &name)?;
    }
    Ok(())
}

/// Every country, ordered by name, with its live beer count.
pub fn list(conn: &Connection) -> AppResult<Vec<CountryDto>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.iso2,
                (SELECT COUNT(*) FROM beers b JOIN breweries br ON br.id = b.brewery_id
                  WHERE br.country_id = c.id AND b.deleted_at IS NULL)
           FROM countries c ORDER BY c.name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(CountryDto {
                id: row.get(0)?,
                name: row.get(1)?,
                iso2: row.get(2)?,
                beer_count: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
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
    fn upsert_assigns_the_flag_code_once() {
        let conn = open_in_memory().unwrap();
        let spain = upsert(&conn, "España").unwrap();
        let holland = upsert(&conn, "Holanda").unwrap();
        let netherlands = upsert(&conn, "Países Bajos").unwrap();
        let nomad = upsert(&conn, "Nómada").unwrap();
        let code = |id: i64| -> Option<String> {
            conn.query_row("SELECT iso2 FROM countries WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap()
        };
        assert_eq!(code(spain).as_deref(), Some("es"));
        assert_eq!(code(holland).as_deref(), Some("nl"));
        assert_eq!(code(netherlands), None);
        assert_eq!(code(nomad), None);
    }

    #[test]
    fn backfill_assigns_codes_to_existing_countries() {
        let conn = open_in_memory().unwrap();
        conn.execute("INSERT INTO countries (name) VALUES ('Bélgica')", [])
            .unwrap();
        backfill_flag_codes(&conn).unwrap();
        let rows = list(&conn).unwrap();
        assert_eq!(rows[0].iso2.as_deref(), Some("be"));
        assert_eq!(rows[0].beer_count, 0);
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

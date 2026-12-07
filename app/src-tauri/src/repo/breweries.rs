use rusqlite::{Connection, OptionalExtension, params};

use crate::error::{AppError, AppResult};
use crate::repo::clean;

/// Data used to find or create a brewery.
#[derive(Debug, Clone, Default)]
pub struct BreweryRef<'a> {
    pub name: &'a str,
    pub country_id: Option<i64>,
    pub region: Option<&'a str>,
    pub city: Option<&'a str>,
}

/// Returns the id of the brewery with that name in that country, creating it if needed.
///
/// Uniqueness is `(name, country)` ignoring case (edge case 1 of the PRD). When the brewery
/// already exists, missing region/city are filled in; existing values are never overwritten.
pub fn upsert(conn: &Connection, brewery: &BreweryRef<'_>) -> AppResult<i64> {
    let name = brewery.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("La cervecería es obligatoria".into()));
    }
    let region = clean(brewery.region);
    let city = clean(brewery.city);

    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM breweries
              WHERE name = ?1 COLLATE NOCASE AND IFNULL(country_id, 0) = IFNULL(?2, 0)",
            params![name, brewery.country_id],
            |row| row.get(0),
        )
        .optional()?;

    match existing {
        Some(id) => {
            conn.execute(
                "UPDATE breweries
                    SET region = COALESCE(region, ?2),
                        city = COALESCE(city, ?3),
                        updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                  WHERE id = ?1 AND ((region IS NULL AND ?2 IS NOT NULL) OR (city IS NULL AND ?3 IS NOT NULL))",
                params![id, region, city],
            )?;
            Ok(id)
        }
        None => {
            conn.execute(
                "INSERT INTO breweries (name, country_id, region, city) VALUES (?1, ?2, ?3, ?4)",
                params![name, brewery.country_id, region, city],
            )?;
            Ok(conn.last_insert_rowid())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::repo::countries;

    fn count(conn: &Connection) -> i64 {
        conn.query_row("SELECT COUNT(*) FROM breweries", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn same_name_in_same_country_is_one_brewery() {
        let conn = open_in_memory().unwrap();
        let es = countries::upsert(&conn, "España").unwrap();
        let a = upsert(
            &conn,
            &BreweryRef {
                name: "La Zaragozana",
                country_id: Some(es),
                ..Default::default()
            },
        )
        .unwrap();
        let b = upsert(
            &conn,
            &BreweryRef {
                name: "la zaragozana ",
                country_id: Some(es),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(a, b);
        assert_eq!(count(&conn), 1);
    }

    #[test]
    fn same_name_in_different_countries_are_different_breweries() {
        let conn = open_in_memory().unwrap();
        let nl = countries::upsert(&conn, "Holanda").unwrap();
        let es = countries::upsert(&conn, "España").unwrap();
        let a = upsert(
            &conn,
            &BreweryRef {
                name: "Heineken",
                country_id: Some(nl),
                ..Default::default()
            },
        )
        .unwrap();
        let b = upsert(
            &conn,
            &BreweryRef {
                name: "Heineken",
                country_id: Some(es),
                ..Default::default()
            },
        )
        .unwrap();
        assert_ne!(a, b);
        assert_eq!(count(&conn), 2);
    }

    #[test]
    fn breweries_without_country_are_unique_by_name() {
        let conn = open_in_memory().unwrap();
        let a = upsert(
            &conn,
            &BreweryRef {
                name: "Nepo",
                ..Default::default()
            },
        )
        .unwrap();
        let b = upsert(
            &conn,
            &BreweryRef {
                name: "Nepo",
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn database_rejects_duplicate_name_and_country() {
        let conn = open_in_memory().unwrap();
        let es = countries::upsert(&conn, "España").unwrap();
        conn.execute(
            "INSERT INTO breweries (name, country_id) VALUES ('Mahou', ?1)",
            [es],
        )
        .unwrap();
        let duplicate = conn.execute(
            "INSERT INTO breweries (name, country_id) VALUES ('MAHOU', ?1)",
            [es],
        );
        assert!(duplicate.is_err());
    }

    #[test]
    fn fills_missing_region_without_overwriting_existing_one() {
        let conn = open_in_memory().unwrap();
        let es = countries::upsert(&conn, "España").unwrap();
        let id = upsert(
            &conn,
            &BreweryRef {
                name: "Hijos de Rivera",
                country_id: Some(es),
                ..Default::default()
            },
        )
        .unwrap();
        upsert(
            &conn,
            &BreweryRef {
                name: "Hijos de Rivera",
                country_id: Some(es),
                region: Some("Galicia"),
                city: None,
            },
        )
        .unwrap();
        upsert(
            &conn,
            &BreweryRef {
                name: "Hijos de Rivera",
                country_id: Some(es),
                region: Some("Coruña"),
                city: None,
            },
        )
        .unwrap();
        let region: String = conn
            .query_row("SELECT region FROM breweries WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(region, "Galicia");
    }
}

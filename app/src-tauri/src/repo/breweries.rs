use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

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

/// Overwrites the region and city of a brewery (blank values clear them).
pub fn set_location(
    conn: &Connection,
    id: i64,
    region: Option<&str>,
    city: Option<&str>,
) -> AppResult<()> {
    conn.execute(
        "UPDATE breweries SET region = ?2, city = ?3,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
          WHERE id = ?1 AND (region IS NOT ?2 OR city IS NOT ?3)",
        params![id, clean(region), clean(city)],
    )?;
    Ok(())
}

/// A brewery for filters and autocompletion.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BreweryDto {
    pub id: i64,
    pub name: String,
    pub country_id: Option<i64>,
    pub country: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub beer_count: i64,
}

/// Breweries ordered by name, optionally of one country, with their live beer count.
pub fn list(conn: &Connection, country_id: Option<i64>) -> AppResult<Vec<BreweryDto>> {
    let mut stmt = conn.prepare(
        "SELECT br.id, br.name, br.country_id, c.name, br.region, br.city,
                (SELECT COUNT(*) FROM beers b WHERE b.brewery_id = br.id AND b.deleted_at IS NULL)
           FROM breweries br LEFT JOIN countries c ON c.id = br.country_id
          WHERE ?1 IS NULL OR br.country_id = ?1
          ORDER BY br.name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([country_id], |row| {
            Ok(BreweryDto {
                id: row.get(0)?,
                name: row.get(1)?,
                country_id: row.get(2)?,
                country: row.get(3)?,
                region: row.get(4)?,
                city: row.get(5)?,
                beer_count: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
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

    #[test]
    fn list_filters_by_country_and_counts_live_beers() {
        let conn = open_in_memory().unwrap();
        let spain = crate::repo::countries::upsert(&conn, "España").unwrap();
        let belgium = crate::repo::countries::upsert(&conn, "Bélgica").unwrap();
        let mahou = upsert(
            &conn,
            &BreweryRef {
                name: "Mahou",
                country_id: Some(spain),
                ..Default::default()
            },
        )
        .unwrap();
        upsert(
            &conn,
            &BreweryRef {
                name: "Duvel",
                country_id: Some(belgium),
                ..Default::default()
            },
        )
        .unwrap();
        conn.execute(
            "INSERT INTO beers (name, brewery_id) VALUES ('Clásica', ?1), ('Borrada', ?1)",
            [mahou],
        )
        .unwrap();
        conn.execute(
            "UPDATE beers SET deleted_at = '2026-01-01T00:00:00Z' WHERE name = 'Borrada'",
            [],
        )
        .unwrap();

        let all = list(&conn, None).unwrap();
        assert_eq!(all.len(), 2);
        let spanish = list(&conn, Some(spain)).unwrap();
        assert_eq!(spanish.len(), 1);
        assert_eq!(spanish[0].name, "Mahou");
        assert_eq!(spanish[0].country.as_deref(), Some("España"));
        assert_eq!(spanish[0].beer_count, 1);
    }
}

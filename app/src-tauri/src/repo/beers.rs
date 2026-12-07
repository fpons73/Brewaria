use rusqlite::types::ToSql;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::error::{AppError, AppResult};
use crate::models::{BeerDto, BeerFilter, BeerFormat, BeerInput, Paged};
use crate::repo::breweries::{self, BreweryRef};
use crate::repo::{clean, countries};

const SELECT_BEER: &str = "
SELECT b.id, b.name, b.brewery_id, br.name, br.country_id, c.name, c.iso2, br.region, br.city,
       b.collaboration, b.fermentation, b.bjcp_style, b.family, b.style_origin, b.label_style,
       b.abv, b.ibu, b.smr, b.format, b.volume_ml, b.glassware, b.price, b.best_before, b.drank_at,
       b.rating_rt, b.rating_ut, b.rating_ba, b.rating_avg, b.rating_mine, b.rating_style, b.notes,
       (SELECT COUNT(*) FROM items i WHERE i.beer_id = b.id AND i.deleted_at IS NULL),
       (SELECT COALESCE(p.thumb_path, p.rel_path) FROM photos p JOIN items i ON i.id = p.item_id
         WHERE i.beer_id = b.id AND i.deleted_at IS NULL ORDER BY i.id, p.sort_order, p.id LIMIT 1),
       b.created_at, b.updated_at, b.deleted_at
  FROM beers b
  LEFT JOIN breweries br ON br.id = b.brewery_id
  LEFT JOIN countries c ON c.id = br.country_id";

fn map_row(row: &Row<'_>) -> rusqlite::Result<BeerDto> {
    let format: Option<String> = row.get(18)?;
    Ok(BeerDto {
        id: row.get(0)?,
        name: row.get(1)?,
        brewery_id: row.get(2)?,
        brewery: row.get(3)?,
        country_id: row.get(4)?,
        country: row.get(5)?,
        country_iso2: row.get(6)?,
        region: row.get(7)?,
        city: row.get(8)?,
        collaboration: row.get(9)?,
        fermentation: row.get(10)?,
        bjcp_style: row.get(11)?,
        family: row.get(12)?,
        style_origin: row.get(13)?,
        label_style: row.get(14)?,
        abv: row.get(15)?,
        ibu: row.get(16)?,
        smr: row.get(17)?,
        format: format.as_deref().and_then(BeerFormat::parse),
        volume_ml: row.get(19)?,
        glassware: row.get(20)?,
        price: row.get(21)?,
        best_before: row.get(22)?,
        drank_at: row.get(23)?,
        rating_rt: row.get(24)?,
        rating_ut: row.get(25)?,
        rating_ba: row.get(26)?,
        rating_avg: row.get(27)?,
        rating_mine: row.get(28)?,
        rating_style: row.get(29)?,
        notes: row.get(30)?,
        item_count: row.get(31)?,
        cover_thumb: row.get(32)?,
        created_at: row.get(33)?,
        updated_at: row.get(34)?,
        deleted_at: row.get(35)?,
    })
}

fn validate(input: &BeerInput) -> AppResult<()> {
    if input.name.trim().is_empty() {
        return Err(AppError::Validation("El nombre es obligatorio".into()));
    }
    if matches!(input.abv, Some(abv) if !(0.0..=100.0).contains(&abv)) {
        return Err(AppError::Validation(
            "El ABV debe estar entre 0 y 100".into(),
        ));
    }
    if matches!(input.rating_mine, Some(rating) if !(1.0..=5.0).contains(&rating)) {
        return Err(AppError::Validation(
            "La nota personal debe estar entre 1 y 5".into(),
        ));
    }
    Ok(())
}

/// Fields the catalog screens require on top of [`validate`] (H1, T3.4). Imports skip this
/// check because the real collection has rows without brewery, country or format.
pub fn require_catalog_fields(input: &BeerInput) -> AppResult<()> {
    if clean(input.brewery_name.as_deref()).is_none() {
        return Err(AppError::Validation("La cervecería es obligatoria".into()));
    }
    if clean(input.country_name.as_deref()).is_none() {
        return Err(AppError::Validation("El país es obligatorio".into()));
    }
    if input.format.is_none() {
        return Err(AppError::Validation("El formato es obligatorio".into()));
    }
    Ok(())
}

/// Resolves (upserting) the brewery referenced by the input. A country without a brewery is ignored.
fn resolve_brewery(conn: &Connection, input: &BeerInput) -> AppResult<Option<i64>> {
    let Some(brewery_name) = clean(input.brewery_name.as_deref()) else {
        return Ok(None);
    };
    let country_id = match clean(input.country_name.as_deref()) {
        Some(country) => Some(countries::upsert(conn, &country)?),
        None => None,
    };
    let id = breweries::upsert(
        conn,
        &BreweryRef {
            name: &brewery_name,
            country_id,
            region: input.region.as_deref(),
            city: input.city.as_deref(),
        },
    )?;
    Ok(Some(id))
}

/// Inserts a beer and returns its id.
pub fn create(conn: &Connection, input: &BeerInput) -> AppResult<i64> {
    validate(input)?;
    let brewery_id = resolve_brewery(conn, input)?;
    conn.execute(
        "INSERT INTO beers (
            name, brewery_id, collaboration, fermentation, bjcp_style, family, style_origin, label_style,
            abv, ibu, smr, format, volume_ml, glassware, price, best_before, drank_at,
            rating_rt, rating_ut, rating_ba, rating_avg, rating_mine, rating_style, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                 ?18, ?19, ?20, ?21, ?22, ?23, ?24)",
        params![
            input.name.trim(),
            brewery_id,
            clean(input.collaboration.as_deref()),
            clean(input.fermentation.as_deref()),
            clean(input.bjcp_style.as_deref()),
            clean(input.family.as_deref()),
            clean(input.style_origin.as_deref()),
            clean(input.label_style.as_deref()),
            input.abv,
            input.ibu,
            input.smr,
            input.format.map(BeerFormat::as_str),
            input.volume_ml,
            clean(input.glassware.as_deref()),
            input.price,
            clean(input.best_before.as_deref()),
            clean(input.drank_at.as_deref()),
            input.rating_rt,
            input.rating_ut,
            input.rating_ba,
            input.rating_avg,
            input.rating_mine,
            input.rating_style,
            clean(input.notes.as_deref()),
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Returns a beer by id, including soft-deleted ones.
pub fn get(conn: &Connection, id: i64) -> AppResult<Option<BeerDto>> {
    Ok(conn
        .query_row(&format!("{SELECT_BEER} WHERE b.id = ?1"), [id], map_row)
        .optional()?)
}

/// Replaces every editable field of a beer.
///
/// Region and city belong to the brewery: editing them here overwrites the brewery's values.
pub fn update(conn: &Connection, id: i64, input: &BeerInput) -> AppResult<()> {
    validate(input)?;
    let brewery_id = resolve_brewery(conn, input)?;
    if let Some(brewery_id) = brewery_id {
        breweries::set_location(
            conn,
            brewery_id,
            input.region.as_deref(),
            input.city.as_deref(),
        )?;
    }
    let changed = conn.execute(
        "UPDATE beers SET
            name = ?2, brewery_id = ?3, collaboration = ?4, fermentation = ?5, bjcp_style = ?6,
            family = ?7, style_origin = ?8, label_style = ?9, abv = ?10, ibu = ?11, smr = ?12,
            format = ?13, volume_ml = ?14, glassware = ?15, price = ?16, best_before = ?17,
            drank_at = ?18, rating_rt = ?19, rating_ut = ?20, rating_ba = ?21, rating_avg = ?22,
            rating_mine = ?23, rating_style = ?24, notes = ?25,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1 AND deleted_at IS NULL",
        params![
            id,
            input.name.trim(),
            brewery_id,
            clean(input.collaboration.as_deref()),
            clean(input.fermentation.as_deref()),
            clean(input.bjcp_style.as_deref()),
            clean(input.family.as_deref()),
            clean(input.style_origin.as_deref()),
            clean(input.label_style.as_deref()),
            input.abv,
            input.ibu,
            input.smr,
            input.format.map(BeerFormat::as_str),
            input.volume_ml,
            clean(input.glassware.as_deref()),
            input.price,
            clean(input.best_before.as_deref()),
            clean(input.drank_at.as_deref()),
            input.rating_rt,
            input.rating_ut,
            input.rating_ba,
            input.rating_avg,
            input.rating_mine,
            input.rating_style,
            clean(input.notes.as_deref()),
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Cerveza {id} no encontrada")));
    }
    Ok(())
}

/// Soft-deletes a beer and its live items with the same timestamp (PRD edge case 9),
/// so `restore` brings back exactly what this deletion removed.
pub fn soft_delete(conn: &Connection, id: i64) -> AppResult<()> {
    let deleted_at: Option<String> = conn
        .query_row(
            "UPDATE beers SET deleted_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
              WHERE id = ?1 AND deleted_at IS NULL RETURNING deleted_at",
            [id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(deleted_at) = deleted_at else {
        return Err(AppError::NotFound(format!("Cerveza {id} no encontrada")));
    };
    conn.execute(
        "UPDATE items SET deleted_at = ?2 WHERE beer_id = ?1 AND deleted_at IS NULL",
        params![id, deleted_at],
    )?;
    Ok(())
}

/// Restores a soft-deleted beer and the items deleted together with it.
pub fn restore(conn: &Connection, id: i64) -> AppResult<()> {
    let deleted_at: Option<String> = conn
        .query_row("SELECT deleted_at FROM beers WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?
        .flatten();
    let Some(deleted_at) = deleted_at else {
        return Err(AppError::NotFound(format!(
            "Cerveza {id} no está en la papelera"
        )));
    };
    conn.execute(
        "UPDATE items SET deleted_at = NULL WHERE beer_id = ?1 AND deleted_at = ?2",
        params![id, deleted_at],
    )?;
    conn.execute(
        "UPDATE beers SET deleted_at = NULL, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

/// Builds an FTS5 prefix query from free text: every word must match the start of a token.
pub(crate) fn fts_query(text: &str) -> Option<String> {
    let terms: Vec<String> = text
        .split_whitespace()
        .map(|word| word.replace('"', ""))
        .filter(|word| !word.is_empty())
        .map(|word| format!("\"{word}\"*"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

/// Lists beers matching the filter, ordered by name. `page` starts at 1.
pub fn list(
    conn: &Connection,
    filter: &BeerFilter,
    page: i64,
    page_size: i64,
) -> AppResult<Paged<BeerDto>> {
    let page = page.max(1);
    let page_size = page_size.clamp(1, 500);

    let mut conditions: Vec<&str> = Vec::new();
    let mut args: Vec<Box<dyn ToSql>> = Vec::new();

    if !filter.include_deleted {
        conditions.push("b.deleted_at IS NULL");
    }
    if let Some(query) = filter.text.as_deref().and_then(fts_query) {
        conditions.push("b.id IN (SELECT rowid FROM beer_fts WHERE beer_fts MATCH ?)");
        args.push(Box::new(query));
    }
    if let Some(country_id) = filter.country_id {
        conditions.push("br.country_id = ?");
        args.push(Box::new(country_id));
    }
    if let Some(brewery_id) = filter.brewery_id {
        conditions.push("b.brewery_id = ?");
        args.push(Box::new(brewery_id));
    }
    if let Some(family) = clean(filter.family.as_deref()) {
        conditions.push("b.family = ? COLLATE NOCASE");
        args.push(Box::new(family));
    }
    if let Some(format) = filter.format {
        conditions.push("b.format = ?");
        args.push(Box::new(format.as_str()));
    }
    if let Some(kind) = filter.kind {
        conditions.push("EXISTS (SELECT 1 FROM items i WHERE i.beer_id = b.id AND i.kind = ? AND i.deleted_at IS NULL)");
        args.push(Box::new(kind.as_str()));
    }
    match filter.has_items {
        Some(true) => conditions
            .push("EXISTS (SELECT 1 FROM items i WHERE i.beer_id = b.id AND i.deleted_at IS NULL)"),
        Some(false) => conditions.push(
            "NOT EXISTS (SELECT 1 FROM items i WHERE i.beer_id = b.id AND i.deleted_at IS NULL)",
        ),
        None => {}
    }
    match filter.has_photos {
        Some(true) => conditions.push(
            "EXISTS (SELECT 1 FROM photos p JOIN items i ON i.id = p.item_id
                      WHERE i.beer_id = b.id AND i.deleted_at IS NULL)",
        ),
        Some(false) => conditions.push(
            "NOT EXISTS (SELECT 1 FROM photos p JOIN items i ON i.id = p.item_id
                          WHERE i.beer_id = b.id AND i.deleted_at IS NULL)",
        ),
        None => {}
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };
    let arg_refs: Vec<&dyn ToSql> = args.iter().map(|a| a.as_ref()).collect();

    let total: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM beers b LEFT JOIN breweries br ON br.id = b.brewery_id{where_clause}"
        ),
        arg_refs.as_slice(),
        |row| row.get(0),
    )?;

    let mut paged_args = arg_refs.clone();
    let offset = (page - 1) * page_size;
    paged_args.push(&page_size);
    paged_args.push(&offset);
    let mut stmt = conn.prepare(&format!(
        "{SELECT_BEER}{where_clause} ORDER BY b.name COLLATE NOCASE, b.id LIMIT ? OFFSET ?"
    ))?;
    let items = stmt
        .query_map(paged_args.as_slice(), map_row)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Paged {
        items,
        total,
        page,
        page_size,
    })
}

/// Distinct style families of live beers, for the family filter.
pub fn families(conn: &Connection) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT family FROM beers
          WHERE family IS NOT NULL AND deleted_at IS NULL ORDER BY family COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::models::{ItemInput, ItemKind};
    use crate::repo::items;

    fn beer(name: &str, brewery: &str, country: &str) -> BeerInput {
        BeerInput {
            name: name.into(),
            brewery_name: Some(brewery.into()),
            country_name: Some(country.into()),
            format: Some(BeerFormat::Bottle),
            ..Default::default()
        }
    }

    fn names(page: &Paged<BeerDto>) -> Vec<&str> {
        page.items.iter().map(|b| b.name.as_str()).collect()
    }

    fn seed(conn: &Connection) -> (i64, i64, i64) {
        let a = create(conn, &beer("Heineken", "Heineken Nederland", "Holanda")).unwrap();
        let b = create(
            conn,
            &beer(
                "Schlappeseppel Specialität",
                "Eder & Heylands Brauerei",
                "Alemania",
            ),
        )
        .unwrap();
        let c = create(conn, &beer("Estrella Galicia", "Hijos de Rivera", "España")).unwrap();
        (a, b, c)
    }

    #[test]
    fn create_and_get_returns_resolved_brewery_and_country() {
        let conn = open_in_memory().unwrap();
        let id = create(
            &conn,
            &BeerInput {
                abv: Some(5.6),
                region: Some("Baviera".into()),
                ..beer("Schlappeseppel", "Eder & Heylands", "Alemania")
            },
        )
        .unwrap();

        let dto = get(&conn, id).unwrap().unwrap();

        assert_eq!(dto.name, "Schlappeseppel");
        assert_eq!(dto.brewery.as_deref(), Some("Eder & Heylands"));
        assert_eq!(dto.country.as_deref(), Some("Alemania"));
        assert_eq!(dto.region.as_deref(), Some("Baviera"));
        assert_eq!(dto.abv, Some(5.6));
        assert_eq!(dto.format, Some(BeerFormat::Bottle));
        assert_eq!(dto.item_count, 0);
        assert!(dto.deleted_at.is_none());
    }

    #[test]
    fn create_rejects_blank_name_and_out_of_range_values() {
        let conn = open_in_memory().unwrap();
        assert_eq!(
            create(&conn, &beer("  ", "X", "España"))
                .unwrap_err()
                .code(),
            "VALIDATION"
        );
        assert_eq!(
            create(
                &conn,
                &BeerInput {
                    abv: Some(120.0),
                    ..beer("A", "X", "España")
                }
            )
            .unwrap_err()
            .code(),
            "VALIDATION"
        );
        assert_eq!(
            create(
                &conn,
                &BeerInput {
                    rating_mine: Some(0.5),
                    ..beer("A", "X", "España")
                }
            )
            .unwrap_err()
            .code(),
            "VALIDATION"
        );
    }

    #[test]
    fn create_allows_beer_without_brewery_for_imports() {
        let conn = open_in_memory().unwrap();
        let id = create(
            &conn,
            &BeerInput {
                name: "Duchesse de Bourgogne".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let dto = get(&conn, id).unwrap().unwrap();
        assert_eq!(dto.brewery_id, None);
        assert_eq!(dto.country, None);
    }

    #[test]
    fn list_filters_by_country() {
        let conn = open_in_memory().unwrap();
        seed(&conn);
        let spain = countries::find_by_name(&conn, "España").unwrap().unwrap();

        let page = list(
            &conn,
            &BeerFilter {
                country_id: Some(spain),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();

        assert_eq!(page.total, 1);
        assert_eq!(names(&page), vec!["Estrella Galicia"]);
    }

    #[test]
    fn list_without_filter_is_sorted_by_name_and_paginated() {
        let conn = open_in_memory().unwrap();
        seed(&conn);

        let first = list(&conn, &BeerFilter::default(), 1, 2).unwrap();
        let second = list(&conn, &BeerFilter::default(), 2, 2).unwrap();

        assert_eq!(first.total, 3);
        assert_eq!(names(&first), vec!["Estrella Galicia", "Heineken"]);
        assert_eq!(names(&second), vec!["Schlappeseppel Specialität"]);
    }

    #[test]
    fn update_changes_fields_and_reports_missing_beer() {
        let conn = open_in_memory().unwrap();
        let (heineken, _, _) = seed(&conn);

        update(
            &conn,
            heineken,
            &BeerInput {
                abv: Some(5.0),
                ..beer("Heineken Lager", "Heineken Nederland", "Holanda")
            },
        )
        .unwrap();

        let dto = get(&conn, heineken).unwrap().unwrap();
        assert_eq!(dto.name, "Heineken Lager");
        assert_eq!(dto.abv, Some(5.0));
        assert_eq!(
            update(&conn, 9999, &beer("X", "Y", "España"))
                .unwrap_err()
                .code(),
            "NOT_FOUND"
        );
    }

    #[test]
    fn soft_delete_hides_beer_and_its_items_and_restore_brings_them_back() {
        let conn = open_in_memory().unwrap();
        let (heineken, _, _) = seed(&conn);
        items::create(&conn, heineken, &ItemInput::new(ItemKind::Cap), false).unwrap();

        soft_delete(&conn, heineken).unwrap();

        let visible = list(&conn, &BeerFilter::default(), 1, 100).unwrap();
        assert!(!names(&visible).contains(&"Heineken"));
        let deleted = get(&conn, heineken).unwrap().unwrap();
        assert!(deleted.deleted_at.is_some());
        assert_eq!(deleted.item_count, 0);
        assert_eq!(
            soft_delete(&conn, heineken).unwrap_err().code(),
            "NOT_FOUND"
        );

        restore(&conn, heineken).unwrap();

        let restored = get(&conn, heineken).unwrap().unwrap();
        assert!(restored.deleted_at.is_none());
        assert_eq!(restored.item_count, 1);
    }

    #[test]
    fn restore_keeps_items_that_were_deleted_before_the_beer() {
        let conn = open_in_memory().unwrap();
        let (heineken, _, _) = seed(&conn);
        let cap = items::create(&conn, heineken, &ItemInput::new(ItemKind::Cap), false)
            .unwrap()
            .id;
        items::create(&conn, heineken, &ItemInput::new(ItemKind::Label), false).unwrap();
        items::soft_delete(&conn, cap).unwrap();

        soft_delete(&conn, heineken).unwrap();
        restore(&conn, heineken).unwrap();

        assert_eq!(get(&conn, heineken).unwrap().unwrap().item_count, 1);
    }

    #[test]
    fn text_search_finds_beer_by_name_ignoring_case_and_accents() {
        let conn = open_in_memory().unwrap();
        seed(&conn);

        let heineken = list(
            &conn,
            &BeerFilter {
                text: Some("heineken".into()),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();
        let accent = list(
            &conn,
            &BeerFilter {
                text: Some("specialitat".into()),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();

        assert_eq!(heineken.total, 1);
        assert_eq!(names(&accent), vec!["Schlappeseppel Specialität"]);
    }

    #[test]
    fn text_search_matches_brewery_country_prefix_and_colnect_code() {
        let conn = open_in_memory().unwrap();
        let (_, _, estrella) = seed(&conn);
        items::create(
            &conn,
            estrella,
            &ItemInput {
                colnect_code: Some("ES-CAP-0042".into()),
                ..ItemInput::new(ItemKind::Cap)
            },
            false,
        )
        .unwrap();

        let by_brewery = list(
            &conn,
            &BeerFilter {
                text: Some("rivera".into()),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();
        let by_country = list(
            &conn,
            &BeerFilter {
                text: Some("alem".into()),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();
        let by_code = list(
            &conn,
            &BeerFilter {
                text: Some("ES-CAP-0042".into()),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();

        assert_eq!(names(&by_brewery), vec!["Estrella Galicia"]);
        assert_eq!(names(&by_country), vec!["Schlappeseppel Specialität"]);
        assert_eq!(names(&by_code), vec!["Estrella Galicia"]);
    }

    #[test]
    fn text_search_follows_brewery_renames() {
        let conn = open_in_memory().unwrap();
        seed(&conn);
        conn.execute("UPDATE breweries SET name = 'Corporación Hijos de Rivera' WHERE name = 'Hijos de Rivera'", []).unwrap();

        let page = list(
            &conn,
            &BeerFilter {
                text: Some("corporacion".into()),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();

        assert_eq!(names(&page), vec!["Estrella Galicia"]);
    }

    #[test]
    fn text_search_with_quotes_does_not_break_the_query() {
        let conn = open_in_memory().unwrap();
        seed(&conn);
        let page = list(
            &conn,
            &BeerFilter {
                text: Some("\"heineken".into()),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();
        assert_eq!(page.total, 1);
    }

    #[test]
    fn list_filters_by_item_kind() {
        let conn = open_in_memory().unwrap();
        let (heineken, _, _) = seed(&conn);
        items::create(&conn, heineken, &ItemInput::new(ItemKind::Coaster), false).unwrap();

        let page = list(
            &conn,
            &BeerFilter {
                kind: Some(ItemKind::Coaster),
                ..Default::default()
            },
            1,
            100,
        )
        .unwrap();

        assert_eq!(names(&page), vec!["Heineken"]);
    }

    #[test]
    fn require_catalog_fields_needs_brewery_country_and_format() {
        let complete = beer("Mahou", "Mahou", "España");
        assert!(require_catalog_fields(&complete).is_ok());
        for missing in [
            BeerInput {
                brewery_name: Some("  ".into()),
                ..complete.clone()
            },
            BeerInput {
                country_name: None,
                ..complete.clone()
            },
            BeerInput {
                format: None,
                ..complete.clone()
            },
        ] {
            assert_eq!(
                require_catalog_fields(&missing).unwrap_err().code(),
                "VALIDATION"
            );
        }
    }

    #[test]
    fn update_overwrites_brewery_region_and_city() {
        let conn = open_in_memory().unwrap();
        let id = create(
            &conn,
            &BeerInput {
                region: Some("Madrid".into()),
                city: Some("Alcalá".into()),
                ..beer("Mahou", "Mahou", "España")
            },
        )
        .unwrap();

        update(
            &conn,
            id,
            &BeerInput {
                region: Some("Castilla-La Mancha".into()),
                city: None,
                ..beer("Mahou", "Mahou", "España")
            },
        )
        .unwrap();

        let dto = get(&conn, id).unwrap().unwrap();
        assert_eq!(dto.region.as_deref(), Some("Castilla-La Mancha"));
        assert_eq!(dto.city, None);
    }

    #[test]
    fn list_filters_by_items_and_photos_and_lists_families() {
        let conn = open_in_memory().unwrap();
        let with_item = create(
            &conn,
            &BeerInput {
                family: Some("Lager".into()),
                ..beer("Con pieza", "A", "España")
            },
        )
        .unwrap();
        create(
            &conn,
            &BeerInput {
                family: Some("Ale".into()),
                ..beer("Sin pieza", "B", "España")
            },
        )
        .unwrap();
        let item = items::create(&conn, with_item, &ItemInput::new(ItemKind::Label), false)
            .unwrap()
            .id;

        let only = |filter: BeerFilter| {
            names(&list(&conn, &filter, 1, 50).unwrap())
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            only(BeerFilter {
                has_items: Some(true),
                ..Default::default()
            }),
            ["Con pieza"]
        );
        assert_eq!(
            only(BeerFilter {
                has_items: Some(false),
                ..Default::default()
            }),
            ["Sin pieza"]
        );
        assert!(
            only(BeerFilter {
                has_photos: Some(true),
                ..Default::default()
            })
            .is_empty()
        );

        conn.execute(
            "INSERT INTO photos (item_id, sha256, rel_path, thumb_path, sort_order)
             VALUES (?1, 'ab', 'ab/ab.jpg', 'ab/ab.thumb.jpg', 0)",
            [item],
        )
        .unwrap();
        assert_eq!(
            only(BeerFilter {
                has_photos: Some(true),
                ..Default::default()
            }),
            ["Con pieza"]
        );
        let dto = get(&conn, with_item).unwrap().unwrap();
        assert_eq!(dto.cover_thumb.as_deref(), Some("ab/ab.thumb.jpg"));
        assert_eq!(families(&conn).unwrap(), ["Ale", "Lager"]);
    }

    #[test]
    fn fts_query_builds_prefix_terms() {
        assert_eq!(
            fts_query("  estrella  gal "),
            Some("\"estrella\"* \"gal\"*".into())
        );
        assert_eq!(fts_query("   "), None);
        assert_eq!(fts_query("\"\""), None);
    }
}

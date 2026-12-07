use rusqlite::types::ToSql;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::error::{AppError, AppResult};
use crate::models::{Condition, ItemDto, ItemFilter, ItemInput, ItemKind, Paged};
use crate::repo::beers::fts_query;
use crate::repo::clean;

const SELECT_ITEM: &str = "
SELECT i.id, i.beer_id, i.kind, i.name, i.colnect_code, i.year, i.quantity, i.condition,
       i.estimated_value, i.paid_price, i.acquired_on, i.rating, i.size_mm, i.shape, i.material,
       i.notes, b.name, c.name, c.iso2,
       (SELECT COUNT(*) FROM photos p WHERE p.item_id = i.id),
       (SELECT COALESCE(p.thumb_path, p.rel_path) FROM photos p WHERE p.item_id = i.id
         ORDER BY p.sort_order, p.id LIMIT 1),
       i.created_at, i.updated_at, i.deleted_at
  FROM items i
  JOIN beers b ON b.id = i.beer_id
  LEFT JOIN breweries br ON br.id = b.brewery_id
  LEFT JOIN countries c ON c.id = br.country_id";

fn map_row(row: &Row<'_>) -> rusqlite::Result<ItemDto> {
    let kind: String = row.get(2)?;
    let condition: Option<String> = row.get(7)?;
    Ok(ItemDto {
        id: row.get(0)?,
        beer_id: row.get(1)?,
        kind: ItemKind::parse(&kind).unwrap_or(ItemKind::Other),
        name: row.get(3)?,
        colnect_code: row.get(4)?,
        year: row.get(5)?,
        quantity: row.get(6)?,
        condition: condition.as_deref().and_then(Condition::parse),
        estimated_value: row.get(8)?,
        paid_price: row.get(9)?,
        acquired_on: row.get(10)?,
        rating: row.get(11)?,
        size_mm: row.get(12)?,
        shape: row.get(13)?,
        material: row.get(14)?,
        notes: row.get(15)?,
        beer_name: row.get(16)?,
        country: row.get(17)?,
        country_iso2: row.get(18)?,
        photo_count: row.get(19)?,
        cover_thumb: row.get(20)?,
        created_at: row.get(21)?,
        updated_at: row.get(22)?,
        deleted_at: row.get(23)?,
    })
}

fn validate(input: &ItemInput) -> AppResult<()> {
    if matches!(input.quantity, Some(q) if q < 1) {
        return Err(AppError::Validation(
            "La cantidad debe ser al menos 1".into(),
        ));
    }
    if matches!(input.rating, Some(r) if !(1..=5).contains(&r)) {
        return Err(AppError::Validation(
            "La valoración debe estar entre 1 y 5".into(),
        ));
    }
    Ok(())
}

/// Result of [`create`]: the affected item and whether it was merged into an existing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatedItem {
    pub id: i64,
    pub merged: bool,
}

/// Adds an item to a beer.
///
/// When a live item of the same beer and kind already has the same Colnect code, its quantity
/// is increased instead of inserting a new row, unless `force_new` is set (H2).
pub fn create(
    conn: &Connection,
    beer_id: i64,
    input: &ItemInput,
    force_new: bool,
) -> AppResult<CreatedItem> {
    validate(input)?;
    let quantity = input.quantity.unwrap_or(1);
    let colnect_code = clean(input.colnect_code.as_deref());

    let beer_alive: Option<i64> = conn
        .query_row(
            "SELECT id FROM beers WHERE id = ?1 AND deleted_at IS NULL",
            [beer_id],
            |row| row.get(0),
        )
        .optional()?;
    if beer_alive.is_none() {
        return Err(AppError::NotFound(format!(
            "Cerveza {beer_id} no encontrada"
        )));
    }

    if let (Some(code), false) = (&colnect_code, force_new) {
        let existing: Option<i64> = conn
            .query_row(
                "SELECT id FROM items
                  WHERE beer_id = ?1 AND kind = ?2 AND colnect_code = ?3 AND deleted_at IS NULL
                  ORDER BY id LIMIT 1",
                params![beer_id, input.kind.as_str(), code],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            conn.execute(
                "UPDATE items SET quantity = quantity + ?2, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                  WHERE id = ?1",
                params![id, quantity],
            )?;
            return Ok(CreatedItem { id, merged: true });
        }
    }

    conn.execute(
        "INSERT INTO items (
            beer_id, kind, name, colnect_code, year, quantity, condition, estimated_value, paid_price,
            acquired_on, rating, size_mm, shape, material, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            beer_id,
            input.kind.as_str(),
            clean(input.name.as_deref()),
            colnect_code,
            input.year,
            quantity,
            input.condition.map(Condition::as_str),
            input.estimated_value,
            input.paid_price,
            clean(input.acquired_on.as_deref()),
            input.rating,
            input.size_mm,
            clean(input.shape.as_deref()),
            clean(input.material.as_deref()),
            clean(input.notes.as_deref()),
        ],
    )?;
    Ok(CreatedItem {
        id: conn.last_insert_rowid(),
        merged: false,
    })
}

/// Returns an item by id, including soft-deleted ones.
pub fn get(conn: &Connection, id: i64) -> AppResult<Option<ItemDto>> {
    Ok(conn
        .query_row(&format!("{SELECT_ITEM} WHERE i.id = ?1"), [id], map_row)
        .optional()?)
}

/// Live items of a beer in creation order.
pub fn list_by_beer(conn: &Connection, beer_id: i64) -> AppResult<Vec<ItemDto>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT_ITEM} WHERE i.beer_id = ?1 AND i.deleted_at IS NULL ORDER BY i.id"
    ))?;
    let items = stmt
        .query_map([beer_id], map_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(items)
}

/// Replaces every editable field of a live item. Never merges (H2 only applies to new items).
pub fn update(conn: &Connection, id: i64, input: &ItemInput) -> AppResult<()> {
    validate(input)?;
    let changed = conn.execute(
        "UPDATE items SET
            kind = ?2, name = ?3, colnect_code = ?4, year = ?5, quantity = ?6, condition = ?7,
            estimated_value = ?8, paid_price = ?9, acquired_on = ?10, rating = ?11, size_mm = ?12,
            shape = ?13, material = ?14, notes = ?15,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1 AND deleted_at IS NULL",
        params![
            id,
            input.kind.as_str(),
            clean(input.name.as_deref()),
            clean(input.colnect_code.as_deref()),
            input.year,
            input.quantity.unwrap_or(1),
            input.condition.map(Condition::as_str),
            input.estimated_value,
            input.paid_price,
            clean(input.acquired_on.as_deref()),
            input.rating,
            input.size_mm,
            clean(input.shape.as_deref()),
            clean(input.material.as_deref()),
            clean(input.notes.as_deref()),
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Pieza {id} no encontrada")));
    }
    Ok(())
}

/// Restores an item deleted on its own. Items of a deleted beer come back with the beer.
pub fn restore(conn: &Connection, id: i64) -> AppResult<()> {
    let state: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT i.deleted_at, b.deleted_at FROM items i JOIN beers b ON b.id = i.beer_id
              WHERE i.id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    match state {
        Some((Some(_), None)) => {
            conn.execute(
                "UPDATE items SET deleted_at = NULL, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                  WHERE id = ?1",
                [id],
            )?;
            Ok(())
        }
        Some((Some(_), Some(_))) => Err(AppError::Conflict(
            "La cerveza de esta pieza está en la papelera: restaura la cerveza".into(),
        )),
        _ => Err(AppError::NotFound(format!(
            "Pieza {id} no está en la papelera"
        ))),
    }
}

/// Lists live items of live beers, newest first. `page` starts at 1.
pub fn list(
    conn: &Connection,
    filter: &ItemFilter,
    page: i64,
    page_size: i64,
) -> AppResult<Paged<ItemDto>> {
    let page = page.max(1);
    let page_size = page_size.clamp(1, 500);

    let mut conditions: Vec<&str> = vec!["i.deleted_at IS NULL", "b.deleted_at IS NULL"];
    let mut args: Vec<Box<dyn ToSql>> = Vec::new();

    if let Some(query) = filter.text.as_deref().and_then(fts_query) {
        conditions.push("b.id IN (SELECT rowid FROM beer_fts WHERE beer_fts MATCH ?)");
        args.push(Box::new(query));
    }
    if let Some(beer_id) = filter.beer_id {
        conditions.push("i.beer_id = ?");
        args.push(Box::new(beer_id));
    }
    if let Some(kind) = filter.kind {
        conditions.push("i.kind = ?");
        args.push(Box::new(kind.as_str()));
    }
    if let Some(country_id) = filter.country_id {
        conditions.push("br.country_id = ?");
        args.push(Box::new(country_id));
    }
    if let Some(condition) = filter.condition {
        conditions.push("i.condition = ?");
        args.push(Box::new(condition.as_str()));
    }
    match filter.has_photos {
        Some(true) => conditions.push("EXISTS (SELECT 1 FROM photos p WHERE p.item_id = i.id)"),
        Some(false) => {
            conditions.push("NOT EXISTS (SELECT 1 FROM photos p WHERE p.item_id = i.id)")
        }
        None => {}
    }

    let where_clause = format!(" WHERE {}", conditions.join(" AND "));
    let arg_refs: Vec<&dyn ToSql> = args.iter().map(|a| a.as_ref()).collect();

    let total: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM items i JOIN beers b ON b.id = i.beer_id
               LEFT JOIN breweries br ON br.id = b.brewery_id{where_clause}"
        ),
        arg_refs.as_slice(),
        |row| row.get(0),
    )?;

    let mut paged_args = arg_refs.clone();
    let offset = (page - 1) * page_size;
    paged_args.push(&page_size);
    paged_args.push(&offset);
    let mut stmt = conn.prepare(&format!(
        "{SELECT_ITEM}{where_clause} ORDER BY i.created_at DESC, i.id DESC LIMIT ? OFFSET ?"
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

pub fn soft_delete(conn: &Connection, id: i64) -> AppResult<()> {
    let changed = conn.execute(
        "UPDATE items SET deleted_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1 AND deleted_at IS NULL",
        [id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Pieza {id} no encontrada")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::models::BeerInput;
    use crate::repo::beers;

    fn beer(conn: &Connection) -> i64 {
        beers::create(
            conn,
            &BeerInput {
                name: "Mahou Clásica".into(),
                ..Default::default()
            },
        )
        .unwrap()
    }

    fn cap(code: &str, quantity: Option<i64>) -> ItemInput {
        ItemInput {
            colnect_code: Some(code.into()),
            quantity,
            ..ItemInput::new(ItemKind::Cap)
        }
    }

    #[test]
    fn same_colnect_code_twice_adds_quantity_instead_of_duplicating() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);

        let first = create(&conn, beer_id, &cap("ES-CAP-1", None), false).unwrap();
        let second = create(&conn, beer_id, &cap("ES-CAP-1", Some(2)), false).unwrap();

        assert_eq!(
            first,
            CreatedItem {
                id: first.id,
                merged: false
            }
        );
        assert_eq!(
            second,
            CreatedItem {
                id: first.id,
                merged: true
            }
        );
        let items = list_by_beer(&conn, beer_id).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].quantity, 3);
    }

    #[test]
    fn force_new_creates_a_second_row_with_the_same_code() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);

        create(&conn, beer_id, &cap("ES-CAP-1", None), false).unwrap();
        let forced = create(&conn, beer_id, &cap("ES-CAP-1", None), true).unwrap();

        assert!(!forced.merged);
        assert_eq!(list_by_beer(&conn, beer_id).unwrap().len(), 2);
    }

    #[test]
    fn items_without_colnect_code_or_of_other_kind_are_never_merged() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);

        create(&conn, beer_id, &ItemInput::new(ItemKind::Label), false).unwrap();
        create(&conn, beer_id, &ItemInput::new(ItemKind::Label), false).unwrap();
        create(&conn, beer_id, &cap("X-1", None), false).unwrap();
        create(
            &conn,
            beer_id,
            &ItemInput {
                colnect_code: Some("X-1".into()),
                ..ItemInput::new(ItemKind::Coaster)
            },
            false,
        )
        .unwrap();

        assert_eq!(list_by_beer(&conn, beer_id).unwrap().len(), 4);
    }

    #[test]
    fn deleted_item_is_not_merged_into() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);
        let first = create(&conn, beer_id, &cap("ES-CAP-1", None), false).unwrap();
        soft_delete(&conn, first.id).unwrap();

        let second = create(&conn, beer_id, &cap("ES-CAP-1", None), false).unwrap();

        assert!(!second.merged);
        assert_ne!(second.id, first.id);
    }

    #[test]
    fn create_defaults_quantity_and_stores_all_fields() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);
        let input = ItemInput {
            name: Some("Chapa roja".into()),
            year: Some(2024),
            condition: Some(Condition::Excellent),
            rating: Some(4),
            size_mm: Some(26.0),
            ..cap("ES-CAP-9", None)
        };

        let id = create(&conn, beer_id, &input, false).unwrap().id;
        let dto = get(&conn, id).unwrap().unwrap();

        assert_eq!(dto.quantity, 1);
        assert_eq!(dto.kind, ItemKind::Cap);
        assert_eq!(dto.condition, Some(Condition::Excellent));
        assert_eq!(dto.name.as_deref(), Some("Chapa roja"));
        assert_eq!(dto.size_mm, Some(26.0));
    }

    #[test]
    fn update_replaces_fields_without_merging() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);
        let id = create(&conn, beer_id, &cap("ES-CAP-1", Some(2)), false)
            .unwrap()
            .id;

        let input = ItemInput {
            condition: Some(Condition::Good),
            ..cap("ES-CAP-2", Some(5))
        };
        update(&conn, id, &input).unwrap();

        let dto = get(&conn, id).unwrap().unwrap();
        assert_eq!(dto.colnect_code.as_deref(), Some("ES-CAP-2"));
        assert_eq!(dto.quantity, 5);
        assert_eq!(dto.condition, Some(Condition::Good));
        assert_eq!(dto.beer_name, "Mahou Clásica");
        assert_eq!(update(&conn, 9999, &input).unwrap_err().code(), "NOT_FOUND");
        assert_eq!(
            update(&conn, id, &cap("X", Some(0))).unwrap_err().code(),
            "VALIDATION"
        );
    }

    #[test]
    fn restore_brings_back_an_item_unless_its_beer_is_deleted() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);
        let id = create(&conn, beer_id, &cap("A", None), false).unwrap().id;
        assert_eq!(restore(&conn, id).unwrap_err().code(), "NOT_FOUND");

        soft_delete(&conn, id).unwrap();
        restore(&conn, id).unwrap();
        assert!(get(&conn, id).unwrap().unwrap().deleted_at.is_none());

        beers::soft_delete(&conn, beer_id).unwrap();
        assert_eq!(restore(&conn, id).unwrap_err().code(), "CONFLICT");
    }

    #[test]
    fn list_filters_by_kind_and_hides_deleted_items_and_beers() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);
        create(&conn, beer_id, &cap("A", None), false).unwrap();
        create(&conn, beer_id, &ItemInput::new(ItemKind::Label), false).unwrap();
        let gone = create(&conn, beer_id, &ItemInput::new(ItemKind::Label), false)
            .unwrap()
            .id;
        soft_delete(&conn, gone).unwrap();

        let all = list(&conn, &ItemFilter::default(), 1, 50).unwrap();
        assert_eq!(all.total, 2);
        let labels = list(
            &conn,
            &ItemFilter {
                kind: Some(ItemKind::Label),
                ..Default::default()
            },
            1,
            50,
        )
        .unwrap();
        assert_eq!(labels.total, 1);
        let by_text = list(
            &conn,
            &ItemFilter {
                text: Some("mahou".into()),
                ..Default::default()
            },
            1,
            50,
        )
        .unwrap();
        assert_eq!(by_text.total, 2);

        beers::soft_delete(&conn, beer_id).unwrap();
        assert_eq!(list(&conn, &ItemFilter::default(), 1, 50).unwrap().total, 0);
    }

    #[test]
    fn create_validates_quantity_rating_and_beer() {
        let conn = open_in_memory().unwrap();
        let beer_id = beer(&conn);
        assert_eq!(
            create(&conn, beer_id, &cap("A", Some(0)), false)
                .unwrap_err()
                .code(),
            "VALIDATION"
        );
        let bad_rating = ItemInput {
            rating: Some(6),
            ..ItemInput::new(ItemKind::Label)
        };
        assert_eq!(
            create(&conn, beer_id, &bad_rating, false)
                .unwrap_err()
                .code(),
            "VALIDATION"
        );
        assert_eq!(
            create(&conn, 9999, &ItemInput::new(ItemKind::Label), false)
                .unwrap_err()
                .code(),
            "NOT_FOUND"
        );
    }
}

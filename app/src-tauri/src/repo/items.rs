use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::error::{AppError, AppResult};
use crate::models::{Condition, ItemDto, ItemInput, ItemKind};
use crate::repo::clean;

const SELECT_ITEM: &str = "
SELECT id, beer_id, kind, name, colnect_code, year, quantity, condition, estimated_value, paid_price,
       acquired_on, rating, size_mm, shape, material, notes, created_at, updated_at, deleted_at
  FROM items";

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
        created_at: row.get(16)?,
        updated_at: row.get(17)?,
        deleted_at: row.get(18)?,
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
        .query_row(&format!("{SELECT_ITEM} WHERE id = ?1"), [id], map_row)
        .optional()?)
}

/// Live items of a beer in creation order.
pub fn list_by_beer(conn: &Connection, beer_id: i64) -> AppResult<Vec<ItemDto>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT_ITEM} WHERE beer_id = ?1 AND deleted_at IS NULL ORDER BY id"
    ))?;
    let items = stmt
        .query_map([beer_id], map_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(items)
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

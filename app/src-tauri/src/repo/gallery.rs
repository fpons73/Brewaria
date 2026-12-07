//! Photo gallery across the catalog (05-UI-UX §2.5): only photos of live items of live beers.

use rusqlite::Connection;
use rusqlite::types::ToSql;
use serde::{Deserialize, Serialize};

use crate::error::AppResult;
use crate::models::{ItemKind, Paged};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryFilter {
    pub kind: Option<ItemKind>,
    pub country_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryPhoto {
    pub id: i64,
    pub rel_path: String,
    pub thumb_path: Option<String>,
    pub item_id: i64,
    pub kind: ItemKind,
    pub item_name: Option<String>,
    pub colnect_code: Option<String>,
    pub beer_id: i64,
    pub beer_name: String,
    pub country: Option<String>,
    pub country_iso2: Option<String>,
}

/// Newest photos first. `page` starts at 1.
pub fn list(
    conn: &Connection,
    filter: &GalleryFilter,
    page: i64,
    page_size: i64,
) -> AppResult<Paged<GalleryPhoto>> {
    let page = page.max(1);
    let page_size = page_size.clamp(1, 500);
    let mut conditions = vec!["i.deleted_at IS NULL", "b.deleted_at IS NULL"];
    let mut args: Vec<Box<dyn ToSql>> = Vec::new();
    if let Some(kind) = filter.kind {
        conditions.push("i.kind = ?");
        args.push(Box::new(kind.as_str()));
    }
    if let Some(country_id) = filter.country_id {
        conditions.push("br.country_id = ?");
        args.push(Box::new(country_id));
    }
    let from = format!(
        "FROM photos p
           JOIN items i ON i.id = p.item_id
           JOIN beers b ON b.id = i.beer_id
           LEFT JOIN breweries br ON br.id = b.brewery_id
           LEFT JOIN countries c ON c.id = br.country_id
          WHERE {}",
        conditions.join(" AND ")
    );
    let refs: Vec<&dyn ToSql> = args.iter().map(|a| a.as_ref()).collect();
    let total: i64 = conn.query_row(&format!("SELECT COUNT(*) {from}"), refs.as_slice(), |r| {
        r.get(0)
    })?;

    let mut with_paging = refs.clone();
    let (limit, offset) = (page_size, (page - 1) * page_size);
    with_paging.push(&limit);
    with_paging.push(&offset);
    let mut stmt = conn.prepare(&format!(
        "SELECT p.id, p.rel_path, p.thumb_path, i.id, i.kind, i.name, i.colnect_code, b.id, b.name,
                c.name, c.iso2
           {from}
          ORDER BY p.id DESC LIMIT ? OFFSET ?"
    ))?;
    let items = stmt
        .query_map(with_paging.as_slice(), |row| {
            let kind: String = row.get(4)?;
            Ok(GalleryPhoto {
                id: row.get(0)?,
                rel_path: row.get(1)?,
                thumb_path: row.get(2)?,
                item_id: row.get(3)?,
                kind: ItemKind::parse(&kind).unwrap_or(ItemKind::Other),
                item_name: row.get(5)?,
                colnect_code: row.get(6)?,
                beer_id: row.get(7)?,
                beer_name: row.get(8)?,
                country: row.get(9)?,
                country_iso2: row.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Paged {
        items,
        total,
        page,
        page_size,
    })
}

#[cfg(test)]
mod tests {
    use rusqlite::params;

    use super::*;
    use crate::db::open_in_memory;
    use crate::models::{BeerInput, ItemInput};
    use crate::repo::{beers, countries, items};

    fn beer(conn: &Connection, name: &str, country: &str) -> i64 {
        beers::create(
            conn,
            &BeerInput {
                name: name.into(),
                brewery_name: Some(format!("Cervecera {name}")),
                country_name: Some(country.into()),
                ..Default::default()
            },
        )
        .unwrap()
    }

    fn item_with_photo(conn: &Connection, beer_id: i64, kind: ItemKind, sha: &str) -> i64 {
        let item = items::create(conn, beer_id, &ItemInput::new(kind), true)
            .unwrap()
            .id;
        conn.execute(
            "INSERT INTO photos (item_id, sha256, rel_path, thumb_path, sort_order) VALUES (?1, ?2, ?3, ?4, 0)",
            params![item, sha, format!("photos/{sha}.jpg"), format!("photos/{sha}.thumb.jpg")],
        )
        .unwrap();
        item
    }

    #[test]
    fn lists_live_photos_newest_first_and_filters_by_kind_and_country() {
        let conn = open_in_memory().unwrap();
        let mahou = beer(&conn, "Mahou", "España");
        let duvel = beer(&conn, "Duvel", "Bélgica");
        item_with_photo(&conn, mahou, ItemKind::Cap, "aa");
        item_with_photo(&conn, duvel, ItemKind::Label, "bb");
        let gone = item_with_photo(&conn, mahou, ItemKind::Coaster, "cc");
        items::soft_delete(&conn, gone).unwrap();
        let trashed_beer = beer(&conn, "Borrada", "España");
        item_with_photo(&conn, trashed_beer, ItemKind::Cap, "dd");
        beers::soft_delete(&conn, trashed_beer).unwrap();

        let all = list(&conn, &GalleryFilter::default(), 1, 50).unwrap();
        assert_eq!(all.total, 2);
        assert_eq!(
            all.items
                .iter()
                .map(|p| p.beer_name.as_str())
                .collect::<Vec<_>>(),
            vec!["Duvel", "Mahou"]
        );
        assert_eq!(all.items[1].country_iso2.as_deref(), Some("es"));

        let caps = list(
            &conn,
            &GalleryFilter {
                kind: Some(ItemKind::Cap),
                country_id: None,
            },
            1,
            50,
        )
        .unwrap();
        assert_eq!(caps.items.len(), 1);
        assert_eq!(
            caps.items[0].thumb_path.as_deref(),
            Some("photos/aa.thumb.jpg")
        );

        let belgium = countries::upsert(&conn, "Bélgica").unwrap();
        let by_country = list(
            &conn,
            &GalleryFilter {
                kind: None,
                country_id: Some(belgium),
            },
            1,
            50,
        )
        .unwrap();
        assert_eq!(by_country.total, 1);
        assert_eq!(by_country.items[0].kind, ItemKind::Label);

        let second_page = list(&conn, &GalleryFilter::default(), 2, 1).unwrap();
        assert_eq!(
            (second_page.total, second_page.items[0].beer_name.as_str()),
            (2, "Mahou")
        );
    }
}

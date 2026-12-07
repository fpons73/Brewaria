//! Trash: soft-deleted beers and items (05-UI-UX §2.7, T3.7). Emptying it is the only hard delete
//! and the moment orphan photo files are removed (H3).

use rusqlite::Connection;

use crate::error::AppResult;
use crate::models::{ItemKind, PurgeResult, TrashEntry, TrashKind};
use crate::paths::DataPaths;
use crate::services::photos;

/// Deleted beers, plus items deleted on their own (their beer is alive), newest first.
pub fn list(conn: &Connection) -> AppResult<Vec<TrashEntry>> {
    let mut stmt = conn.prepare(
        "SELECT 'beer', b.id, b.name, br.name, NULL,
                (SELECT COUNT(*) FROM items i WHERE i.beer_id = b.id AND i.deleted_at = b.deleted_at),
                b.deleted_at
           FROM beers b LEFT JOIN breweries br ON br.id = b.brewery_id
          WHERE b.deleted_at IS NOT NULL
         UNION ALL
         SELECT 'item', i.id, COALESCE(i.name, i.colnect_code, ''), b.name, i.kind, 0, i.deleted_at
           FROM items i JOIN beers b ON b.id = i.beer_id
          WHERE i.deleted_at IS NOT NULL AND b.deleted_at IS NULL
          ORDER BY 7 DESC, 2 DESC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            let kind: String = row.get(0)?;
            let item_kind: Option<String> = row.get(4)?;
            Ok(TrashEntry {
                kind: if kind == "beer" {
                    TrashKind::Beer
                } else {
                    TrashKind::Item
                },
                id: row.get(1)?,
                title: row.get(2)?,
                subtitle: row.get(3)?,
                item_kind: item_kind.as_deref().and_then(ItemKind::parse),
                item_count: row.get(5)?,
                deleted_at: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Hard-deletes everything in the trash. Returns the counters and the photo hashes whose files
/// may now be orphan; call [`remove_orphan_files`] with them after the transaction commits.
pub fn purge_rows(conn: &Connection) -> AppResult<(PurgeResult, Vec<String>)> {
    const DOOMED_ITEMS: &str = "SELECT i.id FROM items i JOIN beers b ON b.id = i.beer_id
                                 WHERE i.deleted_at IS NOT NULL OR b.deleted_at IS NOT NULL";

    let mut stmt = conn.prepare(&format!(
        "SELECT DISTINCT sha256 FROM photos WHERE item_id IN ({DOOMED_ITEMS})"
    ))?;
    let hashes = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    let photos = conn.execute(
        &format!("DELETE FROM photos WHERE item_id IN ({DOOMED_ITEMS})"),
        [],
    )? as i64;
    let items = conn.execute(
        &format!("DELETE FROM items WHERE id IN ({DOOMED_ITEMS})"),
        [],
    )? as i64;
    let beers = conn.execute("DELETE FROM beers WHERE deleted_at IS NOT NULL", [])? as i64;

    Ok((
        PurgeResult {
            beers,
            items,
            photos,
            files_removed: 0,
        },
        hashes,
    ))
}

/// Removes the files of the given hashes that no photo row references any more.
/// Returns how many hashes had their files removed.
pub fn remove_orphan_files(
    conn: &Connection,
    paths: &DataPaths,
    hashes: &[String],
) -> AppResult<i64> {
    let mut removed = 0;
    for sha256 in hashes {
        if photos::remove_files_if_orphan(conn, paths, sha256)? {
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use image::{Rgb, RgbImage};

    use super::*;
    use crate::db::open_in_memory;
    use crate::models::{BeerInput, ItemInput};
    use crate::repo::{beers, items};

    fn beer(conn: &Connection, name: &str) -> i64 {
        beers::create(
            conn,
            &BeerInput {
                name: name.into(),
                brewery_name: Some("Mahou".into()),
                country_name: Some("España".into()),
                ..Default::default()
            },
        )
        .unwrap()
    }

    fn item(conn: &Connection, beer_id: i64) -> i64 {
        items::create(conn, beer_id, &ItemInput::new(ItemKind::Cap), true)
            .unwrap()
            .id
    }

    fn photo(conn: &Connection, paths: &DataPaths, dir: &Path, item_id: i64, color: u8) -> String {
        let source = dir.join(format!("{color}.png"));
        RgbImage::from_pixel(8, 8, Rgb([color, 0, 0]))
            .save(&source)
            .unwrap();
        photos::add_from_path(conn, paths, item_id, &source)
            .unwrap()
            .sha256
    }

    #[test]
    fn list_shows_deleted_beers_and_lone_deleted_items() {
        let conn = open_in_memory().unwrap();
        let gone_beer = beer(&conn, "Borrada");
        item(&conn, gone_beer);
        item(&conn, gone_beer);
        let alive = beer(&conn, "Viva");
        let lone = item(&conn, alive);
        item(&conn, alive);
        items::soft_delete(&conn, lone).unwrap();
        beers::soft_delete(&conn, gone_beer).unwrap();

        let entries = list(&conn).unwrap();

        assert_eq!(entries.len(), 2);
        let beer_entry = entries.iter().find(|e| e.kind == TrashKind::Beer).unwrap();
        assert_eq!(beer_entry.id, gone_beer);
        assert_eq!(beer_entry.title, "Borrada");
        assert_eq!(beer_entry.subtitle.as_deref(), Some("Mahou"));
        assert_eq!(beer_entry.item_count, 2);
        let item_entry = entries.iter().find(|e| e.kind == TrashKind::Item).unwrap();
        assert_eq!(item_entry.id, lone);
        assert_eq!(item_entry.subtitle.as_deref(), Some("Viva"));
        assert_eq!(item_entry.item_kind, Some(ItemKind::Cap));
    }

    #[test]
    fn purge_deletes_trash_rows_and_orphan_files_but_keeps_shared_ones() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::ensure(&dir.path().join("data")).unwrap();
        let conn = open_in_memory().unwrap();

        let gone_beer = beer(&conn, "Borrada");
        let gone_item = item(&conn, gone_beer);
        let alive = beer(&conn, "Viva");
        let kept_item = item(&conn, alive);
        let lone = item(&conn, alive);

        let only_gone = photo(&conn, &paths, dir.path(), gone_item, 10);
        let shared = photo(&conn, &paths, dir.path(), gone_item, 20);
        photo(&conn, &paths, dir.path(), kept_item, 20);
        let only_lone = photo(&conn, &paths, dir.path(), lone, 30);

        items::soft_delete(&conn, lone).unwrap();
        beers::soft_delete(&conn, gone_beer).unwrap();

        let (mut result, hashes) = purge_rows(&conn).unwrap();
        result.files_removed = remove_orphan_files(&conn, &paths, &hashes).unwrap();

        assert_eq!(
            result,
            PurgeResult {
                beers: 1,
                items: 2,
                photos: 3,
                files_removed: 2
            }
        );
        assert!(list(&conn).unwrap().is_empty());
        let shard = |sha: &str| paths.photos.join(&sha[..2]);
        let has_file = |sha: &str| {
            fs::read_dir(shard(sha))
                .map(|entries| {
                    entries
                        .flatten()
                        .any(|e| e.file_name().to_string_lossy().starts_with(sha))
                })
                .unwrap_or(false)
        };
        assert!(!has_file(&only_gone));
        assert!(!has_file(&only_lone));
        assert!(has_file(&shared));
        assert!(beers::get(&conn, alive).unwrap().is_some());
        assert!(items::get(&conn, kept_item).unwrap().is_some());
    }
}

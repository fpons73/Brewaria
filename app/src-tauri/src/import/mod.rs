//! File import: readers and mappers. The transactional run lives in `services::import`.

pub mod collection;
pub mod csv;
pub mod mapping;
pub mod xlsx;

/// Validation of the schema against the user's real collection (T1.7, T1.8).
///
/// `Docs/` is not in the repository, so these tests are ignored by default.
/// Run them locally with `cargo test -- --ignored`.
#[cfg(test)]
mod real_collection {
    use std::path::PathBuf;

    use rusqlite::Connection;

    use super::collection::{self, map_columns, map_row};
    use super::xlsx::read_sheet;
    use crate::db::open_in_memory;
    use crate::repo::beers;

    fn workbook() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Docs/2. Colección.xlsx")
    }

    fn count(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |row| row.get(0)).unwrap()
    }

    #[test]
    #[ignore = "needs Docs/2. Colección.xlsx, which is kept out of the repository"]
    fn reads_all_rows_and_columns_of_the_collection() {
        let sheet = read_sheet(&workbook(), Some(collection::SHEET)).unwrap();

        assert_eq!(sheet.headers.len(), 25);
        assert_eq!(sheet.rows.len(), 1183);
    }

    #[test]
    #[ignore = "needs Docs/2. Colección.xlsx, which is kept out of the repository"]
    fn every_column_has_a_target_field() {
        let sheet = read_sheet(&workbook(), Some(collection::SHEET)).unwrap();

        let map = map_columns(&sheet.headers);

        assert_eq!(map.mapped_count(), 25, "unmapped: {:?}", map.ignored);
        assert!(map.ignored.is_empty());
    }

    #[test]
    #[ignore = "needs Docs/2. Colección.xlsx, which is kept out of the repository"]
    fn loads_every_row_into_the_schema_without_errors() {
        let sheet = read_sheet(&workbook(), Some(collection::SHEET)).unwrap();
        let map = map_columns(&sheet.headers);
        let mut conn = open_in_memory().unwrap();

        let tx = conn.transaction().unwrap();
        let mut failures = Vec::new();
        let mut warnings = 0;
        for (index, row) in sheet.rows.iter().enumerate() {
            let mapped = map_row(&map, row);
            warnings += mapped.warnings.len();
            if let Err(error) = beers::create(&tx, &mapped.input) {
                failures.push(format!("fila {}: {error}", index + 2));
            }
        }
        tx.commit().unwrap();

        assert!(failures.is_empty(), "{failures:#?}");
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM beers"), 1183);
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM countries WHERE name LIKE 'España%'"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM countries WHERE name = 'Inglarerra'"
            ),
            0
        );
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM breweries WHERE name = 'La Zaragozana'"
            ),
            1
        );
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM beer_fts"), 1183);
        println!(
            "countries={} breweries={} warnings={warnings}",
            count(&conn, "SELECT COUNT(*) FROM countries"),
            count(&conn, "SELECT COUNT(*) FROM breweries")
        );
    }

    #[test]
    #[ignore = "needs Docs/2. Colección.xlsx, which is kept out of the repository"]
    fn run_import_loads_the_whole_collection() {
        use std::sync::atomic::AtomicBool;

        use crate::services::import::{self, ImportKind, ImportMode, ImportOptions};

        let preview = import::preview(&workbook()).unwrap();
        assert_eq!(preview.detected_kind, ImportKind::CollectionXlsx);
        assert_eq!(preview.columns.len(), 25);
        assert_eq!(preview.sample_rows.len(), 5);
        assert!(preview.suggested_mapping.iter().all(Option::is_some));

        let mut conn = open_in_memory().unwrap();
        let tx = conn.transaction().unwrap();
        let report = import::run(
            &tx,
            &workbook(),
            &ImportOptions {
                mapping: preview.suggested_mapping,
                mode: ImportMode::Merge,
                default_kind: None,
            },
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        tx.commit().unwrap();

        assert_eq!(
            (report.rows_total, report.rows_created, report.rows_failed),
            (1183, 1183, 0)
        );
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM beers"), 1183);
        assert!(report.ignored_columns.is_empty());
    }
}

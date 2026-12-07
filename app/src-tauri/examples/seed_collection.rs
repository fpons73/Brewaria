//! Development helper until the import wizard exists (phase 5): loads the collection workbook
//! into a data folder.
//!
//! ```text
//! cargo run --example seed_collection -- "<workbook.xlsx>" "<data folder>"
//! ```
//!
//! Then start the app on that folder with `BREWARIA_DATA_DIR=<data folder>` (debug builds only).

use std::path::PathBuf;

use brewaria_lib::db;
use brewaria_lib::import::collection::{self, map_columns, map_row};
use brewaria_lib::import::xlsx::read_sheet;
use brewaria_lib::paths::DataPaths;
use brewaria_lib::repo::{beers, countries};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(workbook), Some(root)) = (args.next(), args.next()) else {
        eprintln!("usage: seed_collection <workbook.xlsx> <data folder>");
        std::process::exit(2);
    };
    let paths = DataPaths::ensure(&PathBuf::from(root))?;
    let mut conn = db::open(&paths.database)?;
    let existing: i64 = conn.query_row("SELECT COUNT(*) FROM beers", [], |r| r.get(0))?;
    if existing > 0 {
        eprintln!(
            "{} already has {existing} beers; use an empty folder",
            paths.database.display()
        );
        std::process::exit(1);
    }

    let sheet = read_sheet(&PathBuf::from(workbook), Some(collection::SHEET))?;
    let map = map_columns(&sheet.headers);
    let tx = conn.transaction()?;
    let mut created = 0;
    for (index, row) in sheet.rows.iter().enumerate() {
        match beers::create(&tx, &map_row(&map, row).input) {
            Ok(_) => created += 1,
            Err(error) => eprintln!("row {}: {error}", index + 2),
        }
    }
    countries::backfill_flag_codes(&tx)?;
    tx.commit()?;
    println!("{created} beers loaded into {}", paths.database.display());
    Ok(())
}

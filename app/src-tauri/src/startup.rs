//! Opening the catalog at start: single-writer lock, pending restore and read-only fallback.

use std::fs::{File, TryLockError};
use std::path::PathBuf;

use rusqlite::Connection;

use crate::db;
use crate::error::AppResult;
use crate::paths::DataPaths;
use crate::repo;
use crate::services::backup;

/// The open catalog and what happened while opening it.
pub struct Startup {
    pub conn: Connection,
    /// Held for the whole session: only its owner may write (PRD edge case 5).
    pub lock: Option<File>,
    pub read_only: bool,
    /// Folder holding the data replaced by a restore applied at this start.
    pub restored_from: Option<PathBuf>,
    /// Problem to show the user without blocking the app.
    pub warning: Option<String>,
}

pub fn open_catalog(paths: &DataPaths) -> AppResult<Startup> {
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(paths.root.join("brewaria.lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Ok(Startup {
                conn: db::open_read_only(&paths.database)?,
                lock: None,
                read_only: true,
                restored_from: None,
                warning: None,
            });
        }
        Err(TryLockError::Error(error)) => return Err(error.into()),
    }

    let mut restored_from = None;
    let mut warning = None;
    let conn = match backup::apply_pending_restore(paths)? {
        None => db::open(&paths.database)?,
        Some(kept) => {
            let opened =
                db::open(&paths.database).and_then(|c| backup::check_integrity(&c).map(|_| c));
            match opened {
                Ok(conn) => {
                    restored_from = Some(kept);
                    conn
                }
                Err(error) => {
                    backup::undo_restore(paths, &kept)?;
                    warning = Some(format!(
                        "No se pudo restaurar el backup y se mantienen los datos anteriores: {error}"
                    ));
                    db::open(&paths.database)?
                }
            }
        }
    };
    repo::countries::backfill_flag_codes(&conn)?;
    Ok(Startup {
        conn,
        lock: Some(lock),
        read_only: false,
        restored_from,
        warning,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_instance_opens_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::ensure(dir.path()).unwrap();

        let first = open_catalog(&paths).unwrap();
        let second = open_catalog(&paths).unwrap();

        assert!(!first.read_only);
        assert!(second.read_only);
        assert!(second.lock.is_none());
        drop(first);
        drop(second);
        assert!(!open_catalog(&paths).unwrap().read_only);
    }

    #[test]
    fn applies_a_staged_restore_at_start() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::ensure(dir.path()).unwrap();
        let start = open_catalog(&paths).unwrap();
        let backup = backup::run(&start.conn, &paths).unwrap();
        start
            .conn
            .execute("INSERT INTO countries (name) VALUES ('Bélgica')", [])
            .unwrap();
        backup::stage_restore(&paths, std::path::Path::new(&backup.path)).unwrap();
        drop(start);

        let restarted = open_catalog(&paths).unwrap();

        assert!(restarted.restored_from.is_some());
        assert!(restarted.warning.is_none());
        let count: i64 = restarted
            .conn
            .query_row("SELECT COUNT(*) FROM countries", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}

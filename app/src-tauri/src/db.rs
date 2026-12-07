use std::path::Path;

use rusqlite::Connection;

use crate::error::AppResult;

mod embedded {
    refinery::embed_migrations!("migrations");
}

/// Applies the connection pragmas required by the app (see 02-ARQUITECTURA §3).
fn configure(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 5000;",
    )?;
    Ok(())
}

fn migrate(conn: &mut Connection) -> AppResult<()> {
    embedded::migrations::runner().run(conn)?;
    Ok(())
}

/// Opens (or creates) the database file, configures it and runs pending migrations.
pub fn open(path: &Path) -> AppResult<Connection> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

/// Opens an existing database without write access, for a second instance of the app
/// (PRD edge case 5). Migrations are not run.
pub fn open_read_only(path: &Path) -> AppResult<Connection> {
    let conn = Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
    Ok(conn)
}

/// Highest applied migration (shown in Ajustes → Acerca de).
pub fn schema_version(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM refinery_schema_history",
        [],
        |row| row.get(0),
    )?)
}

/// Opens an in-memory database with the same configuration and migrations. Used by tests.
#[cfg(test)]
pub fn open_in_memory() -> AppResult<Connection> {
    let mut conn = Connection::open_in_memory()?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pragma(conn: &Connection, name: &str) -> String {
        conn.query_row(&format!("PRAGMA {name}"), [], |row| {
            row.get::<_, rusqlite::types::Value>(0)
        })
        .map(|v| match v {
            rusqlite::types::Value::Integer(i) => i.to_string(),
            rusqlite::types::Value::Text(t) => t,
            other => format!("{other:?}"),
        })
        .unwrap()
    }

    #[test]
    fn opens_in_memory_with_foreign_keys_and_migration_table() {
        let conn = open_in_memory().unwrap();
        assert_eq!(pragma(&conn, "foreign_keys"), "1");
        let history: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'refinery_schema_history'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(history, 1);
    }

    #[test]
    fn opens_file_database_in_wal_mode() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open(&dir.path().join("brewaria.db")).unwrap();
        assert_eq!(pragma(&conn, "journal_mode"), "wal");
        assert_eq!(pragma(&conn, "synchronous"), "1");
        assert_eq!(pragma(&conn, "busy_timeout"), "5000");
    }

    #[test]
    fn reopening_an_existing_database_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brewaria.db");
        drop(open(&path).unwrap());
        assert!(open(&path).is_ok());
    }

    #[test]
    fn read_only_connection_rejects_writes_with_read_only_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brewaria.db");
        let writer = open(&path).unwrap();
        writer
            .execute("INSERT INTO countries (name) VALUES ('España')", [])
            .unwrap();

        let reader = open_read_only(&path).unwrap();
        let count: i64 = reader
            .query_row("SELECT COUNT(*) FROM countries", [], |r| r.get(0))
            .unwrap();
        let write = reader
            .execute("INSERT INTO countries (name) VALUES ('Bélgica')", [])
            .map_err(crate::error::AppError::from);

        assert_eq!(count, 1);
        assert!(matches!(write, Err(crate::error::AppError::ReadOnly)));
        assert_eq!(schema_version(&reader).unwrap(), 4);
    }
}

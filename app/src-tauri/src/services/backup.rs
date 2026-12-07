//! Backups and restore (PRD H7, 04-API-Y-FLUJOS §4.2–4.3).
//!
//! A backup is `backups/brewaria-YYYYMMDDTHHMMSS.zip` (local time) holding `brewaria.db`, a
//! consistent copy made with `VACUUM INTO`, and the `photos/` tree. The ZIP is written to a
//! `.part` file and renamed when complete, so a failure (e.g. a full disk) never leaves a broken
//! backup and never touches the previous ones (PRD edge case 6).
//!
//! Restoring never moves files that are in use: [`stage_restore`] extracts and checks the
//! backup into `restore-staging/`, the app restarts, and [`apply_pending_restore`] swaps the
//! data in before the database is opened. The replaced data is kept in `restore-<ts>/`.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::{AppError, AppResult};
use crate::paths::DataPaths;
use crate::repo::settings;

const PREFIX: &str = "brewaria-";
const DB_ENTRY: &str = "brewaria.db";
const PHOTOS_ENTRY: &str = "photos";
const STAGING: &str = "restore-staging";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
    pub file_name: String,
    pub path: String,
    pub bytes: u64,
    /// Local time from the file name, `YYYY-MM-DDTHH:MM:SS`; `null` for foreign file names.
    pub created_at: Option<String>,
}

fn io_error(error: impl std::fmt::Display) -> AppError {
    AppError::Io(io::Error::other(error.to_string()))
}

/// `brewaria-20261207T153012.zip` → `2026-12-07T15:30:12`.
fn created_at(file_name: &str) -> Option<String> {
    let stamp = file_name.strip_prefix(PREFIX)?.strip_suffix(".zip")?;
    let stamp = stamp.split('-').next()?;
    let (date, time) = stamp.split_once('T')?;
    if date.len() != 8 || !(time.len() == 4 || time.len() == 6) {
        return None;
    }
    if !date.chars().chain(time.chars()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let seconds = if time.len() == 6 { &time[4..6] } else { "00" };
    Some(format!(
        "{}-{}-{}T{}:{}:{seconds}",
        &date[0..4],
        &date[4..6],
        &date[6..8],
        &time[0..2],
        &time[2..4]
    ))
}

fn summary(path: &Path) -> AppResult<BackupSummary> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(BackupSummary {
        created_at: created_at(&file_name),
        bytes: fs::metadata(path)?.len(),
        path: path.display().to_string(),
        file_name,
    })
}

/// Size and date of one backup file (for a ZIP chosen outside the backups folder).
pub fn list_one(path: &Path) -> AppResult<BackupSummary> {
    summary(path)
}

/// Backups in the backups folder, newest first.
pub fn list(paths: &DataPaths) -> AppResult<Vec<BackupSummary>> {
    let mut backups = Vec::new();
    for entry in fs::read_dir(&paths.backups)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if path.is_file() && created_at(name).is_some() {
            backups.push(summary(&path)?);
        }
    }
    backups.sort_by(|a, b| b.file_name.cmp(&a.file_name));
    Ok(backups)
}

/// Deletes the oldest backups beyond `retention`. Returns how many were deleted.
pub fn prune(paths: &DataPaths, retention: u32) -> AppResult<usize> {
    let backups = list(paths)?;
    let mut removed = 0;
    for backup in backups.iter().skip(retention as usize) {
        fs::remove_file(&backup.path)?;
        removed += 1;
    }
    Ok(removed)
}

/// True when there is no backup yet or the last one is older than 24 h.
pub fn is_due(conn: &Connection) -> AppResult<bool> {
    Ok(conn.query_row(
        "SELECT COALESCE(julianday('now') - julianday(?1) >= 1, 1)",
        [settings::get(conn, settings::BACKUP_LAST_RUN)?],
        |row| row.get(0),
    )?)
}

fn add_dir(zip: &mut ZipWriter<File>, dir: &Path, prefix: &str) -> AppResult<()> {
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.add_directory(format!("{prefix}/"), stored)
        .map_err(io_error)?;
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        let path = entry.path();
        if path.is_dir() {
            add_dir(zip, &path, &name)?;
        } else {
            // Photos are already compressed: storing them is as small and much faster.
            zip.start_file(name, stored).map_err(io_error)?;
            io::copy(&mut File::open(&path)?, zip)?;
        }
    }
    Ok(())
}

fn write_zip(target: &Path, database: &Path, photos: &Path) -> AppResult<()> {
    let mut zip = ZipWriter::new(File::create(target)?);
    let deflated = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);
    zip.start_file(DB_ENTRY, deflated).map_err(io_error)?;
    io::copy(&mut File::open(database)?, &mut zip)?;
    add_dir(&mut zip, photos, PHOTOS_ENTRY)?;
    zip.finish().map_err(io_error)?.sync_all()?;
    Ok(())
}

/// Creates a backup, records `backup.last_run` and applies the retention.
pub fn run(conn: &Connection, paths: &DataPaths) -> AppResult<BackupSummary> {
    let (stamp, now): (String, String) = conn.query_row(
        "SELECT strftime('%Y%m%dT%H%M%S', 'now', 'localtime'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let mut target = paths.backups.join(format!("{PREFIX}{stamp}.zip"));
    let mut n = 2;
    while target.exists() {
        target = paths.backups.join(format!("{PREFIX}{stamp}-{n}.zip"));
        n += 1;
    }
    let part = target.with_extension("zip.part");
    let snapshot = paths.backups.join(format!(".{PREFIX}{stamp}.db"));

    let result = (|| {
        let _ = fs::remove_file(&snapshot);
        conn.execute("VACUUM INTO ?1", [snapshot.to_string_lossy()])?;
        write_zip(&part, &snapshot, &paths.photos)?;
        fs::rename(&part, &target)?;
        Ok(())
    })();
    let _ = fs::remove_file(&snapshot);
    if let Err(error) = result {
        let _ = fs::remove_file(&part);
        return Err(error);
    }

    settings::put(conn, settings::BACKUP_LAST_RUN, Some(&now))?;
    prune(paths, settings::retention(conn)?)?;
    summary(&target)
}

fn integrity_ok(database: &Path) -> AppResult<()> {
    let conn = Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let result: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    let has_beers: bool = conn.query_row(
        "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type = 'table' AND name = 'beers'",
        [],
        |row| row.get(0),
    )?;
    if result != "ok" || !has_beers {
        return Err(AppError::Import(format!(
            "La base de datos del backup no es válida: {result}"
        )));
    }
    Ok(())
}

/// Extracts a backup into `restore-staging/` and checks it. The swap happens on the next start.
pub fn stage_restore(paths: &DataPaths, zip_path: &Path) -> AppResult<BackupSummary> {
    let info = summary(zip_path)?;
    let tmp = paths.root.join(format!("{STAGING}.tmp"));
    let staging = paths.root.join(STAGING);
    let _ = fs::remove_dir_all(&tmp);

    let result = (|| {
        let mut archive = ZipArchive::new(File::open(zip_path)?)
            .map_err(|e| AppError::Import(format!("No es un ZIP válido: {e}")))?;
        if archive.by_name(DB_ENTRY).is_err() {
            return Err(AppError::Import(format!(
                "El ZIP no contiene {DB_ENTRY}: no es un backup de Brewaria"
            )));
        }
        archive.extract(&tmp).map_err(io_error)?;
        integrity_ok(&tmp.join(DB_ENTRY))?;
        fs::create_dir_all(tmp.join(PHOTOS_ENTRY))?;
        let _ = fs::remove_dir_all(&staging);
        fs::rename(&tmp, &staging)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&tmp);
    }
    result.map(|_| info)
}

fn move_if_exists(from: &Path, to: &Path) -> AppResult<()> {
    if from.exists() {
        fs::rename(from, to)?;
    }
    Ok(())
}

fn sidecars(database: &Path) -> [PathBuf; 2] {
    let name = database.file_name().unwrap_or_default().to_string_lossy();
    [
        database.with_file_name(format!("{name}-wal")),
        database.with_file_name(format!("{name}-shm")),
    ]
}

/// Swaps in a staged restore before the database is opened. Returns the folder where the
/// replaced data was kept, or `None` when nothing was pending.
pub fn apply_pending_restore(paths: &DataPaths) -> AppResult<Option<PathBuf>> {
    let staging = paths.root.join(STAGING);
    if !staging.join(DB_ENTRY).is_file() {
        return Ok(None);
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let kept = paths.root.join(format!("restore-{stamp}"));
    fs::create_dir_all(&kept)?;

    move_if_exists(&paths.database, &kept.join(DB_ENTRY))?;
    for (sidecar, name) in sidecars(&paths.database)
        .iter()
        .zip(["brewaria.db-wal", "brewaria.db-shm"])
    {
        move_if_exists(sidecar, &kept.join(name))?;
    }
    move_if_exists(&paths.photos, &kept.join(PHOTOS_ENTRY))?;

    fs::rename(staging.join(DB_ENTRY), &paths.database)?;
    fs::rename(staging.join(PHOTOS_ENTRY), &paths.photos)?;
    fs::remove_dir_all(&staging)?;
    Ok(Some(kept))
}

/// Puts back the data kept by [`apply_pending_restore`] (used when the restored base fails to open).
pub fn undo_restore(paths: &DataPaths, kept: &Path) -> AppResult<()> {
    let _ = fs::remove_file(&paths.database);
    for sidecar in sidecars(&paths.database) {
        let _ = fs::remove_file(sidecar);
    }
    let _ = fs::remove_dir_all(&paths.photos);
    move_if_exists(&kept.join(DB_ENTRY), &paths.database)?;
    move_if_exists(&kept.join("brewaria.db-wal"), &sidecars(&paths.database)[0])?;
    move_if_exists(&kept.join("brewaria.db-shm"), &sidecars(&paths.database)[1])?;
    move_if_exists(&kept.join(PHOTOS_ENTRY), &paths.photos)?;
    fs::create_dir_all(&paths.photos)?;
    let _ = fs::remove_dir(kept);
    Ok(())
}

/// `PRAGMA integrity_check` on the open database (run at start after a restore).
pub fn check_integrity(conn: &Connection) -> AppResult<()> {
    let result: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result == "ok" {
        Ok(())
    } else {
        Err(AppError::Import(format!(
            "La base restaurada no supera integrity_check: {result}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;
    use crate::db;
    use crate::models::BeerInput;
    use crate::repo::beers;

    fn setup() -> (tempfile::TempDir, DataPaths, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::ensure(dir.path()).unwrap();
        let conn = db::open(&paths.database).unwrap();
        (dir, paths, conn)
    }

    fn add_beer(conn: &Connection, name: &str) {
        beers::create(
            conn,
            &BeerInput {
                name: name.into(),
                ..Default::default()
            },
        )
        .unwrap();
    }

    fn beer_names(conn: &Connection) -> Vec<String> {
        let mut stmt = conn
            .prepare("SELECT name FROM beers ORDER BY name")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    #[test]
    fn backup_zip_contains_the_database_and_photos() {
        let (_dir, paths, conn) = setup();
        add_beer(&conn, "Orval");
        fs::create_dir_all(paths.photos.join("ab")).unwrap();
        fs::write(paths.photos.join("ab").join("abcd.jpg"), b"jpeg").unwrap();

        let backup = run(&conn, &paths).unwrap();

        assert!(backup.file_name.starts_with("brewaria-") && backup.file_name.ends_with(".zip"));
        assert!(backup.created_at.is_some());
        let mut archive = ZipArchive::new(File::open(&backup.path).unwrap()).unwrap();
        let names: Vec<String> = archive
            .file_names()
            .map(|n| n.unwrap().into_owned())
            .collect();
        assert!(names.contains(&"brewaria.db".to_string()), "{names:?}");
        assert!(names.contains(&"photos/".to_string()), "{names:?}");
        let mut photo = Vec::new();
        archive
            .by_name("photos/ab/abcd.jpg")
            .unwrap()
            .read_to_end(&mut photo)
            .unwrap();
        assert_eq!(photo, b"jpeg");
        assert!(
            settings::get(&conn, settings::BACKUP_LAST_RUN)
                .unwrap()
                .is_some()
        );
        assert!(!is_due(&conn).unwrap());
        let leftovers: Vec<_> = fs::read_dir(&paths.backups)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(leftovers.len(), 1, "{leftovers:?}");
    }

    #[test]
    fn eleven_backups_leave_ten() {
        let (_dir, paths, conn) = setup();
        for _ in 0..11 {
            run(&conn, &paths).unwrap();
        }
        assert_eq!(list(&paths).unwrap().len(), 10);
    }

    #[test]
    fn retention_setting_is_applied_and_oldest_go_first() {
        let (_dir, paths, conn) = setup();
        for stamp in ["20240101T0900", "20250101T090000", "20230101T0900"] {
            fs::write(paths.backups.join(format!("brewaria-{stamp}.zip")), b"x").unwrap();
        }
        fs::write(paths.backups.join("notas.zip"), b"x").unwrap();
        settings::set(&conn, settings::BACKUP_RETENTION, "2").unwrap();

        let newest = run(&conn, &paths).unwrap();

        let names: Vec<String> = list(&paths)
            .unwrap()
            .into_iter()
            .map(|b| b.file_name)
            .collect();
        assert_eq!(
            names,
            vec![newest.file_name, "brewaria-20250101T090000.zip".into()]
        );
        assert!(paths.backups.join("notas.zip").exists());
    }

    #[test]
    fn backup_is_due_without_a_recent_run() {
        let (_dir, _paths, conn) = setup();
        assert!(is_due(&conn).unwrap());
        settings::put(
            &conn,
            settings::BACKUP_LAST_RUN,
            Some("2020-01-01T00:00:00.000Z"),
        )
        .unwrap();
        assert!(is_due(&conn).unwrap());
    }

    #[test]
    fn failed_backup_keeps_previous_ones_and_leaves_no_partial_file() {
        let (_dir, paths, conn) = setup();
        let previous = run(&conn, &paths).unwrap();
        let last_run = settings::get(&conn, settings::BACKUP_LAST_RUN).unwrap();
        // A file where the photos folder should be makes the ZIP step fail.
        fs::remove_dir_all(&paths.photos).unwrap();
        fs::write(&paths.photos, b"not a folder").unwrap();

        assert!(run(&conn, &paths).is_err());

        let names: Vec<_> = fs::read_dir(&paths.backups)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec![previous.file_name]);
        assert_eq!(
            settings::get(&conn, settings::BACKUP_LAST_RUN).unwrap(),
            last_run
        );
    }

    #[test]
    fn restore_brings_back_the_previous_data() {
        let (_dir, paths, conn) = setup();
        add_beer(&conn, "Antes");
        fs::write(paths.photos.join("vieja.jpg"), b"old").unwrap();
        let backup = run(&conn, &paths).unwrap();
        add_beer(&conn, "Después");
        fs::write(paths.photos.join("nueva.jpg"), b"new").unwrap();

        let staged = stage_restore(&paths, Path::new(&backup.path)).unwrap();
        assert_eq!(staged.file_name, backup.file_name);
        drop(conn);
        let kept = apply_pending_restore(&paths).unwrap().unwrap();
        let conn = db::open(&paths.database).unwrap();
        check_integrity(&conn).unwrap();

        assert_eq!(beer_names(&conn), vec!["Antes"]);
        assert!(paths.photos.join("vieja.jpg").exists());
        assert!(!paths.photos.join("nueva.jpg").exists());
        assert!(kept.join("photos").join("nueva.jpg").exists());
        let old = Connection::open(kept.join(DB_ENTRY)).unwrap();
        assert_eq!(beer_names(&old), vec!["Antes", "Después"]);
        assert_eq!(apply_pending_restore(&paths).unwrap(), None);
    }

    #[test]
    fn undo_restore_puts_the_kept_data_back() {
        let (_dir, paths, conn) = setup();
        add_beer(&conn, "Antes");
        let backup = run(&conn, &paths).unwrap();
        add_beer(&conn, "Después");
        stage_restore(&paths, Path::new(&backup.path)).unwrap();
        drop(conn);

        let kept = apply_pending_restore(&paths).unwrap().unwrap();
        undo_restore(&paths, &kept).unwrap();

        let conn = db::open(&paths.database).unwrap();
        assert_eq!(beer_names(&conn), vec!["Antes", "Después"]);
        assert!(!kept.exists());
    }

    #[test]
    fn rejects_a_zip_without_a_database() {
        let (_dir, paths, _conn) = setup();
        let path = paths.root.join("otro.zip");
        let mut zip = ZipWriter::new(File::create(&path).unwrap());
        zip.start_file("hola.txt", SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap();

        assert!(
            matches!(stage_restore(&paths, &path), Err(AppError::Import(m)) if m.contains("brewaria.db"))
        );
        assert!(!paths.root.join(STAGING).exists());
    }

    #[test]
    fn rejects_a_corrupt_database() {
        let (_dir, paths, _conn) = setup();
        let path = paths.root.join("roto.zip");
        let mut zip = ZipWriter::new(File::create(&path).unwrap());
        zip.start_file(DB_ENTRY, SimpleFileOptions::default())
            .unwrap();
        io::Write::write_all(&mut zip, &[7u8; 4096]).unwrap();
        zip.finish().unwrap();

        assert!(stage_restore(&paths, &path).is_err());
        assert!(!paths.root.join(STAGING).exists());
        assert!(!paths.root.join(format!("{STAGING}.tmp")).exists());
    }

    #[test]
    fn parses_backup_dates_from_file_names() {
        assert_eq!(
            created_at("brewaria-20261207T153012.zip").as_deref(),
            Some("2026-12-07T15:30:12")
        );
        assert_eq!(
            created_at("brewaria-20261207T1530.zip").as_deref(),
            Some("2026-12-07T15:30:00")
        );
        assert_eq!(
            created_at("brewaria-20261207T153012-2.zip").as_deref(),
            Some("2026-12-07T15:30:12")
        );
        assert_eq!(created_at("brewaria-hoy.zip"), None);
    }
}

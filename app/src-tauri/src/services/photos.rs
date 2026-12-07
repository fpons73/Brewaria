//! Photo storage (H3, T2.1-T2.4).
//!
//! Files are copied into the data folder (the original is never referenced), named after their
//! SHA-256 and sharded by the first two hex characters: `photos/ab/abcd….jpg`. The same file is
//! stored once on disk and may be attached to several items; it is removed when no row uses it.
//! Each stored file gets a JPEG thumbnail of at most 512 px: `photos/ab/abcd….thumb.jpg`.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, ImageReader};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};
use crate::models::PhotoDto;
use crate::paths::DataPaths;

pub const MAX_BYTES: u64 = 20 * 1024 * 1024;
pub const THUMB_MAX_PX: u32 = 512;
pub const ALLOWED_EXTENSIONS: &[&str] =
    &["jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif"];

const SELECT_PHOTO: &str = "
SELECT id, item_id, sha256, rel_path, thumb_path, mime, width, height, bytes, sort_order, created_at
  FROM photos";

fn map_row(row: &Row<'_>) -> rusqlite::Result<PhotoDto> {
    Ok(PhotoDto {
        id: row.get(0)?,
        item_id: row.get(1)?,
        sha256: row.get(2)?,
        rel_path: row.get(3)?,
        thumb_path: row.get(4)?,
        mime: row.get(5)?,
        width: row.get(6)?,
        height: row.get(7)?,
        bytes: row.get(8)?,
        sort_order: row.get(9)?,
        created_at: row.get(10)?,
    })
}

/// A file that could not be added, with the reason shown to the user.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RejectedPhoto {
    pub file: String,
    pub message: String,
}

/// Outcome of adding several files: one bad file never blocks the others (PRD edge case 2).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddPhotosResult {
    pub added: Vec<PhotoDto>,
    pub rejected: Vec<RejectedPhoto>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// Checks extension and size before reading the file (T2.2).
fn validate_source(path: &Path) -> AppResult<()> {
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !ALLOWED_EXTENSIONS.contains(&extension.as_str()) {
        return Err(AppError::Validation(format!(
            "Formato no admitido (.{extension}). Usa jpg, jpeg, png, webp, gif, bmp o tiff"
        )));
    }
    let size = fs::metadata(path)?.len();
    if size > MAX_BYTES {
        return Err(AppError::Validation(format!(
            "La imagen ocupa {:.1} MB; el máximo es 20 MB",
            size as f64 / 1024.0 / 1024.0
        )));
    }
    Ok(())
}

fn decode(bytes: &[u8]) -> AppResult<(DynamicImage, ImageFormat)> {
    let invalid = || AppError::Validation("La imagen está dañada o no se puede leer".into());
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| invalid())?;
    let format = reader.format().ok_or_else(invalid)?;
    let image = reader.decode().map_err(|_| invalid())?;
    Ok((image, format))
}

fn extension_for(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Bmp => "bmp",
        ImageFormat::Tiff => "tiff",
        _ => "img",
    }
}

/// Writes `bytes` to `target` through a temporary file so a crash never leaves a partial photo.
fn write_atomically(target: &Path, bytes: &[u8]) -> AppResult<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = target.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, target)?;
    Ok(())
}

fn write_thumbnail(image: &DynamicImage, target: &Path) -> AppResult<()> {
    let thumb = image.thumbnail(THUMB_MAX_PX, THUMB_MAX_PX).to_rgb8();
    let mut encoded = Vec::new();
    thumb
        .write_to(&mut Cursor::new(&mut encoded), ImageFormat::Jpeg)
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    write_atomically(target, &encoded)
}

fn absolute(paths: &DataPaths, rel_path: &str) -> PathBuf {
    paths.root.join(rel_path)
}

/// Copies one image into the store and attaches it to the item, as the last photo.
/// Adding the same file twice to the same item returns the existing photo.
pub fn add_from_path(
    conn: &Connection,
    paths: &DataPaths,
    item_id: i64,
    source: &Path,
) -> AppResult<PhotoDto> {
    let item_alive: Option<i64> = conn
        .query_row(
            "SELECT id FROM items WHERE id = ?1 AND deleted_at IS NULL",
            [item_id],
            |r| r.get(0),
        )
        .optional()?;
    if item_alive.is_none() {
        return Err(AppError::NotFound(format!("Pieza {item_id} no encontrada")));
    }

    validate_source(source)?;
    let bytes = fs::read(source)?;
    let sha256 = hex(&Sha256::digest(&bytes));

    if let Some(existing) = conn
        .query_row(
            &format!("{SELECT_PHOTO} WHERE item_id = ?1 AND sha256 = ?2"),
            params![item_id, sha256],
            map_row,
        )
        .optional()?
    {
        return Ok(existing);
    }

    let (image, format) = decode(&bytes)?;
    let shard = &sha256[..2];
    let rel_path = format!("photos/{shard}/{sha256}.{}", extension_for(format));
    let thumb_path = format!("photos/{shard}/{sha256}.thumb.jpg");

    let file = absolute(paths, &rel_path);
    if !file.exists() {
        write_atomically(&file, &bytes)?;
    }
    let thumb = absolute(paths, &thumb_path);
    if !thumb.exists() {
        write_thumbnail(&image, &thumb)?;
    }

    let inserted = conn.query_row(
        "INSERT INTO photos (item_id, sha256, rel_path, thumb_path, mime, width, height, bytes, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                 (SELECT IFNULL(MAX(sort_order) + 1, 0) FROM photos WHERE item_id = ?1))
         RETURNING id",
        params![
            item_id,
            sha256,
            rel_path,
            thumb_path,
            format.to_mime_type(),
            image.width(),
            image.height(),
            bytes.len() as i64,
        ],
        |row| row.get::<_, i64>(0),
    );
    let id = match inserted {
        Ok(id) => id,
        Err(error) => {
            remove_files_if_orphan(conn, paths, &sha256)?;
            return Err(error.into());
        }
    };
    Ok(conn.query_row(&format!("{SELECT_PHOTO} WHERE id = ?1"), [id], map_row)?)
}

/// Adds several files; files that fail validation are reported instead of aborting the batch.
pub fn add_many(
    conn: &Connection,
    paths: &DataPaths,
    item_id: i64,
    sources: &[PathBuf],
) -> AppResult<AddPhotosResult> {
    let mut result = AddPhotosResult::default();
    for source in sources {
        match add_from_path(conn, paths, item_id, source) {
            Ok(photo) => result.added.push(photo),
            Err(AppError::Validation(message)) => {
                result.rejected.push(RejectedPhoto {
                    file: file_name(source),
                    message,
                });
            }
            Err(AppError::Io(error)) => {
                result.rejected.push(RejectedPhoto {
                    file: file_name(source),
                    message: format!("No se pudo leer: {error}"),
                });
            }
            Err(other) => return Err(other),
        }
    }
    Ok(result)
}

/// Photos of an item, cover first.
pub fn list(conn: &Connection, item_id: i64) -> AppResult<Vec<PhotoDto>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT_PHOTO} WHERE item_id = ?1 ORDER BY sort_order, id"
    ))?;
    let photos = stmt
        .query_map([item_id], map_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(photos)
}

/// Sets the order of an item's photos; `ordered_ids[0]` becomes the cover.
/// The list must contain exactly the item's photos.
pub fn reorder(conn: &Connection, item_id: i64, ordered_ids: &[i64]) -> AppResult<Vec<PhotoDto>> {
    let mut current: Vec<i64> = list(conn, item_id)?.iter().map(|p| p.id).collect();
    let mut requested = ordered_ids.to_vec();
    current.sort_unstable();
    requested.sort_unstable();
    if current != requested {
        return Err(AppError::Validation(
            "El nuevo orden debe incluir todas las fotos de la pieza, una vez cada una".into(),
        ));
    }
    for (position, id) in ordered_ids.iter().enumerate() {
        conn.execute(
            "UPDATE photos SET sort_order = ?2 WHERE id = ?1",
            params![id, position as i64],
        )?;
    }
    list(conn, item_id)
}

/// Removes the stored file and thumbnail of `sha256` when no photo row references it any more.
/// Returns whether files were removed.
pub fn remove_files_if_orphan(
    conn: &Connection,
    paths: &DataPaths,
    sha256: &str,
) -> AppResult<bool> {
    let in_use: i64 = conn.query_row(
        "SELECT COUNT(*) FROM photos WHERE sha256 = ?1",
        [sha256],
        |r| r.get(0),
    )?;
    if in_use > 0 {
        return Ok(false);
    }
    let shard_dir = paths.photos.join(&sha256[..2]);
    let Ok(entries) = fs::read_dir(&shard_dir) else {
        return Ok(false);
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(sha256) {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(true)
}

/// Deletes a photo row and its files when they became orphan (T2.4).
pub fn delete(conn: &Connection, paths: &DataPaths, photo_id: i64) -> AppResult<()> {
    let sha256 = delete_row(conn, photo_id)?;
    remove_files_if_orphan(conn, paths, &sha256)?;
    Ok(())
}

/// Deletes a photo row and compacts the item's order. Returns the hash so the caller can remove
/// orphan files with [`remove_files_if_orphan`] after the transaction commits.
pub fn delete_row(conn: &Connection, photo_id: i64) -> AppResult<String> {
    let photo = conn
        .query_row(
            &format!("{SELECT_PHOTO} WHERE id = ?1"),
            [photo_id],
            map_row,
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("Foto {photo_id} no encontrada")))?;

    conn.execute("DELETE FROM photos WHERE id = ?1", [photo_id])?;
    let remaining: Vec<i64> = list(conn, photo.item_id)?.iter().map(|p| p.id).collect();
    for (position, id) in remaining.iter().enumerate() {
        conn.execute(
            "UPDATE photos SET sort_order = ?2 WHERE id = ?1",
            params![id, position as i64],
        )?;
    }
    Ok(photo.sha256)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::models::{BeerInput, ItemInput, ItemKind};
    use crate::repo::{beers, items};
    use image::{Rgb, RgbImage};

    struct Fixture {
        _dir: tempfile::TempDir,
        paths: DataPaths,
        inbox: PathBuf,
        conn: Connection,
        item: i64,
        other_item: i64,
    }

    fn fixture() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::ensure(&dir.path().join("data")).unwrap();
        let inbox = dir.path().join("inbox");
        fs::create_dir_all(&inbox).unwrap();
        let conn = open_in_memory().unwrap();
        let beer = beers::create(
            &conn,
            &BeerInput {
                name: "Mahou".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let item = items::create(&conn, beer, &ItemInput::new(ItemKind::Cap), false)
            .unwrap()
            .id;
        let other_item = items::create(&conn, beer, &ItemInput::new(ItemKind::Label), false)
            .unwrap()
            .id;
        Fixture {
            _dir: dir,
            paths,
            inbox,
            conn,
            item,
            other_item,
        }
    }

    /// Writes a solid-colour image; different colours give different hashes.
    fn image_file(dir: &Path, name: &str, color: [u8; 3], width: u32, height: u32) -> PathBuf {
        let path = dir.join(name);
        RgbImage::from_pixel(width, height, Rgb(color))
            .save(&path)
            .unwrap();
        path
    }

    fn files_under(dir: &Path) -> Vec<String> {
        let mut found = Vec::new();
        for shard in fs::read_dir(dir).unwrap().flatten() {
            for file in fs::read_dir(shard.path()).unwrap().flatten() {
                found.push(file.file_name().to_string_lossy().into_owned());
            }
        }
        found.sort();
        found
    }

    #[test]
    fn copies_file_with_sharded_hash_name_thumbnail_and_metadata() {
        let f = fixture();
        let source = image_file(&f.inbox, "chapa.png", [200, 30, 30], 1024, 768);

        let photo = add_from_path(&f.conn, &f.paths, f.item, &source).unwrap();

        assert_eq!(photo.sha256.len(), 64);
        assert_eq!(
            photo.rel_path,
            format!("photos/{}/{}.png", &photo.sha256[..2], photo.sha256)
        );
        assert_eq!(photo.mime.as_deref(), Some("image/png"));
        assert_eq!((photo.width, photo.height), (Some(1024), Some(768)));
        assert_eq!(photo.sort_order, 0);
        assert_eq!(
            fs::read(f.paths.root.join(&photo.rel_path)).unwrap(),
            fs::read(&source).unwrap()
        );
        let thumb = image::open(f.paths.root.join(photo.thumb_path.unwrap())).unwrap();
        assert_eq!((thumb.width(), thumb.height()), (512, 384));
        assert!(source.exists(), "the original file must be left untouched");
    }

    #[test]
    fn same_image_on_two_items_is_one_file_and_two_rows() {
        let f = fixture();
        let first = image_file(&f.inbox, "a.png", [10, 10, 10], 50, 50);
        let copy = f.inbox.join("copia de a.png");
        fs::copy(&first, &copy).unwrap();

        let a = add_from_path(&f.conn, &f.paths, f.item, &first).unwrap();
        let b = add_from_path(&f.conn, &f.paths, f.other_item, &copy).unwrap();

        assert_ne!(a.id, b.id);
        assert_eq!(a.sha256, b.sha256);
        let rows: i64 = f
            .conn
            .query_row("SELECT COUNT(*) FROM photos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 2);
        assert_eq!(
            files_under(&f.paths.photos).len(),
            2,
            "one image plus its thumbnail"
        );
    }

    #[test]
    fn adding_the_same_image_twice_to_one_item_returns_the_existing_photo() {
        let f = fixture();
        let source = image_file(&f.inbox, "a.png", [1, 2, 3], 20, 20);

        let first = add_from_path(&f.conn, &f.paths, f.item, &source).unwrap();
        let second = add_from_path(&f.conn, &f.paths, f.item, &source).unwrap();

        assert_eq!(first, second);
        assert_eq!(list(&f.conn, f.item).unwrap().len(), 1);
    }

    #[test]
    fn rejects_unsupported_extension_oversized_and_corrupt_files() {
        let f = fixture();
        let text = f.inbox.join("notas.txt");
        fs::write(&text, "hola").unwrap();
        let huge = f.inbox.join("enorme.jpg");
        fs::File::create(&huge)
            .unwrap()
            .set_len(25 * 1024 * 1024)
            .unwrap();
        let corrupt = f.inbox.join("rota.jpg");
        fs::write(&corrupt, b"not really a jpeg").unwrap();

        let txt_err = add_from_path(&f.conn, &f.paths, f.item, &text).unwrap_err();
        let huge_err = add_from_path(&f.conn, &f.paths, f.item, &huge).unwrap_err();
        let corrupt_err = add_from_path(&f.conn, &f.paths, f.item, &corrupt).unwrap_err();

        assert_eq!(txt_err.code(), "VALIDATION");
        assert!(txt_err.to_string().contains(".txt"));
        assert_eq!(huge_err.code(), "VALIDATION");
        assert!(huge_err.to_string().contains("20 MB"));
        assert_eq!(corrupt_err.code(), "VALIDATION");
        assert!(files_under(&f.paths.photos).is_empty());
    }

    #[test]
    fn accepts_uppercase_extension_and_every_documented_format() {
        let f = fixture();
        for (index, name) in [
            "A.JPG", "b.jpeg", "c.png", "d.webp", "e.gif", "f.bmp", "g.tiff",
        ]
        .iter()
        .enumerate()
        {
            let source = image_file(&f.inbox, name, [index as u8 * 30, 0, 0], 8, 8);
            add_from_path(&f.conn, &f.paths, f.item, &source)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        assert_eq!(list(&f.conn, f.item).unwrap().len(), 7);
    }

    #[test]
    fn add_many_keeps_good_files_and_reports_bad_ones() {
        let f = fixture();
        let good = image_file(&f.inbox, "buena.png", [0, 200, 0], 10, 10);
        let bad = f.inbox.join("mala.txt");
        fs::write(&bad, "x").unwrap();
        let missing = f.inbox.join("no-existe.png");

        let result = add_many(&f.conn, &f.paths, f.item, &[good, bad, missing]).unwrap();

        assert_eq!(result.added.len(), 1);
        assert_eq!(
            result
                .rejected
                .iter()
                .map(|r| r.file.as_str())
                .collect::<Vec<_>>(),
            vec!["mala.txt", "no-existe.png"]
        );
    }

    #[test]
    fn rejects_photo_for_missing_or_deleted_item() {
        let f = fixture();
        let source = image_file(&f.inbox, "a.png", [5, 5, 5], 8, 8);
        items::soft_delete(&f.conn, f.item).unwrap();

        assert_eq!(
            add_from_path(&f.conn, &f.paths, f.item, &source)
                .unwrap_err()
                .code(),
            "NOT_FOUND"
        );
        assert_eq!(
            add_from_path(&f.conn, &f.paths, 999, &source)
                .unwrap_err()
                .code(),
            "NOT_FOUND"
        );
    }

    #[test]
    fn photos_are_appended_and_reorder_changes_the_cover() {
        let f = fixture();
        let ids: Vec<i64> = (0..3)
            .map(|i| {
                let source = image_file(&f.inbox, &format!("{i}.png"), [i * 50, 0, 0], 8, 8);
                add_from_path(&f.conn, &f.paths, f.item, &source)
                    .unwrap()
                    .id
            })
            .collect();
        assert_eq!(
            list(&f.conn, f.item)
                .unwrap()
                .iter()
                .map(|p| p.sort_order)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );

        let reordered = reorder(&f.conn, f.item, &[ids[2], ids[0], ids[1]]).unwrap();

        assert_eq!(
            reordered.iter().map(|p| p.id).collect::<Vec<_>>(),
            vec![ids[2], ids[0], ids[1]]
        );
        assert_eq!(reordered[0].sort_order, 0);
    }

    #[test]
    fn reorder_rejects_missing_duplicate_or_foreign_ids() {
        let f = fixture();
        let a = add_from_path(
            &f.conn,
            &f.paths,
            f.item,
            &image_file(&f.inbox, "a.png", [1, 0, 0], 8, 8),
        )
        .unwrap()
        .id;
        let b = add_from_path(
            &f.conn,
            &f.paths,
            f.item,
            &image_file(&f.inbox, "b.png", [2, 0, 0], 8, 8),
        )
        .unwrap()
        .id;
        let foreign = add_from_path(
            &f.conn,
            &f.paths,
            f.other_item,
            &image_file(&f.inbox, "c.png", [3, 0, 0], 8, 8),
        )
        .unwrap()
        .id;

        for bad in [vec![a], vec![a, a], vec![a, b, foreign]] {
            assert_eq!(
                reorder(&f.conn, f.item, &bad).unwrap_err().code(),
                "VALIDATION",
                "{bad:?}"
            );
        }
        assert_eq!(
            list(&f.conn, f.item)
                .unwrap()
                .iter()
                .map(|p| p.id)
                .collect::<Vec<_>>(),
            vec![a, b]
        );
    }

    #[test]
    fn deleting_a_shared_photo_keeps_the_file_until_the_last_use() {
        let f = fixture();
        let source = image_file(&f.inbox, "a.png", [9, 9, 9], 8, 8);
        let a = add_from_path(&f.conn, &f.paths, f.item, &source).unwrap();
        let b = add_from_path(&f.conn, &f.paths, f.other_item, &source).unwrap();
        let stored = f.paths.root.join(&a.rel_path);

        delete(&f.conn, &f.paths, a.id).unwrap();
        assert!(stored.exists(), "still used by the other item");

        delete(&f.conn, &f.paths, b.id).unwrap();
        assert!(!stored.exists());
        assert!(
            files_under(&f.paths.photos).is_empty(),
            "thumbnail removed too"
        );
    }

    #[test]
    fn deleting_the_cover_promotes_the_next_photo() {
        let f = fixture();
        let a = add_from_path(
            &f.conn,
            &f.paths,
            f.item,
            &image_file(&f.inbox, "a.png", [1, 1, 0], 8, 8),
        )
        .unwrap();
        let b = add_from_path(
            &f.conn,
            &f.paths,
            f.item,
            &image_file(&f.inbox, "b.png", [2, 2, 0], 8, 8),
        )
        .unwrap();

        delete(&f.conn, &f.paths, a.id).unwrap();

        let remaining = list(&f.conn, f.item).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!((remaining[0].id, remaining[0].sort_order), (b.id, 0));
        assert_eq!(
            delete(&f.conn, &f.paths, a.id).unwrap_err().code(),
            "NOT_FOUND"
        );
    }
}

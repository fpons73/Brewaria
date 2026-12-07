//! Import of CSV/XLSX files (PRD H6, 04-API-Y-FLUJOS §3.5).
//!
//! The caller owns the transaction: [`run`] returns an error on cancellation or on any failure
//! that is not a row's fault (file, disk, database), and the caller then drops the transaction
//! so nothing is imported. Rows that fail validation are rolled back to a per-row savepoint,
//! recorded in `import_errors` and the rest of the file is kept.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};
use crate::import::collection::{self, Field};
use crate::import::csv as csv_reader;
use crate::import::mapping::{self, ConvertedRow, ItemCells, ItemField, Target};
use crate::import::xlsx::{self, Cell, Sheet};
use crate::models::{ItemInput, ItemKind};
use crate::repo::{beers, items};

/// Sample rows returned by [`preview`].
const SAMPLE_ROWS: usize = 5;
/// Rows between two progress notifications.
const PROGRESS_EVERY: usize = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportKind {
    ColnectCsv,
    ColnectXlsx,
    CollectionXlsx,
}

impl ImportKind {
    fn as_str(self) -> &'static str {
        match self {
            ImportKind::ColnectCsv => "colnect_csv",
            ImportKind::ColnectXlsx => "colnect_xlsx",
            ImportKind::CollectionXlsx => "collection_xlsx",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportMode {
    /// Adds to the catalog; items with a known Colnect code are updated.
    Merge,
    /// Sends the live catalog to the trash first, then imports.
    Replace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub file_name: String,
    pub file_size: u64,
    pub detected_kind: ImportKind,
    pub encoding: Option<String>,
    pub sheet: Option<String>,
    pub columns: Vec<String>,
    pub sample_rows: Vec<Vec<String>>,
    pub rows_total: usize,
    /// One entry per column, in column order.
    pub suggested_mapping: Vec<Option<Target>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    /// One entry per column, in column order.
    pub mapping: Vec<Option<Target>>,
    pub mode: ImportMode,
    /// Item type for rows without a mapped or recognized `kind`.
    pub default_kind: Option<ItemKind>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportIssue {
    pub row: i64,
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub import_id: i64,
    pub detected_kind: ImportKind,
    pub rows_total: i64,
    pub rows_created: i64,
    pub rows_updated: i64,
    pub rows_skipped: i64,
    pub rows_failed: i64,
    /// Beers sent to the trash by `replace` mode.
    pub beers_trashed: i64,
    pub errors: Vec<ImportIssue>,
    pub ignored_columns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub id: i64,
    pub source_file: String,
    pub kind: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub rows_total: i64,
    pub rows_created: i64,
    pub rows_updated: i64,
    pub rows_skipped: i64,
    pub rows_failed: i64,
}

/// A file read for import.
struct Source {
    kind: ImportKind,
    encoding: Option<String>,
    sheet_name: Option<String>,
    sheet: Sheet,
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase()
}

/// Reads a CSV, or the `DB` sheet of the collection workbook, or the first sheet of any other workbook.
fn load(path: &Path) -> AppResult<Source> {
    if !path.is_file() {
        return Err(AppError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("No existe el archivo {}", path.display()),
        )));
    }
    match extension(path).as_str() {
        "csv" | "txt" | "tsv" => {
            let (sheet, encoding) = csv_reader::read_csv(path)?;
            Ok(Source {
                kind: ImportKind::ColnectCsv,
                encoding: Some(encoding.label().to_owned()),
                sheet_name: None,
                sheet,
            })
        }
        "xlsx" | "xlsm" | "xls" | "ods" => {
            let is_collection = xlsx::sheet_names(path)?
                .iter()
                .any(|name| name == collection::SHEET);
            let (kind, sheet_name) = if is_collection {
                (
                    ImportKind::CollectionXlsx,
                    Some(collection::SHEET.to_owned()),
                )
            } else {
                (ImportKind::ColnectXlsx, None)
            };
            let sheet = xlsx::read_sheet(path, sheet_name.as_deref())?;
            Ok(Source {
                kind,
                encoding: None,
                sheet_name,
                sheet,
            })
        }
        other => Err(AppError::Import(format!(
            "Formato \".{other}\" no admitido: usa CSV o XLSX"
        ))),
    }
}

/// Text shown for a cell in previews and error exports.
pub fn display(cell: &Cell) -> String {
    match cell {
        Cell::Empty => String::new(),
        Cell::Text(s) | Cell::Date(s) => s.clone(),
        Cell::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{}", *n as i64),
        Cell::Number(n) => n.to_string(),
    }
}

/// Columns, sample rows and the suggested mapping of a file.
pub fn preview(path: &Path) -> AppResult<ImportPreview> {
    let source = load(path)?;
    if source.sheet.headers.iter().all(|h| h.trim().is_empty()) {
        return Err(AppError::Import("El archivo no tiene cabecera".into()));
    }
    let suggested_mapping = mapping::suggest_all(&source.sheet.headers);
    Ok(ImportPreview {
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        file_size: std::fs::metadata(path)?.len(),
        detected_kind: source.kind,
        encoding: source.encoding,
        sheet: source.sheet_name,
        sample_rows: source
            .sheet
            .rows
            .iter()
            .take(SAMPLE_ROWS)
            .map(|row| row.iter().map(display).collect())
            .collect(),
        rows_total: source.sheet.rows.len(),
        columns: source.sheet.headers,
        suggested_mapping,
    })
}

fn validate_mapping(sheet: &Sheet, mapping: &[Option<Target>]) -> AppResult<()> {
    if mapping.len() != sheet.headers.len() {
        return Err(AppError::Validation(format!(
            "El mapeo tiene {} columnas y el archivo {}",
            mapping.len(),
            sheet.headers.len()
        )));
    }
    let mut seen = Vec::new();
    for target in mapping.iter().flatten() {
        if seen.contains(target) {
            return Err(AppError::Validation(
                "Hay dos columnas asignadas al mismo campo".into(),
            ));
        }
        seen.push(*target);
    }
    let has_name = seen.contains(&Target::Beer(Field::Name))
        || seen.contains(&Target::Item(ItemField::ItemName));
    if !has_name {
        return Err(AppError::Validation(
            "Asigna la columna del nombre de la cerveza o de la pieza".into(),
        ));
    }
    Ok(())
}

fn sha256_of(path: &Path) -> AppResult<String> {
    let bytes = std::fs::read(path)?;
    Ok(Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Sends every live beer and item to the trash with one timestamp, so restoring a beer
/// brings back its items. Returns the number of beers trashed.
fn trash_catalog(conn: &Connection) -> AppResult<i64> {
    let now: String = conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |r| {
        r.get(0)
    })?;
    conn.execute(
        "UPDATE items SET deleted_at = ?1 WHERE deleted_at IS NULL",
        [&now],
    )?;
    let beers = conn.execute(
        "UPDATE beers SET deleted_at = ?1 WHERE deleted_at IS NULL",
        [&now],
    )?;
    Ok(beers as i64)
}

enum Outcome {
    Created,
    Updated,
}

/// Live beer with this name (and brewery, when the row has one), case-insensitive.
fn find_beer(conn: &Connection, name: &str, brewery: Option<&str>) -> AppResult<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT b.id FROM beers b LEFT JOIN breweries br ON br.id = b.brewery_id
              WHERE b.deleted_at IS NULL AND b.name = ?1 COLLATE NOCASE
                AND (?2 IS NULL OR br.name = ?2 COLLATE NOCASE)
              ORDER BY b.id LIMIT 1",
            params![name.trim(), brewery.map(str::trim)],
            |row| row.get(0),
        )
        .optional()?)
}

/// Overlays the values present in the file on an existing item; absent cells keep their value.
fn overlay(existing: &crate::models::ItemDto, cells: ItemCells, kind: ItemKind) -> ItemInput {
    ItemInput {
        kind,
        name: cells.name.or_else(|| existing.name.clone()),
        colnect_code: cells.colnect_code.or_else(|| existing.colnect_code.clone()),
        year: cells.year.or(existing.year),
        quantity: cells.quantity.or(Some(existing.quantity)),
        condition: cells.condition.or(existing.condition),
        estimated_value: cells.estimated_value.or(existing.estimated_value),
        paid_price: cells.paid_price.or(existing.paid_price),
        acquired_on: cells.acquired_on.or_else(|| existing.acquired_on.clone()),
        rating: cells.rating.or(existing.rating),
        size_mm: cells.size_mm.or(existing.size_mm),
        shape: cells.shape.or_else(|| existing.shape.clone()),
        material: cells.material.or_else(|| existing.material.clone()),
        notes: cells.notes.or_else(|| existing.notes.clone()),
    }
}

/// Imports one row. Collection rows always create a beer (the real file repeats names on
/// purpose); item rows update the live item with the same type and Colnect code, or create
/// the item under the beer with the same name, creating the beer when needed.
fn import_row(
    conn: &Connection,
    row: ConvertedRow,
    items_mode: bool,
    default_kind: Option<ItemKind>,
) -> AppResult<Outcome> {
    let ConvertedRow { mut beer, item, .. } = row;
    if !items_mode {
        beers::create(conn, &beer)?;
        return Ok(Outcome::Created);
    }

    let kind = item.kind.or(default_kind).ok_or_else(|| {
        AppError::Validation(
            "Sin tipo de pieza: asigna la columna Tipo o un tipo por defecto".into(),
        )
    })?;
    if let Some(code) = &item.colnect_code {
        let existing: Option<i64> = conn
            .query_row(
                "SELECT id FROM items WHERE kind = ?1 AND colnect_code = ?2 AND deleted_at IS NULL
                  ORDER BY id LIMIT 1",
                params![kind.as_str(), code],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(id) = existing
            && let Some(current) = items::get(conn, id)?
        {
            items::update(conn, id, &overlay(&current, item, kind))?;
            return Ok(Outcome::Updated);
        }
    }

    if beer.name.trim().is_empty() {
        beer.name = item.name.clone().unwrap_or_default();
    }
    let beer_id = match find_beer(conn, &beer.name, beer.brewery_name.as_deref())? {
        Some(id) => id,
        None => beers::create(conn, &beer)?,
    };
    items::create(conn, beer_id, &item.into_input(kind), true)?;
    Ok(Outcome::Created)
}

fn record_issue(
    conn: &Connection,
    import_id: i64,
    issue: &ImportIssue,
    raw: &[Cell],
) -> AppResult<()> {
    let raw_json =
        serde_json::to_string(&raw.iter().map(display).collect::<Vec<_>>()).unwrap_or_default();
    conn.execute(
        "INSERT INTO import_errors (import_id, row_number, severity, message, raw_row_json)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            import_id,
            issue.row,
            match issue.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            },
            issue.message,
            raw_json
        ],
    )?;
    Ok(())
}

/// Runs an import inside the caller's transaction. `progress(done, total)` is called every
/// few rows; setting `cancel` aborts with [`AppError::Cancelled`].
pub fn run(
    conn: &Connection,
    path: &Path,
    options: &ImportOptions,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(usize, usize),
) -> AppResult<ImportReport> {
    let source = load(path)?;
    let sheet = &source.sheet;
    validate_mapping(sheet, &options.mapping)?;
    let items_mode = mapping::has_item_targets(&options.mapping) || options.default_kind.is_some();

    let source_file = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    conn.execute(
        "INSERT INTO imports (source_file, source_sha256, kind, mapping_json) VALUES (?1, ?2, ?3, ?4)",
        params![
            source_file,
            sha256_of(path)?,
            source.kind.as_str(),
            serde_json::to_string(&options.mapping).unwrap_or_default()
        ],
    )?;
    let import_id = conn.last_insert_rowid();

    let beers_trashed = match options.mode {
        ImportMode::Replace => trash_catalog(conn)?,
        ImportMode::Merge => 0,
    };

    let rows: Vec<ConvertedRow> = sheet
        .rows
        .iter()
        .map(|row| mapping::convert_row(&options.mapping, row))
        .collect();

    // PRD edge case 4: with a repeated Colnect code the last row wins.
    let mut last_row_of_code: HashMap<(Option<ItemKind>, String), usize> = HashMap::new();
    if items_mode {
        for (index, row) in rows.iter().enumerate() {
            if let Some(code) = &row.item.colnect_code {
                let kind = row.item.kind.or(options.default_kind);
                last_row_of_code.insert((kind, code.clone()), index);
            }
        }
    }

    let total = rows.len();
    let mut report = ImportReport {
        import_id,
        detected_kind: source.kind,
        rows_total: total as i64,
        rows_created: 0,
        rows_updated: 0,
        rows_skipped: 0,
        rows_failed: 0,
        beers_trashed,
        errors: Vec::new(),
        ignored_columns: sheet
            .headers
            .iter()
            .zip(&options.mapping)
            .filter(|(header, target)| target.is_none() && !header.trim().is_empty())
            .map(|(header, _)| header.clone())
            .collect(),
    };

    for (index, row) in rows.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Cancelled);
        }
        if index % PROGRESS_EVERY == 0 {
            progress(index, total);
        }
        let row_number = sheet.row_numbers[index] as i64;
        let raw = &sheet.rows[index];
        let mut issues: Vec<ImportIssue> = row
            .warnings
            .iter()
            .map(|message| ImportIssue {
                row: row_number,
                severity: Severity::Warning,
                message: message.clone(),
            })
            .collect();

        let superseded_by = row.item.colnect_code.as_ref().and_then(|code| {
            let kind = row.item.kind.or(options.default_kind);
            last_row_of_code
                .get(&(kind, code.clone()))
                .filter(|last| **last != index)
                .map(|last| (code.clone(), sheet.row_numbers[*last]))
        });

        if let Some((code, last_row)) = superseded_by {
            report.rows_skipped += 1;
            issues = vec![ImportIssue {
                row: row_number,
                severity: Severity::Warning,
                message: format!("Código Colnect {code} repetido: se usa la fila {last_row}"),
            }];
        } else if row.beer.name.trim().is_empty() && row.item.name.is_none() {
            report.rows_failed += 1;
            issues.push(ImportIssue {
                row: row_number,
                severity: Severity::Error,
                message: "Fila sin nombre".into(),
            });
        } else {
            conn.execute_batch("SAVEPOINT import_row")?;
            match import_row(conn, row, items_mode, options.default_kind) {
                Ok(outcome) => {
                    conn.execute_batch("RELEASE import_row")?;
                    match outcome {
                        Outcome::Created => report.rows_created += 1,
                        Outcome::Updated => report.rows_updated += 1,
                    }
                }
                Err(
                    error @ (AppError::Validation(_)
                    | AppError::NotFound(_)
                    | AppError::Conflict(_)),
                ) => {
                    conn.execute_batch("ROLLBACK TO import_row; RELEASE import_row")?;
                    report.rows_failed += 1;
                    issues.push(ImportIssue {
                        row: row_number,
                        severity: Severity::Error,
                        message: error.to_string(),
                    });
                }
                Err(other) => return Err(other),
            }
        }

        for issue in issues {
            record_issue(conn, import_id, &issue, raw)?;
            report.errors.push(issue);
        }
    }
    progress(total, total);

    conn.execute(
        "UPDATE imports SET finished_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
            rows_total = ?2, rows_created = ?3, rows_updated = ?4, rows_skipped = ?5, rows_failed = ?6
          WHERE id = ?1",
        params![
            import_id,
            report.rows_total,
            report.rows_created,
            report.rows_updated,
            report.rows_skipped,
            report.rows_failed
        ],
    )?;
    Ok(report)
}

/// Most recent imports first.
pub fn list(conn: &Connection) -> AppResult<Vec<ImportSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, source_file, kind, started_at, finished_at, rows_total, rows_created,
                rows_updated, rows_skipped, rows_failed
           FROM imports ORDER BY id DESC LIMIT 100",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(ImportSummary {
                id: row.get(0)?,
                source_file: row.get(1)?,
                kind: row.get(2)?,
                started_at: row.get(3)?,
                finished_at: row.get(4)?,
                rows_total: row.get(5)?,
                rows_created: row.get(6)?,
                rows_updated: row.get(7)?,
                rows_skipped: row.get(8)?,
                rows_failed: row.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Errors and warnings of an import, as `(issue, raw row)`, in row order.
pub fn issues(conn: &Connection, import_id: i64) -> AppResult<Vec<(ImportIssue, Vec<String>)>> {
    let mut stmt = conn.prepare(
        "SELECT row_number, severity, message, raw_row_json FROM import_errors
          WHERE import_id = ?1 ORDER BY row_number, id",
    )?;
    let rows = stmt
        .query_map([import_id], |row| {
            let severity: String = row.get(1)?;
            let raw: Option<String> = row.get(3)?;
            Ok((
                ImportIssue {
                    row: row.get(0)?,
                    severity: if severity == "error" {
                        Severity::Error
                    } else {
                        Severity::Warning
                    },
                    message: row.get(2)?,
                },
                raw.and_then(|json| serde_json::from_str(&json).ok())
                    .unwrap_or_default(),
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::path::PathBuf;

    use super::*;
    use crate::db::open_in_memory;

    fn write(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.path().join(name);
        std::fs::File::create(&path)
            .unwrap()
            .write_all(bytes)
            .unwrap();
        path
    }

    fn count(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |row| row.get(0)).unwrap()
    }

    fn options(path: &Path, mode: ImportMode, default_kind: Option<ItemKind>) -> ImportOptions {
        ImportOptions {
            mapping: preview(path).unwrap().suggested_mapping,
            mode,
            default_kind,
        }
    }

    const COLLECTION_CSV: &str = "\u{feff}Nombre;Cervecera;Pais;Formato;ABV;Nota RT;Extra\n\
        Alhambra Reserva 1925;Alhambra;España - Granada;Botella;6,4;3,8;x\n\
        ;Mahou;España;Lata;5;;\n\
        Duvel;Duvel Moortgat;Bélgica;Botella;8,5;377;\n\
        ;;;;;;y\n\
        Orval;Orval;Bélgica;Botella;6,2;4,1;\n\
        ;Estrella Galicia;España;Botella;;;\n";

    #[test]
    fn preview_returns_columns_samples_and_suggested_mapping() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "coleccion.csv", COLLECTION_CSV.as_bytes());

        let preview = preview(&path).unwrap();

        assert_eq!(preview.file_name, "coleccion.csv");
        assert_eq!(preview.file_size, COLLECTION_CSV.len() as u64);
        assert_eq!(preview.detected_kind, ImportKind::ColnectCsv);
        assert_eq!(preview.encoding.as_deref(), Some("UTF-8 (BOM)"));
        assert_eq!(preview.columns.len(), 7);
        assert_eq!(preview.sample_rows.len(), 5);
        assert_eq!(preview.sample_rows[0][4], "6,4");
        assert_eq!(preview.rows_total, 6);
        assert_eq!(
            preview.suggested_mapping[0],
            Some(Target::Beer(Field::Name))
        );
        assert_eq!(preview.suggested_mapping[6], None);
    }

    #[test]
    fn csv_with_three_invalid_rows_reports_three_errors_with_row_numbers() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "coleccion.csv", COLLECTION_CSV.as_bytes());
        let mut conn = open_in_memory().unwrap();
        let tx = conn.transaction().unwrap();

        let report = run(
            &tx,
            &path,
            &options(&path, ImportMode::Merge, None),
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        tx.commit().unwrap();

        let errors: Vec<(i64, &str)> = report
            .errors
            .iter()
            .filter(|e| e.severity == Severity::Error)
            .map(|e| (e.row, e.message.as_str()))
            .collect();
        assert_eq!(
            errors,
            vec![
                (3, "Fila sin nombre"),
                (5, "Fila sin nombre"),
                (7, "Fila sin nombre")
            ]
        );
        assert_eq!(
            (report.rows_total, report.rows_created, report.rows_failed),
            (6, 3, 3)
        );
        assert_eq!(report.ignored_columns, vec!["Extra"]);
        assert!(
            report.errors.iter().any(|e| e.row == 4
                && e.severity == Severity::Warning
                && e.message.contains("377"))
        );
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM beers"), 3);
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM import_errors WHERE severity = 'error'"
            ),
            3
        );
        assert_eq!(
            count(
                &conn,
                "SELECT rows_failed FROM imports WHERE finished_at IS NOT NULL"
            ),
            3
        );
        let (issue, raw) = issues(&conn, report.import_id).unwrap().remove(0);
        assert_eq!(issue.row, 3);
        assert_eq!(raw[1], "Mahou");
    }

    #[test]
    fn cancelling_midway_leaves_the_database_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let mut csv = String::from("Nombre;Cervecera\n");
        for i in 0..100 {
            csv.push_str(&format!("Cerveza {i};Cervecera {i}\n"));
        }
        let path = write(&dir, "grande.csv", csv.as_bytes());
        let mut conn = open_in_memory().unwrap();
        let cancel = AtomicBool::new(false);

        let tx = conn.transaction().unwrap();
        let result = run(
            &tx,
            &path,
            &options(&path, ImportMode::Merge, None),
            &cancel,
            &mut |done, _| {
                if done >= 50 {
                    cancel.store(true, Ordering::Relaxed);
                }
            },
        );
        drop(tx);

        assert!(matches!(result, Err(AppError::Cancelled)));
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM beers"), 0);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM imports"), 0);
    }

    const COLNECT_CSV: &str = "Colnect,Name,Brewery,Country,Year,Qty,Condition\n\
        ES-CAP-0001,Mahou Clásica,Mahou,España,1998,2,Excelente\n\
        ES-CAP-0002,Mahou Clásica,Mahou,España,2005,1,\n\
        ES-CAP-0001,Mahou Clásica,Mahou,España,1998,3,Buena\n";

    #[test]
    fn colnect_csv_creates_items_with_code_and_quantity() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "colnect.csv", COLNECT_CSV.as_bytes());
        let mut conn = open_in_memory().unwrap();

        let tx = conn.transaction().unwrap();
        let report = run(
            &tx,
            &path,
            &options(&path, ImportMode::Merge, Some(ItemKind::Cap)),
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        tx.commit().unwrap();

        assert_eq!((report.rows_created, report.rows_skipped), (2, 1));
        assert!(
            report.errors.iter().any(|e| e.row == 2
                && e.message == "Código Colnect ES-CAP-0001 repetido: se usa la fila 4")
        );
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM beers"), 1);
        let (quantity, condition, year): (i64, String, i64) = conn
            .query_row(
                "SELECT quantity, condition, year FROM items WHERE colnect_code = 'ES-CAP-0001'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!((quantity, condition.as_str(), year), (3, "good", 1998));
    }

    #[test]
    fn reimporting_colnect_updates_items_by_code() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "colnect.csv", COLNECT_CSV.as_bytes());
        let mut conn = open_in_memory().unwrap();
        for _ in 0..2 {
            let tx = conn.transaction().unwrap();
            let report = run(
                &tx,
                &path,
                &options(&path, ImportMode::Merge, Some(ItemKind::Cap)),
                &AtomicBool::new(false),
                &mut |_, _| {},
            )
            .unwrap();
            tx.commit().unwrap();
            assert_eq!(report.rows_created + report.rows_updated, 2);
        }

        assert_eq!(count(&conn, "SELECT COUNT(*) FROM items"), 2);
        assert_eq!(count(&conn, "SELECT SUM(quantity) FROM items"), 4);
        assert_eq!(
            count(&conn, "SELECT rows_updated FROM imports WHERE id = 2"),
            2
        );
    }

    #[test]
    fn item_rows_without_a_kind_fail() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "colnect.csv", COLNECT_CSV.as_bytes());
        let mut conn = open_in_memory().unwrap();
        let tx = conn.transaction().unwrap();

        let report = run(
            &tx,
            &path,
            &options(&path, ImportMode::Merge, None),
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();

        assert_eq!(report.rows_failed, 2);
        assert_eq!(count(&tx, "SELECT COUNT(*) FROM items"), 0);
        assert_eq!(count(&tx, "SELECT COUNT(*) FROM beers"), 0);
    }

    #[test]
    fn replace_mode_sends_the_live_catalog_to_the_trash() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "colnect.csv", COLNECT_CSV.as_bytes());
        let mut conn = open_in_memory().unwrap();
        let old = beers::create(
            &conn,
            &crate::models::BeerInput {
                name: "Antigua".into(),
                ..Default::default()
            },
        )
        .unwrap();
        items::create(&conn, old, &ItemInput::new(ItemKind::Label), false).unwrap();

        let tx = conn.transaction().unwrap();
        let report = run(
            &tx,
            &path,
            &options(&path, ImportMode::Replace, Some(ItemKind::Cap)),
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        tx.commit().unwrap();

        assert_eq!(report.beers_trashed, 1);
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM beers WHERE deleted_at IS NOT NULL"
            ),
            1
        );
        assert_eq!(
            count(&conn, "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL"),
            2
        );
        beers::restore(&conn, old).unwrap();
        assert_eq!(
            count(&conn, "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL"),
            3
        );
    }

    #[test]
    fn rejects_a_mapping_without_name_or_with_the_wrong_width() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "c.csv", b"Nombre;Cervecera\nA;B\n");
        let conn = open_in_memory().unwrap();
        let run_with = |mapping: Vec<Option<Target>>| {
            run(
                &conn,
                &path,
                &ImportOptions {
                    mapping,
                    mode: ImportMode::Merge,
                    default_kind: None,
                },
                &AtomicBool::new(false),
                &mut |_, _| {},
            )
        };

        assert!(matches!(
            run_with(vec![None, Some(Target::Beer(Field::Brewery))]),
            Err(AppError::Validation(m)) if m.contains("nombre")
        ));
        assert!(matches!(
            run_with(vec![Some(Target::Beer(Field::Name))]),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn unsupported_extension_is_an_import_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(&dir, "c.json", b"{}");
        assert!(matches!(preview(&path), Err(AppError::Import(_))));
    }
}

//! Catalog export (PRD H7, edge case 8): CSV in UTF-8 with BOM and `;` for Spanish Excel, or
//! XLSX with the beers in a `DB` sheet and the items in `Piezas`. Beer columns use the headers
//! of the collection workbook, so an export can be imported again.

use std::path::Path;

use rusqlite::Connection;
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook, Worksheet};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::import::collection::{Field, SHEET};
use crate::import::mapping::{self, ITEM_FIELDS, ItemField};
use crate::models::{BeerDto, BeerFilter, BeerFormat, ItemDto};
use crate::repo::{beers, items};
use crate::services::import::ImportIssue;

pub const ITEMS_SHEET: &str = "Piezas";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Csv,
    Xlsx,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Csv => "csv",
            ExportFormat::Xlsx => "xlsx",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub path: String,
    /// Beers written.
    pub rows: usize,
    /// Items written (XLSX only).
    pub items: usize,
}

/// A value of an export cell.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Empty,
    Text(String),
    Number(f64),
    /// Percent stored as a fraction in XLSX (the collection workbook format).
    Percent(f64),
    /// `YYYY-MM-DD`.
    Date(String),
}

fn text(value: &Option<String>) -> Value {
    value.clone().map_or(Value::Empty, Value::Text)
}

fn number(value: Option<f64>) -> Value {
    value.map_or(Value::Empty, Value::Number)
}

fn date(value: &Option<String>) -> Value {
    value.clone().map_or(Value::Empty, Value::Date)
}

fn format_label(format: BeerFormat) -> &'static str {
    match format {
        BeerFormat::Bottle => "Botella",
        BeerFormat::Can => "Lata",
        BeerFormat::Tap => "Grifo",
        BeerFormat::Other => "Otro",
    }
}

fn beer_value(beer: &BeerDto, field: Field) -> Value {
    match field {
        Field::Name => Value::Text(beer.name.clone()),
        Field::Fermentation => text(&beer.fermentation),
        Field::BjcpStyle => text(&beer.bjcp_style),
        Field::Family => text(&beer.family),
        Field::StyleOrigin => text(&beer.style_origin),
        Field::LabelStyle => text(&beer.label_style),
        Field::Abv => beer.abv.map_or(Value::Empty, Value::Percent),
        Field::Ibu => number(beer.ibu),
        Field::Smr => number(beer.smr),
        Field::City => text(&beer.city),
        Field::Country => match (&beer.country, &beer.region) {
            (Some(country), Some(region)) => Value::Text(format!("{country} - {region}")),
            (country, _) => text(country),
        },
        Field::Brewery => text(&beer.brewery),
        Field::Collaboration => text(&beer.collaboration),
        Field::Format => beer
            .format
            .map_or(Value::Empty, |f| Value::Text(format_label(f).into())),
        Field::Volume => number(beer.volume_ml.map(|v| v as f64)),
        Field::Glassware => text(&beer.glassware),
        Field::Price => number(beer.price),
        Field::BestBefore => date(&beer.best_before),
        Field::DrankAt => date(&beer.drank_at),
        Field::RatingRt => number(beer.rating_rt),
        Field::RatingUt => number(beer.rating_ut),
        Field::RatingBa => number(beer.rating_ba),
        Field::RatingAvg => number(beer.rating_avg),
        Field::RatingMine => number(beer.rating_mine),
        Field::RatingStyle => number(beer.rating_style),
    }
}

fn item_value(item: &ItemDto, field: ItemField) -> Value {
    match field {
        ItemField::Kind => Value::Text(mapping::kind_label(item.kind).into()),
        ItemField::ColnectCode => text(&item.colnect_code),
        ItemField::ItemName => text(&item.name),
        ItemField::Year => number(item.year.map(|v| v as f64)),
        ItemField::Quantity => Value::Number(item.quantity as f64),
        ItemField::Condition => item.condition.map_or(Value::Empty, |c| {
            Value::Text(mapping::condition_label(c).into())
        }),
        ItemField::EstimatedValue => number(item.estimated_value),
        ItemField::PaidPrice => number(item.paid_price),
        ItemField::AcquiredOn => date(&item.acquired_on),
        ItemField::ItemRating => number(item.rating.map(|v| v as f64)),
        ItemField::SizeMm => number(item.size_mm),
        ItemField::Shape => text(&item.shape),
        ItemField::Material => text(&item.material),
        ItemField::Notes => text(&item.notes),
    }
}

/// Every live beer matching the filter (deleted beers are never exported).
fn all_beers(conn: &Connection, filter: &BeerFilter) -> AppResult<Vec<BeerDto>> {
    let filter = BeerFilter {
        include_deleted: false,
        ..filter.clone()
    };
    let mut beers = Vec::new();
    let mut page = 1;
    loop {
        let batch = beers::list(conn, &filter, page, 500)?;
        let done =
            batch.items.is_empty() || (beers.len() + batch.items.len()) as i64 >= batch.total;
        beers.extend(batch.items);
        if done {
            return Ok(beers);
        }
        page += 1;
    }
}

/// Spanish decimal notation without trailing zeros: `6.40` → `6,4`.
fn decimal(value: f64) -> String {
    let rounded = (value * 10_000.0).round() / 10_000.0;
    let mut text = format!("{rounded}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    text.replace('.', ",")
}

fn csv_text(value: &Value) -> String {
    match value {
        Value::Empty => String::new(),
        Value::Text(s) | Value::Date(s) => s.clone(),
        Value::Number(n) | Value::Percent(n) => decimal(*n),
    }
}

fn csv_writer(path: &Path) -> AppResult<csv::Writer<std::fs::File>> {
    use std::io::Write;
    let mut file = std::fs::File::create(path)?;
    file.write_all("\u{feff}".as_bytes())?;
    Ok(csv::WriterBuilder::new().delimiter(b';').from_writer(file))
}

fn csv_error(error: csv::Error) -> AppError {
    AppError::Io(std::io::Error::other(error.to_string()))
}

fn write_csv(path: &Path, beers: &[BeerDto]) -> AppResult<()> {
    let mut writer = csv_writer(path)?;
    writer
        .write_record(Field::ALL.map(Field::header))
        .map_err(csv_error)?;
    for beer in beers {
        writer
            .write_record(Field::ALL.map(|f| csv_text(&beer_value(beer, f))))
            .map_err(csv_error)?;
    }
    writer.flush()?;
    Ok(())
}

fn xlsx_error(error: rust_xlsxwriter::XlsxError) -> AppError {
    AppError::Io(std::io::Error::other(error.to_string()))
}

struct Formats {
    header: Format,
    percent: Format,
    date: Format,
}

fn write_cell(
    sheet: &mut Worksheet,
    row: u32,
    col: u16,
    value: &Value,
    formats: &Formats,
) -> AppResult<()> {
    match value {
        Value::Empty => {}
        Value::Text(s) => {
            sheet.write_string(row, col, s).map_err(xlsx_error)?;
        }
        Value::Number(n) => {
            sheet.write_number(row, col, *n).map_err(xlsx_error)?;
        }
        Value::Percent(n) => {
            sheet
                .write_number_with_format(row, col, n / 100.0, &formats.percent)
                .map_err(xlsx_error)?;
        }
        Value::Date(s) => match ExcelDateTime::parse_from_str(s) {
            Ok(date) => {
                sheet
                    .write_datetime_with_format(row, col, &date, &formats.date)
                    .map_err(xlsx_error)?;
            }
            Err(_) => {
                sheet.write_string(row, col, s).map_err(xlsx_error)?;
            }
        },
    }
    Ok(())
}

fn write_xlsx(conn: &Connection, path: &Path, beers: &[BeerDto]) -> AppResult<usize> {
    let formats = Formats {
        header: Format::new().set_bold(),
        percent: Format::new().set_num_format("0.0%"),
        date: Format::new().set_num_format("dd/mm/yyyy"),
    };
    let mut workbook = Workbook::new();

    let sheet = workbook.add_worksheet();
    sheet.set_name(SHEET).map_err(xlsx_error)?;
    for (col, field) in Field::ALL.iter().enumerate() {
        sheet
            .write_string_with_format(0, col as u16, field.header(), &formats.header)
            .map_err(xlsx_error)?;
    }
    for (index, beer) in beers.iter().enumerate() {
        for (col, field) in Field::ALL.iter().enumerate() {
            write_cell(
                sheet,
                index as u32 + 1,
                col as u16,
                &beer_value(beer, *field),
                &formats,
            )?;
        }
    }
    sheet.set_freeze_panes(1, 0).map_err(xlsx_error)?;

    let sheet = workbook.add_worksheet();
    sheet.set_name(ITEMS_SHEET).map_err(xlsx_error)?;
    let headers = ["Cerveza", "Cervecera"]
        .into_iter()
        .chain(ITEM_FIELDS.iter().map(|f| f.header()));
    for (col, header) in headers.enumerate() {
        sheet
            .write_string_with_format(0, col as u16, header, &formats.header)
            .map_err(xlsx_error)?;
    }
    let mut row = 1;
    for beer in beers {
        for item in items::list_by_beer(conn, beer.id)? {
            let leading = [Value::Text(beer.name.clone()), text(&beer.brewery)];
            let values = leading
                .into_iter()
                .chain(ITEM_FIELDS.iter().map(|f| item_value(&item, *f)));
            for (col, value) in values.enumerate() {
                write_cell(sheet, row, col as u16, &value, &formats)?;
            }
            row += 1;
        }
    }
    sheet.set_freeze_panes(1, 0).map_err(xlsx_error)?;

    workbook.save(path).map_err(xlsx_error)?;
    Ok(row as usize - 1)
}

/// Writes the live catalog (optionally filtered) to `path`.
pub fn export_catalog(
    conn: &Connection,
    format: ExportFormat,
    filter: &BeerFilter,
    path: &Path,
) -> AppResult<ExportResult> {
    let beers = all_beers(conn, filter)?;
    let items = match format {
        ExportFormat::Csv => {
            write_csv(path, &beers)?;
            0
        }
        ExportFormat::Xlsx => write_xlsx(conn, path, &beers)?,
    };
    Ok(ExportResult {
        path: path.display().to_string(),
        rows: beers.len(),
        items,
    })
}

/// Writes the errors and warnings of an import as CSV (UTF-8 with BOM, `;`).
pub fn export_issues(path: &Path, issues: &[(ImportIssue, Vec<String>)]) -> AppResult<usize> {
    let mut writer = csv_writer(path)?;
    writer
        .write_record(["Fila", "Tipo", "Mensaje", "Datos de la fila"])
        .map_err(csv_error)?;
    for (issue, raw) in issues {
        let severity = match issue.severity {
            crate::services::import::Severity::Error => "Error",
            crate::services::import::Severity::Warning => "Aviso",
        };
        writer
            .write_record([
                issue.row.to_string(),
                severity.to_owned(),
                issue.message.clone(),
                raw.join(" | "),
            ])
            .map_err(csv_error)?;
    }
    writer.flush()?;
    Ok(issues.len())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use super::*;
    use crate::db::open_in_memory;
    use crate::models::{BeerInput, Condition, ItemInput, ItemKind};
    use crate::services::import::{self, ImportMode, ImportOptions};

    fn sample_catalog(conn: &Connection) {
        let id = beers::create(
            conn,
            &BeerInput {
                name: "Alhambra Reserva 1925".into(),
                brewery_name: Some("Alhambra".into()),
                country_name: Some("España".into()),
                region: Some("Granada".into()),
                city: Some("Granada".into()),
                family: Some("Lager".into()),
                abv: Some(6.4),
                ibu: Some(28.0),
                format: Some(BeerFormat::Bottle),
                volume_ml: Some(330),
                price: Some(1.25),
                best_before: Some("2026-05-01".into()),
                drank_at: Some("2024-03-05".into()),
                rating_rt: Some(3.79),
                rating_mine: Some(4.5),
                ..Default::default()
            },
        )
        .unwrap();
        let mut cap = ItemInput::new(ItemKind::Cap);
        cap.colnect_code = Some("ES-CAP-0001".into());
        cap.quantity = Some(2);
        cap.condition = Some(Condition::Excellent);
        items::create(conn, id, &cap, false).unwrap();
        beers::create(
            conn,
            &BeerInput {
                name: "Ñandú \"Pale\"; Ale".into(),
                brewery_name: Some("Cervecería Ñ".into()),
                country_name: Some("Bélgica".into()),
                format: Some(BeerFormat::Can),
                ..Default::default()
            },
        )
        .unwrap();
        let gone = beers::create(
            conn,
            &BeerInput {
                name: "Borrada".into(),
                ..Default::default()
            },
        )
        .unwrap();
        beers::soft_delete(conn, gone).unwrap();
    }

    /// Fields that must survive an export → import round trip.
    fn comparable(conn: &Connection) -> Vec<BeerDto> {
        all_beers(conn, &BeerFilter::default())
            .unwrap()
            .into_iter()
            .map(|b| BeerDto {
                id: 0,
                brewery_id: None,
                country_id: None,
                item_count: 0,
                cover_thumb: None,
                created_at: String::new(),
                updated_at: String::new(),
                ..b
            })
            .collect()
    }

    fn reimport(path: &Path) -> Connection {
        let mut conn = open_in_memory().unwrap();
        let preview = import::preview(path).unwrap();
        let tx = conn.transaction().unwrap();
        let report = import::run(
            &tx,
            path,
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
        assert_eq!(report.rows_failed, 0, "{:?}", report.errors);
        conn
    }

    #[test]
    fn csv_export_has_bom_semicolons_and_spanish_decimals() {
        let conn = open_in_memory().unwrap();
        sample_catalog(&conn);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalogo.csv");

        let result =
            export_catalog(&conn, ExportFormat::Csv, &BeerFilter::default(), &path).unwrap();

        assert_eq!(result.rows, 2);
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"\xEF\xBB\xBF"));
        let text = String::from_utf8(bytes).unwrap();
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        assert!(
            lines
                .next()
                .unwrap()
                .starts_with("Nombre;Fermentación;Estilo BJCP")
        );
        let first = lines.next().unwrap();
        assert!(first.contains(";6,4;28;"), "{first}");
        assert!(first.contains("España - Granada"));
        assert!(first.contains(";Botella;330;;1,25;2026-05-01;2024-03-05;3,79;"));
        assert!(text.contains("\"Ñandú \"\"Pale\"\"; Ale\""));
        assert!(!text.contains("Borrada"));
    }

    #[test]
    fn csv_round_trip_keeps_every_beer_field() {
        let conn = open_in_memory().unwrap();
        sample_catalog(&conn);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalogo.csv");
        export_catalog(&conn, ExportFormat::Csv, &BeerFilter::default(), &path).unwrap();

        let copy = reimport(&path);

        assert_eq!(comparable(&copy), comparable(&conn));
    }

    #[test]
    fn xlsx_round_trip_keeps_beers_and_lists_items() {
        let conn = open_in_memory().unwrap();
        sample_catalog(&conn);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalogo.xlsx");

        let result =
            export_catalog(&conn, ExportFormat::Xlsx, &BeerFilter::default(), &path).unwrap();

        assert_eq!((result.rows, result.items), (2, 1));
        let copy = reimport(&path);
        assert_eq!(comparable(&copy), comparable(&conn));
        let items = crate::import::xlsx::read_sheet(&path, Some(ITEMS_SHEET)).unwrap();
        assert_eq!(items.headers[3], "Código Colnect");
        let row: Vec<String> = items.rows[0].iter().map(import::display).collect();
        assert_eq!(
            row[..7],
            [
                "Alhambra Reserva 1925",
                "Alhambra",
                "Chapa",
                "ES-CAP-0001",
                "",
                "",
                "2"
            ]
        );
        assert_eq!(row[7], "Excelente");
    }

    #[test]
    fn export_respects_the_filter() {
        let conn = open_in_memory().unwrap();
        sample_catalog(&conn);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("latas.csv");
        let filter = BeerFilter {
            format: Some(BeerFormat::Can),
            ..Default::default()
        };

        let result = export_catalog(&conn, ExportFormat::Csv, &filter, &path).unwrap();

        assert_eq!(result.rows, 1);
    }

    #[test]
    fn decimals_use_a_comma_without_trailing_zeros() {
        assert_eq!(decimal(6.40), "6,4");
        assert_eq!(decimal(330.0), "330");
        assert_eq!(decimal(0.125), "0,125");
    }
}

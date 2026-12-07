//! Maps rows of the user's collection workbook (`Docs/2. Colección.xlsx`, sheet `DB`) to
//! [`BeerInput`] (03-MODELO-DATOS §2.3).
//!
//! Data rules decided while profiling the real file:
//! - `Pais` mixes country and region ("España - Madrid"): split on " - " into country + region.
//! - Known country typos are fixed through [`COUNTRY_ALIASES`].
//! - Numeric `ABV` cells are fractions (Excel percent format) and are stored as percent;
//!   `ABV` typed as text is already a percent.
//! - Values that cannot be converted are dropped with a warning; the row is still imported.

use crate::import::xlsx::Cell;
use crate::models::{BeerFormat, BeerInput};

pub const SHEET: &str = "DB";

/// Country names corrected on import (typo → canonical).
const COUNTRY_ALIASES: &[(&str, &str)] = &[("Inglarerra", "Inglaterra")];

/// Beer field a column can be mapped to. The serialized key is what the import wizard sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Field {
    Name,
    Fermentation,
    BjcpStyle,
    Family,
    StyleOrigin,
    LabelStyle,
    Abv,
    Ibu,
    Smr,
    City,
    Country,
    Brewery,
    Collaboration,
    Format,
    Volume,
    Glassware,
    Price,
    BestBefore,
    DrankAt,
    RatingRt,
    RatingUt,
    RatingBa,
    RatingAvg,
    RatingMine,
    RatingStyle,
}

impl Field {
    /// Every field in the column order of the collection workbook (also the export order).
    pub const ALL: [Field; 25] = [
        Field::Name,
        Field::Fermentation,
        Field::BjcpStyle,
        Field::Family,
        Field::StyleOrigin,
        Field::LabelStyle,
        Field::Abv,
        Field::Ibu,
        Field::Smr,
        Field::City,
        Field::Country,
        Field::Brewery,
        Field::Collaboration,
        Field::Format,
        Field::Volume,
        Field::Glassware,
        Field::Price,
        Field::BestBefore,
        Field::DrankAt,
        Field::RatingRt,
        Field::RatingUt,
        Field::RatingBa,
        Field::RatingAvg,
        Field::RatingMine,
        Field::RatingStyle,
    ];

    /// Header used in the collection workbook and in exports.
    pub fn header(self) -> &'static str {
        match self {
            Field::Name => "Nombre",
            Field::Fermentation => "Fermentación",
            Field::BjcpStyle => "Estilo BJCP",
            Field::Family => "Familia",
            Field::StyleOrigin => "Origen",
            Field::LabelStyle => "Estilo Etiqueta",
            Field::Abv => "ABV",
            Field::Ibu => "IBU",
            Field::Smr => "SMR",
            Field::City => "Ciudad",
            Field::Country => "Pais",
            Field::Brewery => "Cervecera",
            Field::Collaboration => "Colaboración",
            Field::Format => "Formato",
            Field::Volume => "Volumen",
            Field::Glassware => "Vajilla",
            Field::Price => "Precio",
            Field::BestBefore => "Fecha Preferente",
            Field::DrankAt => "Fecha Bebido",
            Field::RatingRt => "Nota RT",
            Field::RatingUt => "Nota UT",
            Field::RatingBa => "Nota BA",
            Field::RatingAvg => "Nota Med.",
            Field::RatingMine => "Nota Mía",
            Field::RatingStyle => "Nota Estilo",
        }
    }
}

/// Lowercases and collapses whitespace (headers contain line breaks such as "Nota\nMía").
pub(crate) fn normalize_header(header: &str) -> String {
    header
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn field_for(header: &str) -> Option<Field> {
    let field = match normalize_header(header).as_str() {
        "nombre" => Field::Name,
        "fermentación" => Field::Fermentation,
        "estilo bjcp" => Field::BjcpStyle,
        "familia" => Field::Family,
        "origen" => Field::StyleOrigin,
        "estilo etiqueta" => Field::LabelStyle,
        "abv" => Field::Abv,
        "ibu" => Field::Ibu,
        "smr" => Field::Smr,
        "ciudad" => Field::City,
        "pais" | "país" => Field::Country,
        "cervecera" | "cervecería" => Field::Brewery,
        "colaboración" => Field::Collaboration,
        "formato" => Field::Format,
        "volumen" => Field::Volume,
        "vajilla" => Field::Glassware,
        "precio" => Field::Price,
        "fecha preferente" => Field::BestBefore,
        "fecha bebido" => Field::DrankAt,
        "nota rt" => Field::RatingRt,
        "nota ut" => Field::RatingUt,
        "nota ba" => Field::RatingBa,
        "nota med." => Field::RatingAvg,
        "nota mía" => Field::RatingMine,
        "nota estilo" => Field::RatingStyle,
        _ => return None,
    };
    Some(field)
}

/// Column → field mapping for a header row.
#[derive(Debug, Clone)]
pub struct ColumnMap {
    fields: Vec<Option<Field>>,
    /// Headers with no target field; reported as ignored columns (PRD edge case 3).
    pub ignored: Vec<String>,
}

impl ColumnMap {
    pub fn mapped_count(&self) -> usize {
        self.fields.iter().filter(|f| f.is_some()).count()
    }
}

pub fn map_columns(headers: &[String]) -> ColumnMap {
    let fields: Vec<Option<Field>> = headers.iter().map(|h| field_for(h)).collect();
    let ignored = headers
        .iter()
        .zip(&fields)
        .filter(|(header, field)| field.is_none() && !header.trim().is_empty())
        .map(|(header, _)| header.clone())
        .collect();
    ColumnMap { fields, ignored }
}

/// A converted row and the warnings produced while converting it.
#[derive(Debug, Clone)]
pub struct MappedRow {
    pub input: BeerInput,
    pub warnings: Vec<String>,
}

/// Splits "España - Madrid" into ("España", "Madrid") and fixes known typos.
pub fn split_country(raw: &str) -> (Option<String>, Option<String>) {
    let (country, region) = match raw.split_once(" - ") {
        Some((country, region)) => (country.trim(), Some(region.trim())),
        None => (raw.trim(), None),
    };
    let country = COUNTRY_ALIASES
        .iter()
        .find(|(typo, _)| typo.eq_ignore_ascii_case(country))
        .map_or(country, |(_, canonical)| canonical);
    let non_empty = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    (non_empty(country), region.and_then(non_empty))
}

pub(crate) fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub(crate) fn text(cell: &Cell) -> Option<String> {
    match cell {
        Cell::Empty => None,
        Cell::Text(s) | Cell::Date(s) => Some(s.clone()),
        Cell::Number(n) if n.fract() == 0.0 => Some(format!("{}", *n as i64)),
        Cell::Number(n) => Some(n.to_string()),
    }
}

/// Number from the cell. Text is parsed leniently ("´4", "5,6") with a warning; text with
/// letters ("13EBC", a different unit) is rejected rather than guessed.
pub(crate) fn number(cell: &Cell, column: &str, warnings: &mut Vec<String>) -> Option<f64> {
    match cell {
        Cell::Number(n) => Some(*n),
        Cell::Text(raw) if raw.chars().any(char::is_alphabetic) => {
            warnings.push(format!("{column}: valor no numérico \"{raw}\" ignorado"));
            None
        }
        Cell::Text(raw) => {
            let cleaned: String = raw
                .chars()
                .filter(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
                .collect::<String>()
                .replace(',', ".");
            match cleaned.parse::<f64>() {
                Ok(value) if cleaned.len() == raw.trim().len() => Some(value),
                Ok(value) => {
                    warnings.push(format!("{column}: \"{raw}\" interpretado como {value}"));
                    Some(value)
                }
                Err(_) => {
                    warnings.push(format!("{column}: valor no numérico \"{raw}\" ignorado"));
                    None
                }
            }
        }
        Cell::Date(raw) => {
            warnings.push(format!("{column}: fecha \"{raw}\" ignorada"));
            None
        }
        Cell::Empty => None,
    }
}

/// `YYYY-MM-DD` or `DD/MM/YYYY` (also with `-` or `.`) typed as text, e.g. in a CSV.
fn parse_text_date(raw: &str) -> Option<String> {
    let parts: Vec<&str> = raw.trim().split(['-', '/', '.']).collect();
    let [a, b, c] = parts.as_slice() else {
        return None;
    };
    let (year, month, day) = if a.len() == 4 {
        (*a, *b, *c)
    } else {
        (*c, *b, *a)
    };
    let (year, month, day): (u32, u32, u32) =
        (year.parse().ok()?, month.parse().ok()?, day.parse().ok()?);
    ((1800..=2200).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day))
        .then(|| format!("{year:04}-{month:02}-{day:02}"))
}

pub(crate) fn date(cell: &Cell, column: &str, warnings: &mut Vec<String>) -> Option<String> {
    match cell {
        Cell::Date(value) => Some(value.clone()),
        Cell::Empty => None,
        Cell::Text(raw) if parse_text_date(raw).is_some() => parse_text_date(raw),
        other => {
            warnings.push(format!(
                "{column}: \"{}\" no es una fecha, ignorado",
                text(other).unwrap_or_default()
            ));
            None
        }
    }
}

fn format(cell: &Cell, warnings: &mut Vec<String>) -> Option<BeerFormat> {
    let raw = text(cell)?;
    match raw.to_lowercase().as_str() {
        "botella" | "bottle" => Some(BeerFormat::Bottle),
        "lata" | "can" => Some(BeerFormat::Can),
        "grifo" | "barril" | "tap" | "draft" | "draught" => Some(BeerFormat::Tap),
        "otro" | "other" => Some(BeerFormat::Other),
        _ => {
            warnings.push(format!(
                "Formato: \"{raw}\" no reconocido, guardado como \"otro\""
            ));
            Some(BeerFormat::Other)
        }
    }
}

/// External rating (0–5 scale): values outside it are typos in the source and are dropped.
fn rating(cell: &Cell, column: &str, warnings: &mut Vec<String>) -> Option<f64> {
    let value = number(cell, column, warnings).map(round2)?;
    if (0.0..=5.0).contains(&value) {
        Some(value)
    } else {
        warnings.push(format!("{column}: {value} fuera de 0–5, ignorada"));
        None
    }
}

/// Converts one cell into its beer field.
pub fn apply_field(input: &mut BeerInput, field: Field, cell: &Cell, warnings: &mut Vec<String>) {
    let column = field.header();
    match field {
        Field::Name => input.name = text(cell).unwrap_or_default(),
        Field::Fermentation => input.fermentation = text(cell),
        Field::BjcpStyle => input.bjcp_style = text(cell),
        Field::Family => input.family = text(cell),
        Field::StyleOrigin => input.style_origin = text(cell),
        Field::LabelStyle => input.label_style = text(cell),
        Field::Abv => {
            input.abv = match cell {
                Cell::Number(fraction) => Some(round2(fraction * 100.0)),
                other => number(other, column, warnings).map(round2),
            };
            if matches!(input.abv, Some(abv) if !(0.0..=100.0).contains(&abv)) {
                warnings.push(format!(
                    "ABV: {} fuera de rango, ignorado",
                    input.abv.unwrap_or_default()
                ));
                input.abv = None;
            }
        }
        Field::Ibu => input.ibu = number(cell, column, warnings),
        Field::Smr => input.smr = number(cell, column, warnings),
        Field::City => input.city = text(cell),
        Field::Country => {
            if let Some(raw) = text(cell) {
                let (country, region) = split_country(&raw);
                input.country_name = country;
                input.region = region;
            }
        }
        Field::Brewery => input.brewery_name = text(cell).map(|s| s.trim().to_owned()),
        Field::Collaboration => input.collaboration = text(cell),
        Field::Format => input.format = format(cell, warnings),
        Field::Volume => input.volume_ml = number(cell, column, warnings).map(|v| v.round() as i64),
        Field::Glassware => input.glassware = text(cell),
        Field::Price => input.price = number(cell, column, warnings),
        Field::BestBefore => input.best_before = date(cell, column, warnings),
        Field::DrankAt => input.drank_at = date(cell, column, warnings),
        Field::RatingRt => input.rating_rt = rating(cell, column, warnings),
        Field::RatingUt => input.rating_ut = rating(cell, column, warnings),
        Field::RatingBa => input.rating_ba = rating(cell, column, warnings),
        Field::RatingAvg => input.rating_avg = rating(cell, column, warnings),
        Field::RatingMine => {
            input.rating_mine = number(cell, column, warnings).map(round2);
            if matches!(input.rating_mine, Some(r) if !(1.0..=5.0).contains(&r)) {
                warnings.push(format!(
                    "Nota Mía: {} fuera de 1–5, ignorada",
                    input.rating_mine.unwrap_or_default()
                ));
                input.rating_mine = None;
            }
        }
        Field::RatingStyle => input.rating_style = rating(cell, column, warnings),
    }
}

/// Warnings for missing catalog fields; the row is still imported (imports skip H1).
pub fn missing_field_warnings(input: &BeerInput, warnings: &mut Vec<String>) {
    if input.brewery_name.is_none() {
        warnings.push("Sin cervecería".into());
    } else if input.country_name.is_none() {
        warnings.push("Sin país".into());
    }
    if input.format.is_none() {
        warnings.push("Sin formato".into());
    }
}

/// Converts one data row of the collection workbook.
pub fn map_row(map: &ColumnMap, row: &[Cell]) -> MappedRow {
    let mut input = BeerInput::default();
    let mut warnings = Vec::new();
    for (field, cell) in map.fields.iter().zip(row) {
        if let Some(field) = field {
            apply_field(&mut input, *field, cell, &mut warnings);
        }
    }
    missing_field_warnings(&input, &mut warnings);
    MappedRow { input, warnings }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::xlsx::{read_sheet, tests::write_fixture};

    #[test]
    fn split_country_separates_region_and_fixes_typos() {
        assert_eq!(
            split_country("España - Madrid"),
            (Some("España".into()), Some("Madrid".into()))
        );
        assert_eq!(
            split_country("España - Massalfassar (Valencia)"),
            (
                Some("España".into()),
                Some("Massalfassar (Valencia)".into())
            )
        );
        assert_eq!(split_country("Alemania"), (Some("Alemania".into()), None));
        assert_eq!(
            split_country("Inglarerra"),
            (Some("Inglaterra".into()), None)
        );
        assert_eq!(
            split_country("Inglaterra - Wolverhampton"),
            (Some("Inglaterra".into()), Some("Wolverhampton".into()))
        );
    }

    #[test]
    fn headers_with_line_breaks_map_to_fields_and_unknown_ones_are_ignored() {
        let headers: Vec<String> = [
            "Nombre",
            "Fecha \nPreferente",
            "Nota\nMed.",
            "Pais",
            "Comentario",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        let map = map_columns(&headers);

        assert_eq!(map.mapped_count(), 4);
        assert_eq!(map.ignored, vec!["Comentario"]);
    }

    #[test]
    fn maps_fixture_rows_with_conversions_and_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.xlsx");
        write_fixture(&path);
        let sheet = read_sheet(&path, Some(SHEET)).unwrap();
        let map = map_columns(&sheet.headers);

        let estrella = map_row(&map, &sheet.rows[0]);
        let numeric = map_row(&map, &sheet.rows[1]);

        assert_eq!(estrella.input.name, "Estrella Galicia");
        assert_eq!(estrella.input.abv, Some(5.5));
        assert_eq!(estrella.input.country_name.as_deref(), Some("España"));
        assert_eq!(estrella.input.region.as_deref(), Some("Galicia"));
        assert_eq!(
            estrella.input.brewery_name.as_deref(),
            Some("Hijos de Rivera")
        );
        assert_eq!(estrella.input.format, Some(BeerFormat::Bottle));
        assert_eq!(estrella.input.drank_at.as_deref(), Some("2024-08-18"));
        assert_eq!(estrella.input.rating_mine, Some(3.5));
        assert!(estrella.warnings.is_empty(), "{:?}", estrella.warnings);

        assert_eq!(numeric.input.name, "1900");
        assert_eq!(numeric.input.abv, Some(4.0));
        assert_eq!(numeric.input.country_name.as_deref(), Some("Inglaterra"));
        assert!(
            numeric
                .warnings
                .iter()
                .any(|w| w.starts_with("ABV: \"´4\"")),
            "{:?}",
            numeric.warnings
        );
        assert!(numeric.warnings.contains(&"Sin cervecería".to_string()));
        assert!(numeric.warnings.contains(&"Sin formato".to_string()));
    }

    #[test]
    fn non_numeric_values_are_dropped_with_a_warning() {
        let headers = vec![
            "Nombre".to_string(),
            "SMR".to_string(),
            "Formato".to_string(),
        ];
        let map = map_columns(&headers);

        let row = map_row(
            &map,
            &[
                Cell::Text("Ramblers".into()),
                Cell::Text("13EBC".into()),
                Cell::Text("Grifo".into()),
            ],
        );

        assert_eq!(row.input.smr, None);
        assert_eq!(row.input.format, Some(BeerFormat::Tap));
        assert!(
            row.warnings
                .contains(&"SMR: valor no numérico \"13EBC\" ignorado".to_string()),
            "{:?}",
            row.warnings
        );

        let row = map_row(
            &map,
            &[
                Cell::Text("X".into()),
                Cell::Text("5,5".into()),
                Cell::Text("Barrica".into()),
            ],
        );
        assert_eq!(row.input.smr, Some(5.5));
        assert_eq!(row.input.format, Some(BeerFormat::Other));
        assert_eq!(row.warnings.len(), 2, "{:?}", row.warnings);
    }

    #[test]
    fn ratings_and_abv_are_rounded_to_two_decimals() {
        let headers = vec![
            "Nombre".to_string(),
            "ABV".to_string(),
            "Nota\nMed.".to_string(),
        ];
        let map = map_columns(&headers);

        let row = map_row(
            &map,
            &[
                Cell::Text("X".into()),
                Cell::Number(0.056),
                Cell::Number(2.5500000000000003),
            ],
        );

        assert_eq!(row.input.abv, Some(5.6));
        assert_eq!(row.input.rating_avg, Some(2.55));
    }
}

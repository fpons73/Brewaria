//! Column mapping for generic imports (Colnect CSV/XLSX and other spreadsheets).
//!
//! A mapping is one optional [`Target`] per source column, in column order. Beer targets reuse
//! the conversions of the collection workbook ([`collection::apply_field`]); item targets are
//! converted here.

use serde::{Deserialize, Serialize};

use crate::import::collection::{self, Field, date, normalize_header, number, round2, text};
use crate::import::xlsx::Cell;
use crate::models::{BeerInput, Condition, ItemInput, ItemKind};

/// Item field a column can be mapped to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemField {
    Kind,
    ColnectCode,
    ItemName,
    Year,
    Quantity,
    Condition,
    EstimatedValue,
    PaidPrice,
    AcquiredOn,
    ItemRating,
    SizeMm,
    Shape,
    Material,
    Notes,
}

/// Destination of a source column: a beer field or an item field. Serialized as the bare key
/// (`"name"`, `"colnectCode"`…).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Beer(Field),
    Item(ItemField),
}

/// Item fields in the column order used by exports.
pub const ITEM_FIELDS: [ItemField; 14] = [
    ItemField::Kind,
    ItemField::ColnectCode,
    ItemField::ItemName,
    ItemField::Year,
    ItemField::Quantity,
    ItemField::Condition,
    ItemField::EstimatedValue,
    ItemField::PaidPrice,
    ItemField::AcquiredOn,
    ItemField::ItemRating,
    ItemField::SizeMm,
    ItemField::Shape,
    ItemField::Material,
    ItemField::Notes,
];

impl ItemField {
    /// Header used in exports (and recognized on import).
    pub fn header(self) -> &'static str {
        match self {
            ItemField::Kind => "Tipo",
            ItemField::ColnectCode => "Código Colnect",
            ItemField::ItemName => "Nombre pieza",
            ItemField::Year => "Año",
            ItemField::Quantity => "Cantidad",
            ItemField::Condition => "Condición",
            ItemField::EstimatedValue => "Valor estimado",
            ItemField::PaidPrice => "Precio pagado",
            ItemField::AcquiredOn => "Fecha adquisición",
            ItemField::ItemRating => "Valoración",
            ItemField::SizeMm => "Tamaño (mm)",
            ItemField::Shape => "Forma",
            ItemField::Material => "Material",
            ItemField::Notes => "Notas",
        }
    }
}

fn item_field_for(header: &str) -> Option<ItemField> {
    let field = match normalize_header(header).as_str() {
        "tipo" | "type" | "kind" | "category" | "categoría" => ItemField::Kind,
        "código colnect" | "codigo colnect" | "colnect" | "colnect code" | "código" | "codigo"
        | "code" | "catalog code" | "catalog codes" | "catalogue code" => ItemField::ColnectCode,
        "nombre pieza" | "item name" | "description" | "descripción" => ItemField::ItemName,
        "año" | "year" | "issued" => ItemField::Year,
        "cantidad" | "quantity" | "qty" | "count" => ItemField::Quantity,
        "condición" | "condicion" | "estado" | "condition" | "grade" => ItemField::Condition,
        "valor estimado" | "value" | "estimated value" | "catalog value" => {
            ItemField::EstimatedValue
        }
        "precio pagado" | "price paid" | "my price" | "paid" => ItemField::PaidPrice,
        "fecha adquisición" | "fecha adquisicion" | "acquired" | "date added" | "added" => {
            ItemField::AcquiredOn
        }
        "valoración" | "valoracion" | "rating" => ItemField::ItemRating,
        "tamaño (mm)" | "tamaño" | "size" | "size (mm)" | "diameter" | "diámetro" => {
            ItemField::SizeMm
        }
        "forma" | "shape" => ItemField::Shape,
        "material" => ItemField::Material,
        "notas" | "notes" | "comment" | "comments" | "comentarios" => ItemField::Notes,
        _ => return None,
    };
    Some(field)
}

fn english_beer_field_for(header: &str) -> Option<Field> {
    let field = match normalize_header(header).as_str() {
        "name" | "beer" | "beer name" | "cerveza" => Field::Name,
        "brewery" | "producer" | "company" | "issuer" => Field::Brewery,
        "country" | "país de origen" => Field::Country,
        "city" => Field::City,
        "style" | "estilo" => Field::LabelStyle,
        "volume" | "volume (ml)" => Field::Volume,
        _ => return None,
    };
    Some(field)
}

/// Suggested target for a header: collection headers first, then item and English synonyms.
pub fn suggest(header: &str) -> Option<Target> {
    collection::field_for(header)
        .map(Target::Beer)
        .or_else(|| item_field_for(header).map(Target::Item))
        .or_else(|| english_beer_field_for(header).map(Target::Beer))
}

/// Suggested mapping for a header row. Headers used twice keep only the first suggestion.
pub fn suggest_all(headers: &[String]) -> Vec<Option<Target>> {
    let mut seen = Vec::new();
    headers
        .iter()
        .map(|header| {
            let target = suggest(header)?;
            if seen.contains(&target) {
                return None;
            }
            seen.push(target);
            Some(target)
        })
        .collect()
}

/// Parses a Spanish or English item type ("Chapa", "Bottle caps", "label"…).
pub fn parse_kind(raw: &str) -> Option<ItemKind> {
    let value = raw.trim().to_lowercase();
    if let Some(kind) = ItemKind::parse(&value) {
        return Some(kind);
    }
    let kind =
        match value.as_str() {
            "etiqueta" | "etiquetas" | "labels" | "beer labels" | "beer label" => ItemKind::Label,
            "chapa" | "chapas" | "caps" | "bottle caps" | "bottle cap" | "crown caps"
            | "crown cap" => ItemKind::Cap,
            "posavasos" | "coasters" | "beer coasters" | "beer coaster" | "beer mats"
            | "beer mat" => ItemKind::Coaster,
            "cristal" | "vaso" | "vasos" | "copa" | "copas" | "glasses" => ItemKind::Glass,
            "otro" | "otros" | "others" => ItemKind::Other,
            _ => return None,
        };
    Some(kind)
}

/// Spanish label of an item type, as written by exports.
pub fn kind_label(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Label => "Etiqueta",
        ItemKind::Cap => "Chapa",
        ItemKind::Coaster => "Posavasos",
        ItemKind::Glass => "Cristal",
        ItemKind::Other => "Otro",
    }
}

fn parse_condition(raw: &str) -> Option<Condition> {
    let value = raw.trim().to_lowercase();
    if let Some(condition) = Condition::parse(&value) {
        return Some(condition);
    }
    let condition = match value.as_str() {
        "nueva" | "nuevo" | "perfecta" | "perfecto" | "unc" | "uncirculated" | "mint (unc)" => {
            Condition::Mint
        }
        "excelente" | "xf" | "ef" | "extremely fine" | "very good" => Condition::Excellent,
        "buena" | "bueno" | "vf" | "very fine" | "used" | "usada" | "usado" => Condition::Good,
        "regular" | "f" | "fine" | "aceptable" => Condition::Fair,
        "mala" | "malo" | "deteriorada" | "deteriorado" | "damaged" => Condition::Poor,
        _ => return None,
    };
    Some(condition)
}

/// Spanish label of a condition, as written by exports.
pub fn condition_label(condition: Condition) -> &'static str {
    match condition {
        Condition::Mint => "Nueva",
        Condition::Excellent => "Excelente",
        Condition::Good => "Buena",
        Condition::Fair => "Aceptable",
        Condition::Poor => "Mala",
    }
}

/// Item fields of a row before the kind is known (it may come from a default).
#[derive(Debug, Clone, Default)]
pub struct ItemCells {
    pub kind: Option<ItemKind>,
    pub colnect_code: Option<String>,
    pub name: Option<String>,
    pub year: Option<i64>,
    pub quantity: Option<i64>,
    pub condition: Option<Condition>,
    pub estimated_value: Option<f64>,
    pub paid_price: Option<f64>,
    pub acquired_on: Option<String>,
    pub rating: Option<i64>,
    pub size_mm: Option<f64>,
    pub shape: Option<String>,
    pub material: Option<String>,
    pub notes: Option<String>,
}

impl ItemCells {
    pub fn into_input(self, kind: ItemKind) -> ItemInput {
        ItemInput {
            kind,
            name: self.name,
            colnect_code: self.colnect_code,
            year: self.year,
            quantity: self.quantity,
            condition: self.condition,
            estimated_value: self.estimated_value,
            paid_price: self.paid_price,
            acquired_on: self.acquired_on,
            rating: self.rating,
            size_mm: self.size_mm,
            shape: self.shape,
            material: self.material,
            notes: self.notes,
        }
    }
}

/// `^[A-Z]{2}-[A-Z]{3}-\d+$` (04-API-Y-FLUJOS §5): a mismatch only warns.
fn looks_like_colnect_code(code: &str) -> bool {
    let parts: Vec<&str> = code.split('-').collect();
    let upper = |s: &str, n: usize| s.len() == n && s.chars().all(|c| c.is_ascii_uppercase());
    matches!(parts.as_slice(), [a, b, c]
        if upper(a, 2) && upper(b, 3) && !c.is_empty() && c.chars().all(|ch| ch.is_ascii_digit()))
}

fn integer(cell: &Cell, column: &str, warnings: &mut Vec<String>) -> Option<i64> {
    let value = number(cell, column, warnings)?;
    if value.fract() == 0.0 {
        Some(value as i64)
    } else {
        warnings.push(format!(
            "{column}: {value} no es un número entero, ignorado"
        ));
        None
    }
}

fn apply_item_field(
    item: &mut ItemCells,
    field: ItemField,
    cell: &Cell,
    warnings: &mut Vec<String>,
) {
    let column = field.header();
    match field {
        ItemField::Kind => {
            if let Some(raw) = text(cell) {
                item.kind = parse_kind(&raw);
                if item.kind.is_none() {
                    warnings.push(format!("Tipo: \"{raw}\" no reconocido"));
                }
            }
        }
        ItemField::ColnectCode => {
            item.colnect_code = match cell {
                Cell::Number(n) if n.fract() == 0.0 => Some(format!("{}", *n as i64)),
                other => text(other),
            };
            if let Some(code) = &item.colnect_code
                && !looks_like_colnect_code(code)
            {
                warnings.push(format!("Código Colnect \"{code}\" con formato inesperado"));
            }
        }
        ItemField::ItemName => item.name = text(cell),
        ItemField::Year => item.year = integer(cell, column, warnings),
        ItemField::Quantity => {
            item.quantity = integer(cell, column, warnings);
            if matches!(item.quantity, Some(q) if q < 1) {
                warnings.push(format!(
                    "Cantidad: {} no válida, se usa 1",
                    item.quantity.unwrap_or_default()
                ));
                item.quantity = None;
            }
        }
        ItemField::Condition => {
            if let Some(raw) = text(cell) {
                item.condition = parse_condition(&raw);
                if item.condition.is_none() {
                    warnings.push(format!("Condición: \"{raw}\" no reconocida, ignorada"));
                }
            }
        }
        ItemField::EstimatedValue => {
            item.estimated_value = number(cell, column, warnings).map(round2)
        }
        ItemField::PaidPrice => item.paid_price = number(cell, column, warnings).map(round2),
        ItemField::AcquiredOn => item.acquired_on = date(cell, column, warnings),
        ItemField::ItemRating => {
            item.rating = integer(cell, column, warnings);
            if matches!(item.rating, Some(r) if !(1..=5).contains(&r)) {
                warnings.push(format!(
                    "Valoración: {} fuera de 1–5, ignorada",
                    item.rating.unwrap_or_default()
                ));
                item.rating = None;
            }
        }
        ItemField::SizeMm => item.size_mm = number(cell, column, warnings),
        ItemField::Shape => item.shape = text(cell),
        ItemField::Material => item.material = text(cell),
        ItemField::Notes => item.notes = text(cell),
    }
}

/// One converted row of a generic import.
#[derive(Debug, Clone)]
pub struct ConvertedRow {
    pub beer: BeerInput,
    pub item: ItemCells,
    pub warnings: Vec<String>,
}

/// Converts one row with a column-ordered mapping.
pub fn convert_row(mapping: &[Option<Target>], row: &[Cell]) -> ConvertedRow {
    let mut beer = BeerInput::default();
    let mut item = ItemCells::default();
    let mut warnings = Vec::new();
    for (target, cell) in mapping.iter().zip(row) {
        match target {
            Some(Target::Beer(field)) => {
                collection::apply_field(&mut beer, *field, cell, &mut warnings)
            }
            Some(Target::Item(field)) => apply_item_field(&mut item, *field, cell, &mut warnings),
            None => {}
        }
    }
    ConvertedRow {
        beer,
        item,
        warnings,
    }
}

/// True when the mapping produces items (an item column is mapped).
pub fn has_item_targets(mapping: &[Option<Target>]) -> bool {
    mapping.iter().any(|t| matches!(t, Some(Target::Item(_))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_serialize_as_bare_keys() {
        let json = serde_json::to_value([
            Some(Target::Beer(Field::Name)),
            Some(Target::Item(ItemField::ColnectCode)),
            None,
        ])
        .unwrap();
        assert_eq!(json, serde_json::json!(["name", "colnectCode", null]));
        let back: Vec<Option<Target>> = serde_json::from_value(json).unwrap();
        assert_eq!(back[1], Some(Target::Item(ItemField::ColnectCode)));
    }

    #[test]
    fn suggests_collection_colnect_and_english_headers() {
        let headers: Vec<String> = ["Nombre", "Colnect", "Country", "Qty", "Series", "Name"]
            .map(String::from)
            .to_vec();
        assert_eq!(
            suggest_all(&headers),
            vec![
                Some(Target::Beer(Field::Name)),
                Some(Target::Item(ItemField::ColnectCode)),
                Some(Target::Beer(Field::Country)),
                Some(Target::Item(ItemField::Quantity)),
                None,
                None,
            ]
        );
    }

    #[test]
    fn converts_item_cells_with_warnings() {
        let mapping = [
            Some(Target::Beer(Field::Name)),
            Some(Target::Item(ItemField::Kind)),
            Some(Target::Item(ItemField::ColnectCode)),
            Some(Target::Item(ItemField::Quantity)),
            Some(Target::Item(ItemField::Condition)),
            Some(Target::Item(ItemField::AcquiredOn)),
        ];
        let row = [
            Cell::Text("Mahou Clásica".into()),
            Cell::Text("Bottle caps".into()),
            Cell::Text("ES-CAP-1234".into()),
            Cell::Number(3.0),
            Cell::Text("rayada".into()),
            Cell::Text("05/03/2024".into()),
        ];

        let converted = convert_row(&mapping, &row);

        assert_eq!(converted.beer.name, "Mahou Clásica");
        assert_eq!(converted.item.kind, Some(ItemKind::Cap));
        assert_eq!(converted.item.colnect_code.as_deref(), Some("ES-CAP-1234"));
        assert_eq!(converted.item.quantity, Some(3));
        assert_eq!(converted.item.condition, None);
        assert_eq!(converted.item.acquired_on.as_deref(), Some("2024-03-05"));
        assert_eq!(
            converted.warnings,
            vec!["Condición: \"rayada\" no reconocida, ignorada"]
        );
    }

    #[test]
    fn colnect_code_format_only_warns() {
        assert!(looks_like_colnect_code("DE-CER-012345"));
        assert!(!looks_like_colnect_code("de-cer-1"));
        let converted = convert_row(
            &[Some(Target::Item(ItemField::ColnectCode))],
            &[Cell::Number(98765.0)],
        );
        assert_eq!(converted.item.colnect_code.as_deref(), Some("98765"));
        assert_eq!(converted.warnings.len(), 1);
    }
}

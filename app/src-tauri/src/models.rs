//! DTOs exchanged with the frontend over Tauri IPC (04-API-Y-FLUJOS §3).
//! JSON uses camelCase; enumerations use lowercase English codes.

use serde::{Deserialize, Serialize};

/// Physical collectible type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    Label,
    Cap,
    Coaster,
    Glass,
    Other,
}

impl ItemKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ItemKind::Label => "label",
            ItemKind::Cap => "cap",
            ItemKind::Coaster => "coaster",
            ItemKind::Glass => "glass",
            ItemKind::Other => "other",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "label" => Some(ItemKind::Label),
            "cap" => Some(ItemKind::Cap),
            "coaster" => Some(ItemKind::Coaster),
            "glass" => Some(ItemKind::Glass),
            "other" => Some(ItemKind::Other),
            _ => None,
        }
    }
}

/// Conservation state of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Condition {
    Mint,
    Excellent,
    Good,
    Fair,
    Poor,
}

impl Condition {
    pub fn as_str(self) -> &'static str {
        match self {
            Condition::Mint => "mint",
            Condition::Excellent => "excellent",
            Condition::Good => "good",
            Condition::Fair => "fair",
            Condition::Poor => "poor",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "mint" => Some(Condition::Mint),
            "excellent" => Some(Condition::Excellent),
            "good" => Some(Condition::Good),
            "fair" => Some(Condition::Fair),
            "poor" => Some(Condition::Poor),
            _ => None,
        }
    }
}

/// Serving format of a beer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BeerFormat {
    Bottle,
    Can,
    Tap,
    Other,
}

impl BeerFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            BeerFormat::Bottle => "bottle",
            BeerFormat::Can => "can",
            BeerFormat::Tap => "tap",
            BeerFormat::Other => "other",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "bottle" => Some(BeerFormat::Bottle),
            "can" => Some(BeerFormat::Can),
            "tap" => Some(BeerFormat::Tap),
            "other" => Some(BeerFormat::Other),
            _ => None,
        }
    }
}

/// Fields of a beer as written by the user or an import.
///
/// Brewery and country are referenced by name and upserted. They are optional here because
/// the real collection has rows without them; the create/update commands enforce H1.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeerInput {
    pub name: String,
    pub brewery_name: Option<String>,
    pub country_name: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub collaboration: Option<String>,
    pub fermentation: Option<String>,
    pub bjcp_style: Option<String>,
    pub family: Option<String>,
    pub style_origin: Option<String>,
    pub label_style: Option<String>,
    pub abv: Option<f64>,
    pub ibu: Option<f64>,
    pub smr: Option<f64>,
    pub format: Option<BeerFormat>,
    pub volume_ml: Option<i64>,
    pub glassware: Option<String>,
    pub price: Option<f64>,
    pub best_before: Option<String>,
    pub drank_at: Option<String>,
    pub rating_rt: Option<f64>,
    pub rating_ut: Option<f64>,
    pub rating_ba: Option<f64>,
    pub rating_avg: Option<f64>,
    pub rating_mine: Option<f64>,
    pub rating_style: Option<f64>,
    pub notes: Option<String>,
}

/// A beer as returned to the frontend, with brewery and country resolved.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BeerDto {
    pub id: i64,
    pub name: String,
    pub brewery_id: Option<i64>,
    pub brewery: Option<String>,
    pub country_id: Option<i64>,
    pub country: Option<String>,
    pub country_iso2: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub collaboration: Option<String>,
    pub fermentation: Option<String>,
    pub bjcp_style: Option<String>,
    pub family: Option<String>,
    pub style_origin: Option<String>,
    pub label_style: Option<String>,
    pub abv: Option<f64>,
    pub ibu: Option<f64>,
    pub smr: Option<f64>,
    pub format: Option<BeerFormat>,
    pub volume_ml: Option<i64>,
    pub glassware: Option<String>,
    pub price: Option<f64>,
    pub best_before: Option<String>,
    pub drank_at: Option<String>,
    pub rating_rt: Option<f64>,
    pub rating_ut: Option<f64>,
    pub rating_ba: Option<f64>,
    pub rating_avg: Option<f64>,
    pub rating_mine: Option<f64>,
    pub rating_style: Option<f64>,
    pub notes: Option<String>,
    pub item_count: i64,
    /// Thumbnail of the first photo of the first live item (relative to the data root).
    pub cover_thumb: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// One page of results (04-API-Y-FLUJOS §1).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paged<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

/// Beer list filter (04-API-Y-FLUJOS §3.1).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeerFilter {
    pub text: Option<String>,
    pub country_id: Option<i64>,
    pub brewery_id: Option<i64>,
    pub family: Option<String>,
    pub format: Option<BeerFormat>,
    pub kind: Option<ItemKind>,
    /// `true`: only beers with live items; `false`: only beers without items.
    pub has_items: Option<bool>,
    pub has_photos: Option<bool>,
    #[serde(default)]
    pub include_deleted: bool,
}

/// A beer with its live items (04-API-Y-FLUJOS §3.1, `get_beer`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BeerDetail {
    #[serde(flatten)]
    pub beer: BeerDto,
    pub items: Vec<ItemDto>,
}

/// Item list filter (04-API-Y-FLUJOS §3.2).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemFilter {
    pub text: Option<String>,
    pub beer_id: Option<i64>,
    pub kind: Option<ItemKind>,
    pub country_id: Option<i64>,
    pub condition: Option<Condition>,
    pub has_photos: Option<bool>,
}

/// An item with its photos (04-API-Y-FLUJOS §3.2, `get_item`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDetail {
    #[serde(flatten)]
    pub item: ItemDto,
    pub photos: Vec<PhotoDto>,
}

/// Result of `create_item`: the item, and whether it was merged into an existing one (H2).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateItemResult {
    pub item: ItemDetail,
    pub merged: bool,
}

/// Kind of a row in the trash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TrashKind {
    Beer,
    Item,
}

/// A soft-deleted beer, or an item deleted on its own (its beer is alive).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashEntry {
    pub kind: TrashKind,
    pub id: i64,
    pub title: String,
    /// Beer name for an item; brewery for a beer.
    pub subtitle: Option<String>,
    pub item_kind: Option<ItemKind>,
    /// Items deleted together with a beer.
    pub item_count: i64,
    pub deleted_at: String,
}

/// Counters of `empty_trash`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurgeResult {
    pub beers: i64,
    pub items: i64,
    pub photos: i64,
    pub files_removed: i64,
}

/// Fields of an item (04-API-Y-FLUJOS §3.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemInput {
    pub kind: ItemKind,
    pub name: Option<String>,
    pub colnect_code: Option<String>,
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

impl ItemInput {
    pub fn new(kind: ItemKind) -> Self {
        Self {
            kind,
            name: None,
            colnect_code: None,
            year: None,
            quantity: None,
            condition: None,
            estimated_value: None,
            paid_price: None,
            acquired_on: None,
            rating: None,
            size_mm: None,
            shape: None,
            material: None,
            notes: None,
        }
    }
}

/// An item as returned to the frontend.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDto {
    pub id: i64,
    pub beer_id: i64,
    pub kind: ItemKind,
    pub name: Option<String>,
    pub colnect_code: Option<String>,
    pub year: Option<i64>,
    pub quantity: i64,
    pub condition: Option<Condition>,
    pub estimated_value: Option<f64>,
    pub paid_price: Option<f64>,
    pub acquired_on: Option<String>,
    pub rating: Option<i64>,
    pub size_mm: Option<f64>,
    pub shape: Option<String>,
    pub material: Option<String>,
    pub notes: Option<String>,
    pub beer_name: String,
    pub country: Option<String>,
    pub country_iso2: Option<String>,
    pub photo_count: i64,
    /// Thumbnail of the cover photo (relative to the data root).
    pub cover_thumb: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// A photo attached to an item.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoDto {
    pub id: i64,
    pub item_id: i64,
    pub sha256: String,
    pub rel_path: String,
    pub thumb_path: Option<String>,
    pub mime: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub bytes: Option<i64>,
    pub sort_order: i64,
    pub created_at: String,
}

/// Collection totals (H5). Breweries and countries count only those with live beers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsTotals {
    pub beers: i64,
    pub items: i64,
    /// Sum of item quantities (an item can hold several copies).
    pub units: i64,
    pub photos: i64,
    pub breweries: i64,
    pub countries: i64,
    /// Beers without any item: "pendiente de pieza" (PRD edge case 7).
    pub beers_without_items: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KindCount {
    pub kind: ItemKind,
    pub count: i64,
    pub units: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountryCount {
    pub country_id: Option<i64>,
    /// `None` groups beers without country.
    pub country: Option<String>,
    pub iso2: Option<String>,
    pub beers: i64,
    pub items: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyCount {
    /// `None` groups beers without family.
    pub family: Option<String>,
    pub count: i64,
}

/// Average of one rating source over the values within 0–5.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingAverage {
    /// `mine`, `rt`, `ut`, `ba`, `avg` or `style`.
    pub source: String,
    pub average: Option<f64>,
    pub count: i64,
    /// Values outside 0–5 left out of the average (data entry errors).
    pub out_of_range: i64,
}

/// Personal ratings grouped in half-point buckets: `bucket` 3.5 holds 3.5 ≤ x < 4.0.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingBucket {
    pub bucket: f64,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DateRange {
    pub from: String,
    pub to: String,
    pub count: i64,
}

/// Collection statistics (04-API-Y-FLUJOS §3.4).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsDto {
    pub totals: StatsTotals,
    pub by_kind: Vec<KindCount>,
    pub by_country: Vec<CountryCount>,
    pub by_style_family: Vec<FamilyCount>,
    pub ratings: Vec<RatingAverage>,
    pub mine_distribution: Vec<RatingBucket>,
    /// Range of `items.acquired_on`.
    pub acquired_range: Option<DateRange>,
    /// Range of `beers.drank_at` (tasting dates).
    pub drank_range: Option<DateRange>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn beer_input_deserializes_from_camel_case() {
        let input: BeerInput = serde_json::from_value(json!({
            "name": "Schlappeseppel Spezialität",
            "breweryName": "Eder & Heylands Brauerei",
            "countryName": "Alemania",
            "format": "bottle",
            "volumeMl": 330,
            "abv": 5.6,
            "bjcpStyle": "Munich Helles",
            "ratingMine": 4.0
        }))
        .unwrap();

        assert_eq!(
            input.brewery_name.as_deref(),
            Some("Eder & Heylands Brauerei")
        );
        assert_eq!(input.format, Some(BeerFormat::Bottle));
        assert_eq!(input.volume_ml, Some(330));
        assert_eq!(input.rating_mine, Some(4.0));
    }

    #[test]
    fn item_dto_serializes_to_camel_case_with_lowercase_enums() {
        let dto = ItemDto {
            id: 118,
            beer_id: 42,
            kind: ItemKind::Cap,
            name: None,
            colnect_code: Some("DE-CER-012345".into()),
            year: Some(2024),
            quantity: 2,
            condition: Some(Condition::Excellent),
            estimated_value: None,
            paid_price: None,
            acquired_on: None,
            rating: None,
            size_mm: None,
            shape: None,
            material: None,
            notes: None,
            beer_name: "Mahou".into(),
            country: Some("España".into()),
            country_iso2: Some("es".into()),
            photo_count: 0,
            cover_thumb: None,
            created_at: "2026-12-07T10:00:00.000Z".into(),
            updated_at: "2026-12-07T10:00:00.000Z".into(),
            deleted_at: None,
        };

        let value = serde_json::to_value(&dto).unwrap();

        assert_eq!(value["beerId"], 42);
        assert_eq!(value["countryIso2"], "es");
        assert_eq!(value["kind"], "cap");
        assert_eq!(value["colnectCode"], "DE-CER-012345");
        assert_eq!(value["condition"], "excellent");
        assert!(value.get("beer_id").is_none());
    }

    #[test]
    fn photo_dto_serializes_rel_path_and_sort_order() {
        let dto = PhotoDto {
            id: 900,
            item_id: 118,
            sha256: "ab12".into(),
            rel_path: "ab/ab12.webp".into(),
            thumb_path: None,
            mime: Some("image/webp".into()),
            width: None,
            height: None,
            bytes: None,
            sort_order: 0,
            created_at: "2026-12-07T10:00:00.000Z".into(),
        };

        let value = serde_json::to_value(&dto).unwrap();

        assert_eq!(value["relPath"], "ab/ab12.webp");
        assert_eq!(value["sortOrder"], 0);
        assert_eq!(value["itemId"], 118);
    }

    #[test]
    fn enums_round_trip_through_their_codes() {
        for kind in [
            ItemKind::Label,
            ItemKind::Cap,
            ItemKind::Coaster,
            ItemKind::Glass,
            ItemKind::Other,
        ] {
            assert_eq!(ItemKind::parse(kind.as_str()), Some(kind));
        }
        for format in [
            BeerFormat::Bottle,
            BeerFormat::Can,
            BeerFormat::Tap,
            BeerFormat::Other,
        ] {
            assert_eq!(BeerFormat::parse(format.as_str()), Some(format));
        }
        for condition in [
            Condition::Mint,
            Condition::Excellent,
            Condition::Good,
            Condition::Fair,
            Condition::Poor,
        ] {
            assert_eq!(Condition::parse(condition.as_str()), Some(condition));
        }
    }
}

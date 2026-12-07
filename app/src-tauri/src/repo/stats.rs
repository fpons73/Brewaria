//! Collection statistics (H5, T4.1): SQL aggregates over the `V4__views.sql` views.

use rusqlite::{Connection, OptionalExtension};

use crate::error::AppResult;
use crate::models::{
    CountryCount, DateRange, FamilyCount, ItemKind, KindCount, RatingAverage, RatingBucket,
    StatsDto, StatsTotals,
};

/// Rating columns of `beers` and the source code the frontend receives.
const RATING_SOURCES: [(&str, &str); 6] = [
    ("mine", "rating_mine"),
    ("rt", "rating_rt"),
    ("ut", "rating_ut"),
    ("ba", "rating_ba"),
    ("avg", "rating_avg"),
    ("style", "rating_style"),
];

pub fn get(conn: &Connection) -> AppResult<StatsDto> {
    Ok(StatsDto {
        totals: totals(conn)?,
        by_kind: by_kind(conn)?,
        by_country: by_country(conn)?,
        by_style_family: by_family(conn)?,
        ratings: ratings(conn)?,
        mine_distribution: mine_distribution(conn)?,
        acquired_range: date_range(conn, "acquired_on", "v_live_items")?,
        drank_range: date_range(conn, "drank_at", "v_live_beers")?,
    })
}

fn totals(conn: &Connection) -> AppResult<StatsTotals> {
    Ok(conn.query_row(
        "SELECT beers, items, units, photos, breweries, countries, beers_without_items
           FROM v_collection_stats",
        [],
        |row| {
            Ok(StatsTotals {
                beers: row.get(0)?,
                items: row.get(1)?,
                units: row.get(2)?,
                photos: row.get(3)?,
                breweries: row.get(4)?,
                countries: row.get(5)?,
                beers_without_items: row.get(6)?,
            })
        },
    )?)
}

/// Every kind, in the fixed order of [`ItemKind`], including kinds with no items.
fn by_kind(conn: &Connection) -> AppResult<Vec<KindCount>> {
    let mut stmt = conn
        .prepare("SELECT COUNT(*), COALESCE(SUM(quantity), 0) FROM v_live_items WHERE kind = ?1")?;
    [
        ItemKind::Label,
        ItemKind::Cap,
        ItemKind::Coaster,
        ItemKind::Glass,
        ItemKind::Other,
    ]
    .into_iter()
    .map(|kind| {
        let (count, units) =
            stmt.query_row([kind.as_str()], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(KindCount { kind, count, units })
    })
    .collect()
}

/// Countries by number of beers, most first; beers without country are one group at the end.
fn by_country(conn: &Connection) -> AppResult<Vec<CountryCount>> {
    let mut stmt = conn.prepare(
        "SELECT b.country_id, b.country_name, b.country_iso2, COUNT(*),
                (SELECT COUNT(*) FROM v_live_items i WHERE i.country_id IS b.country_id)
           FROM v_live_beers b
          GROUP BY b.country_id
          ORDER BY b.country_id IS NULL, COUNT(*) DESC, b.country_name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(CountryCount {
                country_id: row.get(0)?,
                country: row.get(1)?,
                iso2: row.get(2)?,
                beers: row.get(3)?,
                items: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Style families by number of beers, most first; beers without family are one group at the end.
fn by_family(conn: &Connection) -> AppResult<Vec<FamilyCount>> {
    let mut stmt = conn.prepare(
        "SELECT family, COUNT(*) FROM v_live_beers
          GROUP BY family COLLATE NOCASE
          ORDER BY family IS NULL, COUNT(*) DESC, family COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(FamilyCount {
                family: row.get(0)?,
                count: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Average per rating source over values within 0–5; other values are counted as out of range.
fn ratings(conn: &Connection) -> AppResult<Vec<RatingAverage>> {
    RATING_SOURCES
        .iter()
        .map(|(source, column)| {
            let (average, count, out_of_range) = conn.query_row(
                &format!(
                    "SELECT AVG(CASE WHEN {column} BETWEEN 0 AND 5 THEN {column} END),
                            COUNT(CASE WHEN {column} BETWEEN 0 AND 5 THEN 1 END),
                            COUNT(CASE WHEN {column} NOT BETWEEN 0 AND 5 THEN 1 END)
                       FROM v_live_beers"
                ),
                [],
                |row| Ok((row.get::<_, Option<f64>>(0)?, row.get(1)?, row.get(2)?)),
            )?;
            Ok(RatingAverage {
                source: (*source).to_owned(),
                average: average.map(|value| (value * 100.0).round() / 100.0),
                count,
                out_of_range,
            })
        })
        .collect()
}

/// Every half-point bucket from 1.0 to 5.0, including empty ones, so the chart keeps its scale.
fn mine_distribution(conn: &Connection) -> AppResult<Vec<RatingBucket>> {
    let mut stmt = conn.prepare(
        "SELECT COUNT(*) FROM v_live_beers
          WHERE rating_mine BETWEEN 1 AND 5 AND CAST(rating_mine * 2 AS INTEGER) = ?1",
    )?;
    (2..=10)
        .map(|half_points: i64| {
            let count = stmt.query_row([half_points], |row| row.get(0))?;
            Ok(RatingBucket {
                bucket: half_points as f64 / 2.0,
                count,
            })
        })
        .collect()
}

fn date_range(conn: &Connection, column: &str, view: &str) -> AppResult<Option<DateRange>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT MIN({column}), MAX({column}), COUNT({column}) FROM {view}
                  WHERE {column} IS NOT NULL HAVING COUNT({column}) > 0"
            ),
            [],
            |row| {
                Ok(DateRange {
                    from: row.get(0)?,
                    to: row.get(1)?,
                    count: row.get(2)?,
                })
            },
        )
        .optional()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::models::{BeerFormat, BeerInput, ItemInput};
    use crate::repo::{beers, items};

    fn beer(conn: &Connection, name: &str, country: Option<&str>, family: Option<&str>) -> i64 {
        beers::create(
            conn,
            &BeerInput {
                name: name.into(),
                brewery_name: Some(format!("{name} brewery")),
                country_name: country.map(str::to_owned),
                family: family.map(str::to_owned),
                format: Some(BeerFormat::Bottle),
                ..Default::default()
            },
        )
        .unwrap()
    }

    fn item(conn: &Connection, beer_id: i64, kind: ItemKind, quantity: i64) -> i64 {
        items::create(
            conn,
            beer_id,
            &ItemInput {
                quantity: Some(quantity),
                ..ItemInput::new(kind)
            },
            true,
        )
        .unwrap()
        .id
    }

    fn rate(conn: &Connection, id: i64, mine: Option<f64>, ut: Option<f64>, drank: Option<&str>) {
        conn.execute(
            "UPDATE beers SET rating_mine = ?2, rating_ut = ?3, drank_at = ?4 WHERE id = ?1",
            rusqlite::params![id, mine, ut, drank],
        )
        .unwrap();
    }

    /// Fixed dataset: 4 live beers (2 Spain, 1 Belgium, 1 without country), 1 deleted beer.
    fn dataset(conn: &Connection) {
        let mahou = beer(conn, "Mahou", Some("España"), Some("Lager"));
        let estrella = beer(conn, "Estrella", Some("España"), Some("Lager"));
        let duvel = beer(conn, "Duvel", Some("Bélgica"), Some("Strong Ale"));
        let nomad = beer(conn, "Nómada", None, None);
        let gone = beer(conn, "Borrada", Some("Italia"), Some("Lager"));

        item(conn, mahou, ItemKind::Cap, 3);
        let label = item(conn, mahou, ItemKind::Label, 1);
        item(conn, duvel, ItemKind::Cap, 1);
        let deleted_item = item(conn, estrella, ItemKind::Coaster, 1);
        item(conn, gone, ItemKind::Glass, 1);
        items::soft_delete(conn, deleted_item).unwrap();
        beers::soft_delete(conn, gone).unwrap();
        conn.execute(
            "INSERT INTO photos (item_id, sha256, rel_path, sort_order) VALUES (?1, 'aa', 'aa/aa.jpg', 0)",
            [label],
        )
        .unwrap();
        conn.execute(
            "UPDATE items SET acquired_on = '2023-05-01' WHERE id = ?1",
            [label],
        )
        .unwrap();

        rate(conn, mahou, Some(3.0), Some(3.5), Some("2024-03-30"));
        rate(conn, estrella, Some(3.5), Some(377.0), None);
        rate(conn, duvel, Some(4.2), Some(4.5), Some("2024-11-10"));
        rate(conn, nomad, None, None, None);
        rate(conn, gone, Some(1.0), Some(1.0), Some("2020-01-01"));
    }

    #[test]
    fn totals_count_only_live_rows() {
        let conn = open_in_memory().unwrap();
        dataset(&conn);

        let stats = get(&conn).unwrap();

        assert_eq!(
            stats.totals,
            StatsTotals {
                beers: 4,
                items: 3,
                units: 5,
                photos: 1,
                breweries: 4,
                countries: 2,
                beers_without_items: 2,
            }
        );
    }

    #[test]
    fn breakdowns_by_kind_country_and_family() {
        let conn = open_in_memory().unwrap();
        dataset(&conn);

        let stats = get(&conn).unwrap();

        let kinds: Vec<(ItemKind, i64, i64)> = stats
            .by_kind
            .iter()
            .map(|k| (k.kind, k.count, k.units))
            .collect();
        assert_eq!(
            kinds,
            [
                (ItemKind::Label, 1, 1),
                (ItemKind::Cap, 2, 4),
                (ItemKind::Coaster, 0, 0),
                (ItemKind::Glass, 0, 0),
                (ItemKind::Other, 0, 0),
            ]
        );

        let countries: Vec<(Option<&str>, Option<&str>, i64, i64)> = stats
            .by_country
            .iter()
            .map(|c| (c.country.as_deref(), c.iso2.as_deref(), c.beers, c.items))
            .collect();
        assert_eq!(
            countries,
            [
                (Some("España"), Some("es"), 2, 2),
                (Some("Bélgica"), Some("be"), 1, 1),
                (None, None, 1, 0),
            ]
        );

        let families: Vec<(Option<&str>, i64)> = stats
            .by_style_family
            .iter()
            .map(|f| (f.family.as_deref(), f.count))
            .collect();
        assert_eq!(
            families,
            [(Some("Lager"), 2), (Some("Strong Ale"), 1), (None, 1)]
        );
    }

    #[test]
    fn rating_averages_skip_out_of_range_values() {
        let conn = open_in_memory().unwrap();
        dataset(&conn);

        let stats = get(&conn).unwrap();
        let by_source = |source: &str| {
            stats
                .ratings
                .iter()
                .find(|r| r.source == source)
                .unwrap()
                .clone()
        };

        let mine = by_source("mine");
        assert_eq!(mine.average, Some(3.57));
        assert_eq!((mine.count, mine.out_of_range), (3, 0));
        let ut = by_source("ut");
        assert_eq!(ut.average, Some(4.0));
        assert_eq!((ut.count, ut.out_of_range), (2, 1));
        let ba = by_source("ba");
        assert_eq!((ba.average, ba.count), (None, 0));
        assert_eq!(stats.ratings.len(), 6);
    }

    #[test]
    fn personal_rating_distribution_and_date_ranges() {
        let conn = open_in_memory().unwrap();
        dataset(&conn);

        let stats = get(&conn).unwrap();

        let buckets: Vec<(f64, i64)> = stats
            .mine_distribution
            .iter()
            .map(|b| (b.bucket, b.count))
            .collect();
        assert_eq!(
            buckets,
            [
                (1.0, 0),
                (1.5, 0),
                (2.0, 0),
                (2.5, 0),
                (3.0, 1),
                (3.5, 1),
                (4.0, 1),
                (4.5, 0),
                (5.0, 0)
            ]
        );
        assert_eq!(
            stats.drank_range,
            Some(DateRange {
                from: "2024-03-30".into(),
                to: "2024-11-10".into(),
                count: 2
            })
        );
        assert_eq!(
            stats.acquired_range,
            Some(DateRange {
                from: "2023-05-01".into(),
                to: "2023-05-01".into(),
                count: 1
            })
        );
    }

    #[test]
    fn empty_catalog_has_zero_totals_and_no_ranges() {
        let conn = open_in_memory().unwrap();

        let stats = get(&conn).unwrap();

        assert_eq!(stats.totals.beers, 0);
        assert!(stats.by_country.is_empty());
        assert_eq!(stats.by_kind.len(), 5);
        assert_eq!(stats.acquired_range, None);
        assert_eq!(stats.drank_range, None);
        assert!(stats.ratings.iter().all(|r| r.average.is_none()));
    }
}

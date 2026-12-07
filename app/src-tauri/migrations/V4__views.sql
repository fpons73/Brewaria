-- Statistics views (T4.1). Everything counts only live rows: soft-deleted beers and items,
-- and items of deleted beers, are left out.

CREATE VIEW v_live_beers AS
SELECT b.*, br.name AS brewery_name, br.country_id, c.name AS country_name, c.iso2 AS country_iso2
  FROM beers b
  LEFT JOIN breweries br ON br.id = b.brewery_id
  LEFT JOIN countries c ON c.id = br.country_id
 WHERE b.deleted_at IS NULL;

CREATE VIEW v_live_items AS
SELECT i.*, b.country_id
  FROM items i
  JOIN v_live_beers b ON b.id = i.beer_id
 WHERE i.deleted_at IS NULL;

CREATE VIEW v_collection_stats AS
SELECT
  (SELECT COUNT(*) FROM v_live_beers)                                         AS beers,
  (SELECT COUNT(*) FROM v_live_items)                                         AS items,
  (SELECT COALESCE(SUM(quantity), 0) FROM v_live_items)                       AS units,
  (SELECT COUNT(*) FROM photos p JOIN v_live_items i ON i.id = p.item_id)     AS photos,
  (SELECT COUNT(DISTINCT brewery_id) FROM v_live_beers)                       AS breweries,
  (SELECT COUNT(DISTINCT country_id) FROM v_live_beers)                       AS countries,
  (SELECT COUNT(*) FROM v_live_beers b
    WHERE NOT EXISTS (SELECT 1 FROM v_live_items i WHERE i.beer_id = b.id))   AS beers_without_items;

-- Full-text search over beer name, brewery, country and Colnect codes (H4, T1.6).
-- One FTS row per beer, rowid = beers.id. Diacritics are ignored ("Specialitat" matches "Specialität").

CREATE VIRTUAL TABLE beer_fts USING fts5 (
    beer_name,
    brewery_name,
    country_name,
    colnect_codes,
    tokenize = 'unicode61 remove_diacritics 2'
);

-- SQLite triggers cannot call procedures, so each trigger repeats the refresh query for its scope.

CREATE TRIGGER beers_fts_ai AFTER INSERT ON beers BEGIN
    INSERT INTO beer_fts (rowid, beer_name, brewery_name, country_name, colnect_codes)
    SELECT b.id, b.name, br.name, c.name,
           (SELECT group_concat(i.colnect_code, ' ') FROM items i
             WHERE i.beer_id = b.id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
      FROM beers b
      LEFT JOIN breweries br ON br.id = b.brewery_id
      LEFT JOIN countries c ON c.id = br.country_id
     WHERE b.id = NEW.id;
END;

CREATE TRIGGER beers_fts_au AFTER UPDATE OF name, brewery_id ON beers BEGIN
    DELETE FROM beer_fts WHERE rowid = OLD.id;
    INSERT INTO beer_fts (rowid, beer_name, brewery_name, country_name, colnect_codes)
    SELECT b.id, b.name, br.name, c.name,
           (SELECT group_concat(i.colnect_code, ' ') FROM items i
             WHERE i.beer_id = b.id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
      FROM beers b
      LEFT JOIN breweries br ON br.id = b.brewery_id
      LEFT JOIN countries c ON c.id = br.country_id
     WHERE b.id = NEW.id;
END;

CREATE TRIGGER beers_fts_ad AFTER DELETE ON beers BEGIN
    DELETE FROM beer_fts WHERE rowid = OLD.id;
END;

CREATE TRIGGER breweries_fts_au AFTER UPDATE OF name, country_id ON breweries BEGIN
    DELETE FROM beer_fts WHERE rowid IN (SELECT id FROM beers WHERE brewery_id = NEW.id);
    INSERT INTO beer_fts (rowid, beer_name, brewery_name, country_name, colnect_codes)
    SELECT b.id, b.name, br.name, c.name,
           (SELECT group_concat(i.colnect_code, ' ') FROM items i
             WHERE i.beer_id = b.id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
      FROM beers b
      LEFT JOIN breweries br ON br.id = b.brewery_id
      LEFT JOIN countries c ON c.id = br.country_id
     WHERE b.brewery_id = NEW.id;
END;

CREATE TRIGGER countries_fts_au AFTER UPDATE OF name ON countries BEGIN
    DELETE FROM beer_fts WHERE rowid IN (
        SELECT b.id FROM beers b JOIN breweries br ON br.id = b.brewery_id WHERE br.country_id = NEW.id);
    INSERT INTO beer_fts (rowid, beer_name, brewery_name, country_name, colnect_codes)
    SELECT b.id, b.name, br.name, c.name,
           (SELECT group_concat(i.colnect_code, ' ') FROM items i
             WHERE i.beer_id = b.id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
      FROM beers b
      JOIN breweries br ON br.id = b.brewery_id
      JOIN countries c ON c.id = br.country_id
     WHERE c.id = NEW.id;
END;

CREATE TRIGGER items_fts_ai AFTER INSERT ON items BEGIN
    UPDATE beer_fts SET colnect_codes =
        (SELECT group_concat(i.colnect_code, ' ') FROM items i
          WHERE i.beer_id = NEW.beer_id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
     WHERE rowid = NEW.beer_id;
END;

CREATE TRIGGER items_fts_au AFTER UPDATE OF colnect_code, deleted_at, beer_id ON items BEGIN
    UPDATE beer_fts SET colnect_codes =
        (SELECT group_concat(i.colnect_code, ' ') FROM items i
          WHERE i.beer_id = OLD.beer_id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
     WHERE rowid = OLD.beer_id;
    UPDATE beer_fts SET colnect_codes =
        (SELECT group_concat(i.colnect_code, ' ') FROM items i
          WHERE i.beer_id = NEW.beer_id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
     WHERE rowid = NEW.beer_id;
END;

CREATE TRIGGER items_fts_ad AFTER DELETE ON items BEGIN
    UPDATE beer_fts SET colnect_codes =
        (SELECT group_concat(i.colnect_code, ' ') FROM items i
          WHERE i.beer_id = OLD.beer_id AND i.deleted_at IS NULL AND i.colnect_code IS NOT NULL)
     WHERE rowid = OLD.beer_id;
END;

-- Core catalog schema (03-MODELO-DATOS §2.1-2.5, 2.7).
-- Timestamps are ISO-8601 UTC strings. Enumerations use lowercase English codes.

CREATE TABLE countries (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    name      TEXT NOT NULL COLLATE NOCASE UNIQUE,
    iso2      TEXT UNIQUE,
    flag_path TEXT
);

CREATE TABLE breweries (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    city       TEXT,
    region     TEXT,
    country_id INTEGER REFERENCES countries(id) ON DELETE RESTRICT,
    notes      TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

-- A brewery is unique per country; breweries without country are unique by name.
CREATE UNIQUE INDEX ux_breweries_name_country ON breweries (name COLLATE NOCASE, IFNULL(country_id, 0));
CREATE INDEX idx_breweries_country ON breweries (country_id);

CREATE TABLE beers (
    id            INTEGER PRIMARY KEY,
    name          TEXT NOT NULL,
    brewery_id    INTEGER REFERENCES breweries(id) ON DELETE RESTRICT,
    collaboration TEXT,
    fermentation  TEXT,
    bjcp_style    TEXT,
    family        TEXT,
    style_origin  TEXT,
    label_style   TEXT,
    abv           REAL CHECK (abv IS NULL OR (abv >= 0 AND abv <= 100)),
    ibu           REAL CHECK (ibu IS NULL OR ibu >= 0),
    smr           REAL CHECK (smr IS NULL OR smr >= 0),
    format        TEXT CHECK (format IS NULL OR format IN ('bottle', 'can', 'tap', 'other')),
    volume_ml     INTEGER CHECK (volume_ml IS NULL OR volume_ml > 0),
    glassware     TEXT,
    price         REAL CHECK (price IS NULL OR price >= 0),
    best_before   TEXT,
    drank_at      TEXT,
    rating_rt     REAL,
    rating_ut     REAL,
    rating_ba     REAL,
    rating_avg    REAL,
    rating_mine   REAL CHECK (rating_mine IS NULL OR rating_mine BETWEEN 1 AND 5),
    rating_style  REAL,
    notes         TEXT,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    deleted_at    TEXT
);

CREATE INDEX idx_beers_brewery ON beers (brewery_id);
CREATE INDEX idx_beers_name ON beers (name);
CREATE INDEX idx_beers_deleted ON beers (deleted_at);

CREATE TABLE items (
    id              INTEGER PRIMARY KEY,
    beer_id         INTEGER NOT NULL REFERENCES beers(id) ON DELETE CASCADE,
    kind            TEXT NOT NULL CHECK (kind IN ('label', 'cap', 'coaster', 'glass', 'other')),
    name            TEXT,
    colnect_code    TEXT,
    year            INTEGER,
    quantity        INTEGER NOT NULL DEFAULT 1 CHECK (quantity >= 1),
    condition       TEXT CHECK (condition IS NULL OR condition IN ('mint', 'excellent', 'good', 'fair', 'poor')),
    estimated_value REAL,
    paid_price      REAL,
    acquired_on     TEXT,
    rating          INTEGER CHECK (rating IS NULL OR rating BETWEEN 1 AND 5),
    size_mm         REAL,
    shape           TEXT,
    material        TEXT,
    notes           TEXT,
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    deleted_at      TEXT
);

CREATE INDEX idx_items_beer ON items (beer_id);
CREATE INDEX idx_items_kind ON items (kind);
-- Not unique: the user may force a duplicate row with the same Colnect code (H2).
CREATE INDEX idx_items_colnect ON items (beer_id, kind, colnect_code);

-- The same file (sha256) is stored once on disk but may be attached to several items.
CREATE TABLE photos (
    id         INTEGER PRIMARY KEY,
    item_id    INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    sha256     TEXT NOT NULL,
    rel_path   TEXT NOT NULL,
    thumb_path TEXT,
    mime       TEXT,
    width      INTEGER,
    height     INTEGER,
    bytes      INTEGER,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (item_id, sha256)
);

CREATE INDEX idx_photos_sha256 ON photos (sha256);

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT
);

INSERT INTO settings (key, value) VALUES
    ('backup.retention', '10'),
    ('backup.last_run', NULL),
    ('ui.theme', 'system'),
    ('import.default_mapping', NULL);

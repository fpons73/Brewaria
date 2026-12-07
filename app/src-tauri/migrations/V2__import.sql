-- Import history and per-row errors (03-MODELO-DATOS §2.6).

CREATE TABLE imports (
    id            INTEGER PRIMARY KEY,
    source_file   TEXT NOT NULL,
    source_sha256 TEXT,
    kind          TEXT NOT NULL CHECK (kind IN ('colnect_csv', 'colnect_xlsx', 'collection_xlsx')),
    started_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    finished_at   TEXT,
    rows_total    INTEGER NOT NULL DEFAULT 0,
    rows_created  INTEGER NOT NULL DEFAULT 0,
    rows_updated  INTEGER NOT NULL DEFAULT 0,
    rows_skipped  INTEGER NOT NULL DEFAULT 0,
    rows_failed   INTEGER NOT NULL DEFAULT 0,
    mapping_json  TEXT
);

CREATE TABLE import_errors (
    id           INTEGER PRIMARY KEY,
    import_id    INTEGER NOT NULL REFERENCES imports(id) ON DELETE CASCADE,
    row_number   INTEGER NOT NULL,
    severity     TEXT NOT NULL CHECK (severity IN ('error', 'warning')),
    message      TEXT NOT NULL,
    raw_row_json TEXT
);

CREATE INDEX idx_import_errors_import ON import_errors (import_id);

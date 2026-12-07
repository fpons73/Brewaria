# 03 — Modelo de datos

Motor: **SQLite 3** (rusqlite, `bundled`). Todos los identificadores en inglés snake_case; los valores de enumeración en minúsculas.

## 1. Diagrama entidad–relación

```mermaid
erDiagram
    COUNTRIES ||--o{ BREWERIES : "tiene"
    BREWERIES ||--o{ BEERS : "produce"
    BEERS ||--o{ ITEMS : "tiene piezas"
    ITEMS ||--o{ PHOTOS : "tiene fotos"
    IMPORTS ||--o{ IMPORT_ERRORS : "registra"
    COUNTRIES {
      int id PK
      text name
      text iso2
      text flag_path
    }
    BREWERIES {
      int id PK
      text name
      text city
      int country_id FK
    }
    BEERS {
      int id PK
      text name
      int brewery_id FK
      real abv
      text style
    }
    ITEMS {
      int id PK
      int beer_id FK
      text kind
      text colnect_code
      int quantity
    }
    PHOTOS {
      int id PK
      int item_id FK
      text sha256
      text rel_path
    }
```

## 2. Tablas

### 2.1 `countries`
| Columna | Tipo | Restricción | Nota |
|---|---|---|---|
| `id` | INTEGER | PK AUTOINCREMENT | |
| `name` | TEXT | NOT NULL UNIQUE | "España", "Alemania" |
| `iso2` | TEXT | UNIQUE | "ES", "DE" — enlaza con `Banderas 112x84/<iso2>.png` |
| `flag_path` | TEXT | | ruta relativa opcional |

### 2.2 `breweries`
| Columna | Tipo | Restricción |
|---|---|---|
| `id` | INTEGER | PK |
| `name` | TEXT | NOT NULL |
| `city` | TEXT | `Ciudad` |
| `region` | TEXT | parte tras " - " de `Pais` ("España - Madrid" → `Madrid`) |
| `country_id` | INTEGER | FK `countries(id)` ON DELETE RESTRICT, NULL si la fila no tiene país |
| `notes` | TEXT | |
| `created_at` / `updated_at` | TEXT | NOT NULL, ISO-8601 UTC |

Índice único: `(name COLLATE NOCASE, IFNULL(country_id, 0))`. Si una cervecería ya existe, `region` y `city` solo se rellenan cuando están vacías; nunca se sobrescriben.

**País y región.** La columna `Pais` del Excel mezcla país y región (`España - Madrid`). Al importar se separa por " - ": la primera parte es el país y el resto la región de la cervecería. Las erratas conocidas se corrigen con una tabla de alias (`Inglarerra` → `Inglaterra`).

### 2.3 `beers`
| Columna | Tipo | Nota / mapeo desde `2. Colección.xlsx` |
|---|---|---|
| `id` | INTEGER PK | |
| `name` | TEXT NOT NULL | `Nombre` |
| `brewery_id` | INTEGER FK NULL | `Cervecera` + `Pais` + `Ciudad` (upsert de cervecería y país) |
| `collaboration` | TEXT | `Colaboración` |
| `fermentation` | TEXT | `Fermentación` (Ale / Lager / Espontánea) |
| `bjcp_style` | TEXT | `Estilo BJCP` |
| `family` | TEXT | `Familia` |
| `style_origin` | TEXT | `Origen` (país de origen del estilo) |
| `label_style` | TEXT | `Estilo Etiqueta` |
| `abv` | REAL | `ABV` — normalizado a **porcentaje** (0.056 → 5.6) |
| `ibu` | REAL | `IBU` |
| `smr` | REAL | `SMR` |
| `format` | TEXT NULL | `Formato`: Botella → `bottle`, Lata → `can`, Grifo → `tap`, otro → `other` |
| `volume_ml` | INTEGER | `Volumen` |
| `glassware` | TEXT | `Vajilla` |
| `price` | REAL | `Precio` |
| `best_before` | TEXT (date) | `Fecha Preferente` |
| `drank_at` | TEXT (date) | `Fecha Bebido` |
| `rating_rt` | REAL | `Nota RT` |
| `rating_ut` | REAL | `Nota UT` |
| `rating_ba` | REAL | `Nota BA` |
| `rating_avg` | REAL | `Nota Med.` |
| `rating_mine` | REAL | `Nota Mía` (1–5) |
| `rating_style` | REAL | `Nota Estilo` |
| `notes` | TEXT | nuevas notas |
| `created_at` / `updated_at` | TEXT | |
| `deleted_at` | TEXT NULL | borrado lógico |

Índices: `idx_beers_brewery(brewery_id)`, `idx_beers_name(name)`, `idx_beers_deleted(deleted_at)`.

**Obligatoriedad.** La base de datos solo exige `name`. Cervecería, país y formato son obligatorios en el formulario (H1), pero pueden faltar en la importación: la colección real tiene 1 fila sin cervecería, 8 sin país y 9 sin formato. Se importan con aviso.

**Conversiones al importar** (`app/src-tauri/src/import/collection.rs`):
- `ABV` numérico es una fracción (formato % de Excel) y se guarda en porcentaje redondeado a 2 decimales; `ABV` escrito como texto (`´4`) ya es porcentaje y genera aviso.
- Texto con letras en una columna numérica (`13EBC` en `SMR`) se descarta con aviso; no se adivina la unidad.
- Notas redondeadas a 2 decimales. `Nota Mía` fuera de 1–5 se descarta con aviso.
- Fechas a `YYYY-MM-DD`. Nombres numéricos (`1900`) se guardan como texto.

### 2.4 `items` (piezas)
| Columna | Tipo | Restricción | Nota |
|---|---|---|---|
| `id` | INTEGER PK | | |
| `beer_id` | INTEGER FK | NOT NULL, CASCADE | |
| `kind` | TEXT | CHECK IN `('label','cap','coaster','glass','other')` | etiqueta, chapa, posavasos, cristal, otro |
| `name` | TEXT | | descripción corta de la pieza |
| `colnect_code` | TEXT | | código de catálogo Colnect |
| `year` | INTEGER | | año de la cerveza/pieza |
| `quantity` | INTEGER | NOT NULL DEFAULT 1, CHECK >= 1 | repetidas |
| `condition` | TEXT | CHECK IN `('mint','excellent','good','fair','poor')` | estado de conservación |
| `estimated_value` | REAL | | valor estimado € |
| `paid_price` | REAL | | precio pagado € |
| `acquired_on` | TEXT (date) | | fecha de adquisición |
| `rating` | INTEGER | CHECK BETWEEN 1 AND 5 | valoración personal |
| `size_mm` | REAL | | diámetro/alto en mm |
| `shape` | TEXT | | redonda, cuadrada, ovalada… |
| `material` | TEXT | | metal, papel, cartón… |
| `notes` | TEXT | | |
| `created_at` / `updated_at` | TEXT | | |
| `deleted_at` | TEXT NULL | | |

Índices: `idx_items_beer(beer_id)`, `idx_items_kind(kind)`, `idx_items_colnect(beer_id, kind, colnect_code)`. No es único: H2 permite forzar una pieza repetida. Sin forzar, el repositorio suma la cantidad a la pieza viva con mismo `(beer_id, kind, colnect_code)`.

### 2.5 `photos`
| Columna | Tipo | Restricción |
|---|---|---|
| `id` | INTEGER PK | |
| `item_id` | INTEGER FK | NOT NULL, ON DELETE CASCADE |
| `sha256` | TEXT | NOT NULL, `UNIQUE(item_id, sha256)` — el archivo en disco es único por hash; varias piezas pueden compartirlo (T2.1) |
| `rel_path` | TEXT | NOT NULL, relativa a la carpeta de datos |
| `thumb_path` | TEXT | miniatura 512 px |
| `mime` | TEXT | |
| `width` / `height` | INTEGER | |
| `bytes` | INTEGER | |
| `sort_order` | INTEGER | 0 = portada |
| `created_at` | TEXT | |

### 2.6 `imports` y `import_errors`
| Tabla | Columnas |
|---|---|
| `imports` | `id`, `source_file`, `source_sha256`, `kind` (`colnect_csv` / `colnect_xlsx` / `collection_xlsx`), `started_at`, `finished_at`, `rows_total`, `rows_created`, `rows_updated`, `rows_skipped`, `rows_failed`, `mapping_json` |
| `import_errors` | `id`, `import_id` FK, `row_number`, `severity`, `message`, `raw_row_json` |

### 2.7 `settings`
`key` TEXT PK, `value` TEXT. Claves iniciales: `backup.retention` (10), `backup.last_run`, `ui.theme`, `import.default_mapping`.

## 3. Vistas

`V4__views.sql` define tres vistas que solo ven filas vivas:

- `v_live_beers`: cervezas no borradas con `brewery_name`, `country_id`, `country_name` y `country_iso2`.
- `v_live_items`: piezas no borradas de cervezas vivas, con el `country_id` de su cerveza.
- `v_collection_stats`: una fila con `beers`, `items`, `units` (suma de cantidades), `photos` (de piezas vivas), `breweries` y `countries` (con alguna cerveza viva) y `beers_without_items`.

## 4. Payload de ejemplo

```json
{
  "beer": {
    "id": 42,
    "name": "Schlappeseppel Spezialität",
    "brewery": "Eder & Heylands Brauerei",
    "country": "Alemania",
    "format": "Botella",
    "volumeMl": 330,
    "abv": 5.6,
    "bjcpStyle": "Munich Helles",
    "ratingMine": 4.0
  },
  "items": [
    {
      "id": 118,
      "kind": "cap",
      "colnectCode": "DE-CER-012345",
      "year": 2024,
      "quantity": 2,
      "condition": "excellent",
      "photos": [
        { "id": 900, "relPath": "ab/ab12…f0.webp", "sortOrder": 0 }
      ]
    }
  ]
}
```

## 5. Migraciones

| Versión | Contenido |
|---|---|
| `V1__init.sql` | `countries`, `breweries`, `beers`, `items`, `photos`, `settings` |
| `V2__import.sql` | `imports`, `import_errors` |
| `V3__fts.sql` | tablas virtuales FTS5 y triggers de sincronización |
| `V4__views.sql` | vistas de estadísticas |

Antes de cada migración la app hace copia del `.db` con sufijo `pre-migration-<version>`.

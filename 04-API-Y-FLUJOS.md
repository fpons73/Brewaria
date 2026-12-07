# 04 — API interna y flujos

Brewaria no expone HTTP. El contrato es el **IPC de Tauri**: comandos Rust invocados desde React con `invoke(name, args)`. Todos los DTO usan `camelCase` en JSON (`#[serde(rename_all = "camelCase")]`).

## 1. Convenciones

- Respuesta: el DTO directamente o `{ "ok": true, "data": ... }` cuando hay metadatos.
- Error: `AppError` serializado como `{ "code": "VALIDATION", "message": "...", "details": {...} }`.
- Fechas: `YYYY-MM-DD`; timestamps ISO-8601 UTC.
- Paginación: `{ page: 1, pageSize: 100 }` → `{ items, total, page, pageSize }`.

## 2. Códigos de error

| `code` | HTTP-equivalente | Cuándo |
|---|---|---|
| `VALIDATION` | 400 | Campo obligatorio vacío, tipo inválido, rango fuera de límites |
| `NOT_FOUND` | 404 | Id inexistente o borrado |
| `CONFLICT` | 409 | Unicidad violada (cervecería duplicada, código Colnect repetido) |
| `IO` | 500 | Error de disco, permisos, path inválido |
| `DB` | 500 | Error SQLite (bloqueo, corrupción) |
| `IMPORT` | 422 | Archivo ilegible, codificación desconocida, mapeo incompleto |
| `CANCELLED` | 499 | Operación cancelada por el usuario |
| `READ_ONLY` | 423 | Escritura en una segunda instancia: otra ventana de Brewaria tiene la base abierta |

## 3. Comandos

### 3.1 Cervezas

| Comando | Args | Devuelve |
|---|---|---|
| `list_beers` | `filter: BeerFilter`, `page`, `pageSize` | `Paged<BeerListItem>` |
| `get_beer` | `id: i64` | `BeerDetail` (cerveza + `items`; cada pieza trae `coverThumb` y `photoCount`) |
| `create_beer` | `input: BeerInput` | `BeerDetail` (exige nombre, cervecería, país y formato; la importación no) |
| `update_beer` | `id`, `input: BeerInput` | `BeerDetail` |
| `delete_beer` | `id` | `void` (borrado lógico en cascada) |
| `restore_beer` | `id` | `void` |

```ts
type BeerFilter = {
  text?: string;          // FTS5 sobre nombre, cervecería, país, código Colnect
  countryId?: number;
  breweryId?: number;
  family?: string;
  format?: string;
  kind?: ItemKind;        // solo cervezas con piezas de ese tipo
  hasItems?: boolean;      // true: con piezas; false: sin piezas
  hasPhotos?: boolean;
  includeDeleted?: boolean;
};

type BeerInput = {
  name: string;                 // requerido
  breweryName: string;          // requerido (se hace upsert)
  countryName: string;          // requerido (se hace upsert)
  city?: string;
  fermentation?: string;
  bjcpStyle?: string;
  family?: string;
  styleOrigin?: string;
  labelStyle?: string;
  abv?: number;                 // porcentaje 0–100
  ibu?: number;
  smr?: number;
  format?: 'bottle' | 'can' | 'tap' | 'other';
  volumeMl?: number;
  glassware?: string;
  price?: number;
  bestBefore?: string;
  drankAt?: string;
  ratingRt?: number; ratingUt?: number; ratingBa?: number;
  ratingAvg?: number; ratingMine?: number; ratingStyle?: number;
  notes?: string;
};
```

### 3.2 Piezas

| Comando | Args | Devuelve |
|---|---|---|
| `list_items` | `filter: ItemFilter`, `page`, `pageSize` | `Paged<ItemListItem>` |
| `get_item` | `id` | `ItemDetail` |
| `create_item` | `beerId`, `input: ItemInput`, `forceNew?: bool` | `{ item: ItemDetail, merged: bool }` — mismo código Colnect, tipo y cerveza que una pieza viva suma cantidad (`merged: true`) salvo `forceNew` (H2) |
| `update_item` | `id`, `input: ItemInput` | `ItemDetail` |
| `delete_item` | `id` | `void` |
| `restore_item` | `id` | `void` (`CONFLICT` si su cerveza está en la papelera: se restaura con ella) |

`ItemFilter`: `text` (FTS de la cerveza), `beerId`, `kind`, `countryId`, `condition`, `hasPhotos`. `ItemDetail` = pieza + `photos`. Cada pieza incluye `beerName`, `country`, `countryIso2`, `photoCount` y `coverThumb`.

### 3.2 bis Catálogo y papelera

| Comando | Args | Devuelve |
|---|---|---|
| `list_countries` | — | `{ id, name, iso2, beerCount }[]` (`iso2` es el código de bandera: `es`, `gb-eng`, `gb-wls`…) |
| `list_breweries` | `countryId?` | `{ id, name, countryId, country, region, city, beerCount }[]` |
| `list_families` | — | `string[]` |
| `list_trash` | — | `TrashEntry[]`: cervezas borradas y piezas borradas sueltas (su cerveza sigue viva) |
| `empty_trash` | — | `{ beers, items, photos, filesRemoved }`; borrado definitivo, y los archivos de foto huérfanos se eliminan tras el commit (H3) |

```ts
type ItemInput = {
  kind: 'label' | 'cap' | 'coaster' | 'glass' | 'other';  // requerido
  name?: string;
  colnectCode?: string;
  year?: number;
  quantity?: number;      // >= 1, default 1
  condition?: 'mint' | 'excellent' | 'good' | 'fair' | 'poor';
  estimatedValue?: number;
  paidPrice?: number;
  acquiredOn?: string;
  rating?: number;        // 1–5
  sizeMm?: number;
  shape?: string;
  material?: string;
  notes?: string;
};
```

### 3.3 Fotos

| Comando | Args | Devuelve |
|---|---|---|
| `list_photos` | `itemId` | `Vec<PhotoDto>` (portada primero) |
| `pick_and_add_photos` | `itemId` | `AddPhotosResult { added: PhotoDto[], rejected: { file, message }[] }` (abre diálogo nativo; cancelar no añade nada) |
| `add_photo_from_path` | `itemId`, `path` | `PhotoDto` |
| `reorder_photos` | `itemId`, `orderedIds: Vec<i64>` | `Vec<PhotoDto>` (la lista debe contener exactamente las fotos de la pieza) |
| `list_gallery` | `filter?: { kind?, countryId? }`, `page?`, `pageSize?` (120) | `Paged<GalleryPhoto>`: fotos de piezas y cervezas vivas, más recientes primero, con tipo, cerveza y país |
| `delete_photo` | `id` | `void` (borra archivo y miniatura si quedan huérfanos; la siguiente foto pasa a portada) |
| `get_data_root` | — | ruta absoluta de la carpeta de datos, para construir URLs `asset:` |

Reglas:
- Extensiones `jpg`, `jpeg`, `png`, `webp`, `gif`, `bmp`, `tiff`/`tif` (sin distinguir mayúsculas), máximo 20 MB, y la imagen debe poder decodificarse. Si no, `VALIDATION`.
- Al añadir varias fotos, las inválidas van a `rejected` y no bloquean las demás (caso límite 2 del PRD).
- Se copia el archivo original sin recomprimir a `photos/<2 hex>/<sha256>.<ext>` y se genera la miniatura `photos/<2 hex>/<sha256>.thumb.jpg` (máx. 512 px). Las rutas guardadas son relativas a la carpeta de datos.
- Si el hash ya existe en disco se reutiliza el archivo y solo se crea la fila; la misma foto en la misma pieza devuelve la existente.
- El frontend muestra las fotos con `assetUrl(root, relPath)` de `app/src/lib/photos.ts` (protocolo `asset`, limitado a la carpeta `photos/`).
- En desarrollo (`debug`), la variable `BREWARIA_DATA_DIR` cambia la carpeta de datos; `cargo run --example seed_collection -- <xlsx> <carpeta>` carga la colección en ella hasta que exista el asistente de importación.

### 3.4 Estadísticas

| Comando | Args | Devuelve |
|---|---|---|
| `get_stats` | — | `StatsDto` |

```ts
type DateRange = { from: string; to: string; count: number };
type StatsDto = {
  // Solo filas vivas. Cervecerías y países: los que tienen alguna cerveza viva.
  totals: { beers: number; items: number; units: number; photos: number; breweries: number;
            countries: number; beersWithoutItems: number };          // units = suma de cantidades
  byKind: { kind: ItemKind; count: number; units: number }[];         // los 5 tipos, en orden fijo
  byCountry: { countryId: number | null; country: string | null; iso2: string | null;
               beers: number; items: number }[];                      // de más a menos; sin país al final
  byStyleFamily: { family: string | null; count: number }[];          // sin familia al final
  ratings: { source: 'mine' | 'rt' | 'ut' | 'ba' | 'avg' | 'style'; average: number | null;
             count: number; outOfRange: number }[];                   // media sobre valores 0–5
  mineDistribution: { bucket: number; count: number }[];              // tramos de 0,5 de 1 a 5
  acquiredRange: DateRange | null;                                    // items.acquired_on
  drankRange: DateRange | null;                                       // beers.drank_at
};
```

Las notas fuera de 0–5 (errores de tecleo en el Excel, p. ej. 377 por 3,77) no entran en la media y se cuentan en `outOfRange`.

### 3.5 Importación

| Comando | Args | Devuelve |
|---|---|---|
| `preview_import` | `path` | `ImportPreview` (cabeceras, 5 filas, codificación detectada, mapeo sugerido) |
| `run_import` | `path`, `options: ImportOptions` | `ImportReport`; emite `import-progress` `{ done, total }` |
| `cancel_import` | — | `void`: la importación en curso termina con `CANCELLED` y `ROLLBACK` |
| `list_imports` | — | `Vec<ImportSummary>` |

```ts
type BackupSummary = { fileName: string; path: string; bytes: number; createdAt: string | null };
```

```ts
type ImportKind = 'colnect_csv' | 'colnect_xlsx' | 'collection_xlsx';
// Clave de campo: de cerveza ('name', 'brewery', 'country', 'abv', 'ratingRt'…)
// o de pieza ('kind', 'colnectCode', 'itemName', 'year', 'quantity', 'condition',
// 'estimatedValue', 'paidPrice', 'acquiredOn', 'itemRating', 'sizeMm', 'shape', 'material', 'notes').
type ImportTarget = string;

type ImportPreview = {
  detectedKind: ImportKind;      // .csv → colnect_csv; .xlsx con hoja "DB" → collection_xlsx
  encoding?: string;             // 'UTF-8 (BOM)' | 'UTF-8' | 'Windows-1252' (solo CSV)
  sheet?: string;
  columns: string[];
  sampleRows: string[][];        // 5 filas
  rowsTotal: number;
  suggestedMapping: (ImportTarget | null)[];  // una entrada por columna, en orden
};

type ImportOptions = {
  mapping: (ImportTarget | null)[];  // una entrada por columna; null = ignorar
  mode: 'merge' | 'replace';
  defaultKind?: ItemKind;            // tipo de pieza para filas sin columna Tipo
};

type ImportReport = {
  importId: number;
  detectedKind: ImportKind;
  rowsTotal: number; rowsCreated: number; rowsUpdated: number;
  rowsSkipped: number; rowsFailed: number;
  beersTrashed: number;              // solo en modo replace
  errors: { row: number; severity: 'error' | 'warning'; message: string }[];
  ignoredColumns: string[];
};
```

Reglas:

- El mapeo debe incluir `name` o `itemName` y no repetir un campo; si no, `VALIDATION`.
- Sin columnas de pieza ni `defaultKind`, cada fila crea una cerveza (la colección real repite nombre y cervecería a propósito).
- Con columnas de pieza, cada fila es una pieza: si hay una pieza viva con el mismo tipo y `colnectCode`, se actualizan los campos presentes en el archivo (`rowsUpdated`); si no, se busca la cerveza viva por nombre (y cervecería si viene) y se crea la pieza, creando la cerveza si no existe.
- Código Colnect repetido en el archivo: gana la última fila; las anteriores cuentan como `rowsSkipped` con aviso.
- `replace` manda antes a la papelera todo el catálogo vivo (recuperable desde la Papelera).
- Las notas externas fuera de 0–5, la nota propia fuera de 1–5 y los valores no convertibles se descartan con aviso; la fila se importa.
- Filas sin nombre o que no pasan la validación: error con número de fila real; se omiten y el resto se confirma.

### 3.6 Backup, exportación y ajustes

| Comando | Args | Devuelve |
|---|---|---|
| `run_backup` | `manual: boolean` | `BackupSummary \| null` (automático: `null` si el último tiene menos de 24 h o la instancia es de solo lectura) |
| `list_backups` | — | `BackupSummary[]`, más reciente primero |
| `pick_backup_file` | — | `BackupSummary \| null` (diálogo para un ZIP fuera de la carpeta de backups) |
| `restore_backup` | `path` | comprueba el ZIP, lo prepara en `restore-staging/` y reinicia la app (la UI pide confirmación antes) |
| `export_catalog` | `format: 'csv' \| 'xlsx'`, `filter?: BeerFilter`, `path?` | `ExportResult { path, rows, items } \| null` (sin `path` abre el diálogo de guardar; cancelar devuelve `null`) |
| `export_import_errors` | `importId`, `path?` | `string \| null` (ruta del CSV de errores y avisos) |
| `get_settings` | — | `SettingsDto { backupRetention, backupLastRun, uiTheme }` |
| `get_app_info` | — | `AppInfo { version, schemaVersion, readOnly, restoredFrom, startupWarning, paths }` |
| `set_setting` | `key: 'backup.retention' \| 'ui.theme'`, `value` | `SettingsDto` (retención 1–100; tema `light`/`dark`/`system`) |
| `open_data_folder` | `which: 'data' \| 'photos' \| 'backups'` | `void` |

Exportación: solo cervezas vivas. CSV en UTF-8 con BOM, separador `;` y decimales con coma, con las cabeceras de la colección (`Pais` como "País - Región"), para abrirlo en Excel en español y poder volver a importarlo. XLSX con la hoja `DB` (mismas columnas; ABV como porcentaje y fechas como fecha) y la hoja `Piezas` (cerveza, cervecera y los campos de la pieza).

## 4. Flujos detallados

### 4.1 Alta de pieza con foto

```mermaid
sequenceDiagram
    participant U as Usuario
    participant R as React
    participant T as Tauri
    participant S as ItemService
    participant D as SQLite
    participant F as Disco
    U->>R: rellena formulario + adjunta foto
    R->>T: invoke("create_item", {beerId, input})
    T->>S: validar(input)
    S->>D: BEGIN / INSERT item
    S->>F: copiar foto (sha256) + miniatura
    S->>D: INSERT photo
    S->>D: COMMIT
    S-->>R: ItemDetail
    R-->>U: pieza visible con portada
```

### 4.2 Backup automático

1. Al arrancar, `get_settings` devuelve `backup.last_run`.
2. Si no existe o tiene más de 24 h → `run_backup`.
3. `VACUUM INTO` a un temporal, ZIP con `photos/`, nombre `brewaria-YYYYMMDDTHHMMSS.zip` (hora local). Se escribe como `.zip.part` y se renombra al terminar: un fallo (disco lleno) no deja un ZIP roto ni toca los anteriores.
4. Se actualiza `backup.last_run` y se purgan backups hasta `backup.retention`.
5. Fallo → aviso no bloqueante en la barra inferior; la app sigue funcionando.

### 4.4 Segunda instancia

La instancia que arranca primero bloquea `brewaria.lock`. Otra instancia abre la base en solo lectura, no migra ni hace backups, y cualquier escritura devuelve `READ_ONLY`; la UI muestra un banner persistente.

### 4.3 Restauración

1. Ajustes → Backups → elegir ZIP → confirmación con la fecha y el tamaño.
2. `restore_backup` descomprime el ZIP en `restore-staging/` y comprueba que trae `brewaria.db` y que pasa `PRAGMA integrity_check`; si no, error y no cambia nada.
3. Se reinicia la app. Al arrancar, antes de abrir la base, `brewaria.db` y `photos/` actuales se mueven a `restore-<ts>/` y se colocan los del backup. Se vuelve a ejecutar `integrity_check`; si falla, se deshace y se avisa.

## 5. Matriz de validaciones

| Campo | Regla | Error |
|---|---|---|
| `name` (cerveza) | 1–200 caracteres | `VALIDATION` |
| `abv` | 0–100 | `VALIDATION` |
| `quantity` | entero ≥ 1 | `VALIDATION` |
| `rating` | 1–5 | `VALIDATION` |
| `colnectCode` | `^[A-Z]{2}-[A-Z]{3}-\d+$` (aviso, no bloquea) | `VALIDATION` (warning) |
| foto | extensión permitida, ≤ 20 MB | `IO` |
| path externo | debe existir y ser legible | `IO` |

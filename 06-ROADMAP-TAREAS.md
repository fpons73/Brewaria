# 06 — Roadmap y tareas

Cada tarea es atómica y verificable. Una tarea se marca hecha solo con evidencia real (test, comando o captura).

## Fase 0 — Andamiaje (≈ 1 día)

| ID | Tarea | Verificación |
|---|---|---|
| T0.1 | `pnpm create tauri-app` con plantilla React/TS en `app/` | `pnpm tauri dev` abre ventana |
| T0.2 | Configurar Tailwind 4 + shadcn/ui y tema claro/oscuro | Página de prueba con botón estilizado |
| T0.3 | Estructura de carpetas del frontend (`routes/`, `features/`, `lib/`) | `tsc --noEmit` limpio |
| T0.4 | `rusqlite` bundled + `refinery` + `AppError` serializable | `cargo test` con test de apertura en memoria |
| T0.5 | Resolución de rutas de datos (`%APPDATA%\com.fpons.brewaria`) y creación de carpetas | Test Rust que verifica que existen `photos/` y `backups/` |
| T0.6 | Copiar `Banderas 112x84/` a `app/src/assets/flags/` | Las 200+ banderas presentes |

## Fase 1 — Base de datos y modelos (≈ 3 días)

| ID | Tarea | Verificación |
|---|---|---|
| T1.1 | Migración `0001_init.sql` (countries, breweries, beers, items, photos, settings) | `cargo test` migración sobre `:memory:` |
| T1.2 | Structs serde `BeerDto`, `ItemDto`, `PhotoDto` con `rename_all="camelCase"` | Test de serialización JSON |
| T1.3 | Repositorio de cervezas (INSERT/SELECT/UPDATE/soft-delete) | Test con 3 cervezas y filtro por país |
| T1.4 | Repositorio de piezas con upsert por `colnect_code` | Test: dos altas del mismo código suman cantidad |
| T1.5 | Upsert de cervecería y país | Test de unicidad `(name, country_id)` |
| T1.6 | Migración `0003_fts.sql` + búsqueda FTS5 | Test de búsqueda "Heineken" devuelve 1 |
| T1.7 | Lector XLSX con `calamine` (adelantado desde la Fase 5) | Test que lee `Docs/2. Colección.xlsx`: 1.184 filas × 25 columnas |
| T1.8 | Validar el esquema contra la colección real: cada una de las 25 columnas tiene destino en `03-MODELO-DATOS.md §2.3` o se descarta explícitamente | Test que carga las 1.184 filas en `:memory:` sin errores de tipo ni de unicidad |
| T1.9 | Migración `0002_import.sql` (`imports`, `import_errors`) | `cargo test` migración sobre `:memory:` |

> `Docs/` no se sube al repositorio. Los tests que usan `Docs/2. Colección.xlsx` se marcan `#[ignore]` y se ejecutan en local con `cargo test -- --ignored`.

## Fase 2 — Fotos y ficheros (≈ 2 días)

| ID | Tarea | Verificación |
|---|---|---|
| T2.1 | Servicio de fotos: hash SHA-256, sharding `ab/`, copia y miniatura 512 px | Test con 2 imágenes iguales → 1 archivo, 2 filas |
| T2.2 | Validación de extensión y tamaño | Test que rechaza `.txt` y archivo de 25 MB |
| T2.3 | Comandos `pick_and_add_photos`, `reorder_photos`, `delete_photo` | Test de integración con rutas temporales |
| T2.4 | Borrado de archivo huérfano | Test: borrar foto compartida no borra el archivo |
| T2.5 | Protocolo `asset` para servir imágenes a la UI | Galería muestra imagen real |

## Fase 3 — CRUD y listados (≈ 5 días)

| ID | Tarea | Verificación |
|---|---|---|
| T3.1 | Comandos `list_beers`/`get_beer`/`create_beer`/`update_beer`/`delete_beer` | `cargo test` + prueba manual en UI |
| T3.2 | Comandos equivalentes de piezas | Idem |
| T3.3 | Pantalla Lista de cervezas con `FilterBar` y `DataTable` | Filtro por país + texto cambia resultados |
| T3.4 | Formulario Nueva/Editar cerveza (sheet) con validación | No guarda sin nombre/cervecería/país/formato |
| T3.5 | Detalle de cerveza con pestañas y grid de piezas | Navegación completa |
| T3.6 | Detalle de pieza con galería y formulario | Reordenar fotos persiste |
| T3.7 | Papelera con restaurar y vaciar | Restaurar devuelve la fila y sus piezas |
| T3.8 | `CountryBadge` con banderas reales | España muestra `es.png` |

## Fase 4 — Estadísticas (≈ 1 día)

| ID | Tarea | Verificación |
|---|---|---|
| T4.1 | Migración `0004_views.sql` + comando `get_stats` con agregados SQL | Test con dataset fijo → números esperados |
| T4.2 | Panel con KPIs, donut, barras por país y familias | Datos coinciden con la BD |
| T4.3 | Distribución de notas y rango de fechas | Idem |

## Fase 5 — Importación y exportación (≈ 4 días)

| ID | Tarea | Verificación |
|---|---|---|
| T5.1 | Lector CSV con detección de BOM/UTF-8/1252 | Test con CSV en ambos encodings |
| T5.3 | `preview_import` + mapeo sugerido | Devuelve 25 columnas y 5 filas de muestra |
| T5.4 | `run_import` transaccional con informe | Importar la colección real y contar filas creadas; cancelar a mitad deja la BD intacta |
| T5.5 | Errores registrados en `import_errors` | CSV con 3 filas inválidas → 3 errores con número de fila |
| T5.6 | Asistente de importación de 3 pasos | Flujo completo con el xlsx real |
| T5.7 | `export_catalog` a CSV (UTF-8 BOM) y XLSX | Abrir en Excel y ver acentos correctos |
| T5.8 | Importación de Colnect (CSV) con código de catálogo | Pieza creada con `colnect_code` y cantidad |

## Fase 6 — Backup, ajustes y pulido (≈ 4 días)

| ID | Tarea | Verificación |
|---|---|---|
| T6.1 | `run_backup` (VACUUM INTO + ZIP + fecha) | ZIP abierto contiene `.db` y `photos/` |
| T6.2 | Backup automático al arranque con retención | 11 backups → quedan 10 |
| T6.3 | `restore_backup` con confirmación e `integrity_check` | Restaurar y ver los datos anteriores |
| T6.4 | Pantalla Ajustes con rutas y backups | Abrir carpeta de datos desde la UI |
| T6.5 | Búsqueda global `Ctrl+K` | Encuentra cerveza y pieza |
| T6.6 | Estados de error, toasts y banners (solo lectura) | Simular base bloqueada |
| T6.7 | Accesibilidad, atajos y tema oscuro | Navegación completa con teclado |
| T6.8 | Instalador NSIS y `pnpm tauri build` | Instalar en un equipo limpio y arrancar |

## Criterios de cierre de la v1

- [ ] Todas las fases con sus verificaciones evidenciadas.
- [ ] Importada la colección real (1.184 cervezas) sin pérdida de datos.
- [ ] Backup y restauración probados de extremo a extremo.
- [ ] `cargo test`, `cargo clippy -D warnings` y `pnpm test` en verde.
- [ ] Instalador generado e instalado en Windows 11 limpio.

## Estimación total

≈ 20 días de trabajo efectivo para la v1. El margen frente a una suma ajustada está en el asistente de importación (mapeo editable) y en la restauración de backups.

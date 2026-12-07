# Fase 5 — Importación y exportación

Objective: roadmap Phase 5 (T5.1, T5.3–T5.8). Branch: `main`, one commit per work unit. Runners: `cargo test`, `pnpm test`, `tsc`.

## Specs

- S1 (T5.1) Lector CSV con detección de BOM/UTF-8/1252 — "Test con CSV en ambos encodings"
- S2 (T5.3) `preview_import` + mapeo sugerido — "Devuelve 25 columnas y 5 filas de muestra"
- S3 (T5.4) `run_import` transaccional con informe — "Importar la colección real y contar filas creadas; cancelar a mitad deja la BD intacta"
- S4 (T5.5) Errores registrados en `import_errors` — "CSV con 3 filas inválidas → 3 errores con número de fila"
- S5 (T5.6) Asistente de importación de 3 pasos — "Flujo completo con el xlsx real"
- S6 (T5.7) `export_catalog` a CSV (UTF-8 BOM) y XLSX — "Abrir en Excel y ver acentos correctos"
- S7 (T5.8) Importación de Colnect (CSV) con código de catálogo — "Pieza creada con `colnect_code` y cantidad"
- PRD H6: "Si el usuario la cancela o falla algo que no es de una fila (lectura del archivo, disco, BD), se hace `ROLLBACK` y no queda nada importado." / "Si una fila no pasa la validación, se omite, se registra en `import_errors` y el resto de filas válidas se confirma (`COMMIT`)."
- PRD edge 3: "Importación con columnas desconocidas → se ignoran y se listan en el informe." Edge 4: "Código Colnect duplicado en el CSV → última fila gana, se avisa." Edge 8: "CSV se exporta en UTF-8 con BOM para Excel."

## Tasks

| ID | Specs | Route | Status | Commit |
|---|---|---|---|---|
| P5.1 | S1–S4, S7 backend import (CSV reader, mapping, run/cancel, errors, Colnect) | inline | done | feat(import) |
| P5.2 | S6 export CSV/XLSX | inline | done | feat(export) |
| P5.3 | S5 wizard + export UI | inline | done | feat(import-ui) |

## Log

- L1 (2026-12-07): "Sí, Fase 5"
- L2: The real collection has 22 name+brewery repeats (8 also same format/volume). Decision (assumption, no data loss): collection rows always create a beer; merge/update applies only to items by Colnect code; `replace` sends the current catalog to the trash first.
- L3: External ratings outside 0–5 are dropped on import with a warning (6 rows in the real file).
- L4: P5.1 done. `cargo test`: 97 passed; ignored real-collection run: 1183 created, 0 failed. Contract change: mapping is an array (one entry per column) inside `options`, plus `defaultKind`, `cancel_import` and `import-progress`; 04 §3.5 updated.
- L5: P5.2 done. CSV and XLSX round trips re-import with identical beer fields; `cargo test`: 102 passed.
- L6: P5.3 done. Wizard checked in the browser pane with a mocked backend (file → mapping → result). Added a client rule: item rows need a type column or a default type. `pnpm test`: 29 passed; `tsc -b` clean. Pending for the user: S5 "Flujo completo con el xlsx real" in the real window (backend path proven by the ignored real-collection test: 1183 created).

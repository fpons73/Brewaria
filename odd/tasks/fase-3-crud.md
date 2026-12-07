# Fase 3 — CRUD y listados

Objective: roadmap Phase 3 (T3.1–T3.8). Branch: `main` (phase commits, as in phases 0–2). Delivery: one commit per work unit. Runners: `cargo test`, `pnpm test` (vitest), `tsc`.

## Specs

- S1 (T3.1) Comandos `list_beers`/`get_beer`/`create_beer`/`update_beer`/`delete_beer` — `cargo test` + prueba manual en UI
- S2 (T3.2) Comandos equivalentes de piezas — Idem
- S3 (T3.3) Pantalla Lista de cervezas con `FilterBar` y `DataTable` — "Filtro por país + texto cambia resultados"
- S4 (T3.4) Formulario Nueva/Editar cerveza (sheet) con validación — "No guarda sin nombre/cervecería/país/formato"
- S5 (T3.5) Detalle de cerveza con pestañas y grid de piezas — "Navegación completa"
- S6 (T3.6) Detalle de pieza con galería y formulario — "Reordenar fotos persiste"
- S7 (T3.7) Papelera con restaurar y vaciar — "Restaurar devuelve la fila y sus piezas"
- S8 (T3.8) `CountryBadge` con banderas reales — "España muestra `es.png`"

## Tasks

| ID | Specs | Route | Status | Commit |
|---|---|---|---|---|
| P3.1 | S1, S2, S7, S8 backend (commands, trash, country codes) | inline | in progress | |
| P3.2 | S3–S8 frontend (router, layout, screens) | inline | pending | |

## Log

- L1 (2026-12-07): "Sí, Fase 3"
- L2: Flags: `en_*`, `ww_*`, `WW.png` are identical England flags; `zz_*`, `zz-wls.png` identical Wales flags. Renamed to `gb-eng.png` / `gb-wls.png`; no Scotland flag (falls back to no flag).

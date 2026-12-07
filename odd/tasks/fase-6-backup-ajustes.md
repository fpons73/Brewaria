# Fase 6 — Backup, ajustes y pulido

Objective: roadmap Phase 6 (T6.1–T6.8) plus the `/gallery` screen of 05-UI-UX §2.5, still a placeholder. Branch: `main`, one commit per work unit. Runners: `cargo test`, `cargo clippy`, `pnpm test`, `tsc -b`.

## Specs

- S1 (T6.1) `run_backup` (VACUUM INTO + ZIP + fecha) — "ZIP abierto contiene `.db` y `photos/`"
- S2 (T6.2) Backup automático al arranque con retención — "11 backups → quedan 10". PRD H7: "Backup automático al abrir la app si el último tiene más de 24 h." / "Retención configurable de los últimos N backups (por defecto 10)."
- S3 (T6.3) `restore_backup` con confirmación e `integrity_check` — "Restaurar y ver los datos anteriores". 04 §4.3: "Se cierra la conexión SQLite, se renombra la carpeta actual a `restore-<ts>`, se descomprime." / "Se reinicia la app; en el arranque se ejecuta `PRAGMA integrity_check`."
- S4 (T6.4) Pantalla Ajustes con rutas y backups — "Abrir carpeta de datos desde la UI". 05 §2.8: "Pestañas: Datos (rutas, abrir carpeta), Backups (lista, crear, restaurar, retención), Exportar, Apariencia (tema), Acerca de (versión, esquema)."
- S5 (T6.5) Búsqueda global `Ctrl+K` — "Encuentra cerveza y pieza"
- S6 (T6.6) Estados de error, toasts y banners (solo lectura) — "Simular base bloqueada". 05: "Banner persistente: \"Otra instancia tiene la base abierta: modo solo lectura\"" / "Backup fallido | Aviso en barra inferior, no bloqueante". PRD edge 6: "Disco lleno durante un backup → se conserva el ZIP anterior y se muestra error."
- S7 (T6.7) Accesibilidad, atajos y tema oscuro — "Navegación completa con teclado". Atajos 05 §5: `Ctrl+K`, `Ctrl+N`, `Ctrl+Shift+N`, `Ctrl+I`, `Ctrl+B`, `Esc`.
- S8 (T6.8) Instalador NSIS y `pnpm tauri build` — "Instalar en un equipo limpio y arrancar"
- S9 (05 §2.5) Galería: "Grid de miniaturas con filtro por tipo y país; clic abre visor con navegación por teclado."

## Tasks

| ID | Specs | Route | Status | Commit |
|---|---|---|---|---|
| P6.1 | S1–S3, S6 backend: settings, backup, retention, restore staging, read-only lock | inline | done | feat(backup) |
| P6.2 | S4, S6 UI: Ajustes page, auto backup + status bar, read-only banner | inline | done | feat(settings) |
| P6.3 | S5, S7 global search, shortcuts, a11y pass | inline | done | feat(search) |
| P6.4 | S9 gallery | inline | done | feat(gallery) |
| P6.5 | S8 installer build | inline | done (build only; clean-PC install pending user) | this commit |

## Log

- L1 (2026-12-07): "Sí, Fase 6"
- L2 Design: restore never moves open files. `restore_backup` validates the ZIP (has `brewaria.db`, `PRAGMA integrity_check` = ok on the extracted copy) into `restore-staging/`, then restarts; at startup, before opening the DB, the current `brewaria.db` + `photos/` move to `restore-<ts>/` and the staged copy takes their place. Backup names use seconds (`brewaria-YYYYMMDDTHHMMSS.zip`) so manual backups in the same minute do not collide. Read-only: an exclusive lock on `brewaria.lock`; a second instance opens SQLite read-only, skips migrations and backups, and writes fail with `READ_ONLY`. Auto backup is triggered by the frontend at startup (`run_backup` with `manual: false` returns `null` when not due). Assumption: gallery included because 05 §2.5 specifies it and its placeholder points to Phase 6.
- L3: P6.1 done. Tests: ZIP has `brewaria.db` + `photos/`; 11 backups → 10; failed backup keeps previous ZIP and `last_run`; restore round trip and undo; second instance read-only with `READ_ONLY` writes. `cargo test`: 117 passed. New dependency `zip` 9.9 (deflate only).
- L4: P6.2 done. Ajustes (Datos/Backups/Exportar/Apariencia/Acerca de), auto backup once per session from the layout, failures only in the status bar with Reintentar, read-only banner, restore toast. Theme is a shared store (header toggle + Apariencia) also saved to `ui.theme`. `pnpm test`: 36 passed; checked in the browser pane with a mocked backend.
- L5: P6.3 done. Ctrl+K search dialog (combobox + listbox, arrows/Enter/Esc), global shortcuts, skip link to `main`, Spanish sr-only labels, `aria-keyshortcuts`. Ctrl+Shift+N only works on a beer page (items belong to a beer). `pnpm test`: 41 passed; dark mode checked in the browser pane.
- L6: P6.4 done. `list_gallery(filter{kind,countryId}, page, pageSize)` returns live photos newest first; gallery grid with filters, "Cargar más", viewer with ←/→ and a link to the item. Tests: Rust gallery query (live-only, filters, paging); vitest viewer navigation. `pnpm test`: 42 passed.

- L7 (2026-12-07): `pnpm tauri build` exit 0; NSIS installer `app/src-tauri/target/release/bundle/nsis/Brewaria_0.1.0_x64-setup.exe` (4.60 MiB). Install on a clean machine not verified (user step).

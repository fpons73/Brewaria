# 02 — Arquitectura

## 1. Stack

| Capa | Elección | Motivo |
|---|---|---|
| Shell de escritorio | **Tauri 2** | Binario ligero (~8 MB), usa WebView2 nativo de Windows 11, acceso a FS y SQLite desde Rust |
| UI | **React 19 + TypeScript** con **Vite** | Ecosistema maduro, tipado estricto, HMR rápido |
| Estado / datos | **TanStack Query** + **Zustand** (solo estado UI) | Cache e invalidación de consultas en el cliente; estado global mínimo |
| Estilos | **Tailwind CSS 4** + **shadcn/ui** | Componentes accesibles, sin dependencia de un runtime de CSS pesado |
| Gráficas | **HTML + CSS propio** | Barras simples, sin dependencia; accesibles y con tema claro/oscuro (Recharts descartado en la Fase 4) |
| Backend | **Rust** en el proceso de Tauri | Acceso a disco, ZIP, hash e importación fuera del hilo de UI |
| Base de datos | **SQLite** vía **rusqlite** (feature `bundled`) | Un solo archivo, transaccional, cero servidores |
| Migraciones | **refinery** (SQL embebido al binario) | Esquema versionado desde el arranque |
| Importación | `csv`, `calamine` (xlsx), `encoding_rs` | CSV con BOM/1252 y Excel sin Office instalado |
| Imágenes | `image`, `sha2` | Miniatura + hash de deduplicación |
| Backup | `zip`, `chrono` | ZIP fechado de base de datos + fotos |
| Tests | `cargo test` + `vitest` + `playwright` (opcional) | Unitarios Rust, componentes React, humo E2E |

## 2. Estructura de directorios

```text
C:\Proyectos\Brewaria\
├── 00-README.md ... 06-ROADMAP-TAREAS.md     # esta documentación
├── Docs\                                    # material de referencia del usuario (xlsx, pdf)
├── Banderas 112x84\                         # banderas por país (ISO-2)
├── app\                                     # proyecto de código
│   ├── package.json
│   ├── vite.config.ts
│   ├── src\                                 # frontend React/TS
│   │   ├── main.tsx
│   │   ├── App.tsx
│   │   ├── routes\                          # pantallas
│   │   ├── components\                      # UI reutilizable (shadcn + propios)
│   │   ├── features\                        # beers, items, photos, stats, import, settings
│   │   ├── lib\
│   │   │   ├── ipc.ts                      # wrapper tipado de invoke()
│   │   │   ├── queries.ts                  # hooks de TanStack Query
│   │   │   └── types.ts                    # tipos espejo de los DTO Rust
│   │   └── assets\flags\                   # Banderas copiadas en build (112x84)
│   └── src-tauri\
│       ├── Cargo.toml
│       ├── tauri.conf.json
│       ├── capabilities\default.json       # permisos mínimos
│       ├── migrations\                     # V1__init.sql, V2__... (formato de refinery)
│       └── src\
│           ├── lib.rs                     # builder + registro de comandos
│           ├── db.rs                      # pool/connection, pragmas, migraciones
│           ├── models.rs                  # structs serde
│           ├── commands\                  # beers.rs, items.rs, photos.rs, stats.rs,
│           │                              # import.rs, backup.rs, settings.rs
│           ├── services\                  # lógica de negocio pura (testeable)
│           └── error.rs                   # AppError -> serializable
└── dist\                                   # artefacto instalador (generado)
```

## 3. Ubicación de los datos en tiempo de ejecución

```text
%APPDATA%\com.fpons.brewaria\
├── brewaria.db          # SQLite (WAL)
├── brewaria.db-wal
├── photos\
│   └── ab\abcd1234….jpg     # original sin recomprimir + abcd1234….thumb.jpg; shard = 2 primeros hex del hash
└── backups\
    └── brewaria-2026-02-14T1830.zip
```

Configuración SQLite al abrir: `journal_mode=WAL`, `foreign_keys=ON`, `synchronous=NORMAL`, `busy_timeout=5000`.

## 4. Decisiones de arquitectura

| ID | Decisión | Alternativas descartadas | Razón |
|---|---|---|---|
| ADR-01 | Tauri 2 en lugar de Electron | Electron | Binario y RAM mucho menores; WebView2 ya está en Win11 |
| ADR-02 | SQLite embebido | JSON plano, IndexedDB | Consultas relacionales, transacciones, 1.183+ filas sin problema |
| ADR-03 | Fotos en disco con hash, ruta en BD | BLOB en SQLite | Backup incremental más pequeño, no infla la BD, permite deduplicación |
| ADR-04 | Lógica de negocio en Rust (`services`) y no solo en el frontend | Todo en TS | Importación, hash y ZIP necesitan disco real; testeable con `cargo test` |
| ADR-05 | Un solo comando `import_colnect` transaccional por archivo | Importar fila a fila desde la UI | Atomicidad y rendimiento |
| ADR-06 | Borrado lógico con papelera | Borrado físico | Colección irrecuperable a mano |
| ADR-07 | `brewery_id` como entidad propia | Texto libre repetido | Agrupa y filtra por cervecería; evita erratas |
| ADR-08 | Países como tabla con ISO-2 y bandera | Enum fijo | Permite importar países nuevos desde Colnect |

## 5. Flujo de datos

```mermaid
flowchart LR
    subgraph UI["Frontend React"]
      P[Pantallas] --> Q[TanStack Query]
    end
    Q -->|invoke| C["Comandos Tauri (Rust)"]
    C --> S[Servicios]
    S --> D[(SQLite)]
    S --> F[("photos\\<hash>")]
    S --> B[("backups\\*.zip")]
    I[CSV / XLSX] -->|import_colnect| C
    C -->|DTO serde| Q
```

### 5.1 Ciclo de una consulta

```mermaid
sequenceDiagram
    participant U as Usuario
    participant R as React
    participant T as Tauri IPC
    participant S as Service
    participant DB as SQLite
    U->>R: filtra por país = España
    R->>T: invoke("list_beers", {filter})
    T->>S: list_beers(filter)
    S->>DB: SELECT ... WHERE ...
    DB-->>S: filas
    S-->>T: Vec<BeerDto>
    T-->>R: JSON
    R-->>U: tabla actualizada
```

### 5.2 Importación

```mermaid
flowchart TD
    A[Elegir archivo] --> B[Detectar formato y codificación]
    B --> C[Leer cabeceras + 5 filas de muestra]
    C --> D[UI: mapear columnas]
    D --> E[Validar mapeo mínimo]
    E --> F[BEGIN TRANSACTION]
    F --> G[Por fila: validar + upsert brewery, beer, item]
    G -->|fila inválida| J[Registrar en import_errors y omitir fila]
    J --> G
    G --> K{Cancelado o error de archivo/disco/BD?}
    K -->|sí| L[ROLLBACK: nada importado]
    K -->|no| I[COMMIT filas válidas + informe]
```

## 6. Seguridad y permisos

- Tauri capabilities mínimas: `dialog:open`, `dialog:save`, `fs` limitado a las rutas de datos, `shell` deshabilitado.
- Sin `allowlist` de red en v1.
- CSP estricta: `default-src 'self'; img-src 'self' asset: http://asset.localhost data:`.
- Todo path recibido del frontend se resuelve y se valida contra la raíz de datos (anti path traversal).

## 7. Rendimiento

- Índices FTS5 sobre `beers.name`, `breweries.name`, `items.name`, `items.colnect_code`.
- Miniaturas generadas al añadir cada foto (máx. 512 px) y servidas por el protocolo `asset`.
- Listados paginados de 100 en 100.
- Importación por lotes de 500 filas dentro de la transacción.

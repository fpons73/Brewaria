# Brewaria

Aplicación de escritorio para Windows 11 para llevar el catálogo personal de **etiquetas, chapas y posavasos de cerveza** junto al registro de **cervezas probadas**.

| Campo | Valor |
|---|---|
| Nombre | Brewaria |
| Plataforma | Windows 11 (desktop, local, offline, monousuario) |
| Stack | Tauri 2 + React/TypeScript + SQLite |
| Idioma de la UI | Español |
| Repositorio | `C:\Proyectos\Brewaria` |
| Estado | v1 especificada, pendiente de implementación |

## Problema que resuelve

Hoy la colección vive en una hoja de cálculo (`Docs/2. Colección.xlsx`, 1.183 cervezas × 25 columnas) sin fotos, sin piezas físicas asociadas (etiqueta / chapa / posavasos) y sin búsquedas rápidas. Brewaria convierte esa hoja en una base de datos relacional con imágenes, filtros y estadísticas.

## Alcance de la v1

Incluido:

- Catálogo de cervezas/ediciones con sus atributos de cata y estilo.
- Piezas coleccionables (etiqueta, chapa, posavasos) colgando de cada cerveza.
- Varias fotos por pieza, en disco, referenciadas desde SQLite.
- Alta, edición, borrado lógico y búsqueda/filtros.
- Estadísticas de la colección (por país, cervecería, tipo de pieza, estilo, notas).
- Importación desde CSV/Excel exportado de Colnect (código de catálogo incluido).
- Copia de seguridad automática (base de datos + fotos en un ZIP fechado).
- Exportación del catálogo a CSV/Excel.

Fuera de la v1:

- Multiusuario, sincronización en la nube o acceso web.
- Raspado automático de Colnect por URL.
- Listas de intercambio/venta entre coleccionistas.
- Versión móvil.

## Mapa de documentos

| Documento | Contenido |
|---|---|
| `01-PRD.md` | Problema, historias de usuario, requisitos funcionales y no funcionales, casos límite |
| `02-ARQUITECTURA.md` | Stack, estructura de directorios, decisiones técnicas, flujos de datos |
| `03-MODELO-DATOS.md` | Esquema SQLite, tablas, tipos, índices, relaciones y mapeo desde la hoja actual |
| `04-API-Y-FLUJOS.md` | Comandos Tauri (IPC), contratos de entrada/salida, errores, flujos de importación y backup |
| `05-UI-UX.md` | Pantallas, componentes, estados de carga/error y navegación |
| `06-ROADMAP-TAREAS.md` | Fases de implementación con tareas atómicas verificables |

## Material de referencia existente en el proyecto

- `Docs/2. Colección.xlsx` — colección actual (fuente del modelo de datos).
- `Docs/Categorías.xlsx` y hoja `Conf.` — listas de confianza (fermentación, estilo BJCP, familia, origen, formato).
- `Docs/Libro Estilos BeerDB.pdf`, `Docs/2021_Guidelines_Beer_ES_1.0.pdf` — catálogos de estilos.
- `Banderas 112x84/` — banderas por país (código ISO de dos letras, PNG 112×84) para la UI.

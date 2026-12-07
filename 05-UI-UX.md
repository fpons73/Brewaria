# 05 — UI / UX

Idioma de la interfaz: **español**. Tema claro/oscuro con `ui.theme` persistido. Ventana mínima 1100×700.

## 1. Estructura de navegación

```text
┌──────────────────────────────────────────────────────────────────────┐
│ Brewaria          [Buscar…  Ctrl+K]                 [Backup] [⚙]     │
├───────────┬──────────────────────────────────────────────────────────┤
│ Sidebar   │  Área de contenido                                       │
│ 📊 Panel  │                                                          │
│ 🍺 Cervezas│                                                         │
│ 🏷 Piezas │                                                          │
│ 🖼 Galería│                                                          │
│ ⬆ Importar│                                                          │
│ 🗑 Papelera│                                                         │
│ ⚙ Ajustes │                                                          │
└───────────┴──────────────────────────────────────────────────────────┘
```

| Ruta | Pantalla |
|---|---|
| `/` | Panel de estadísticas |
| `/beers` | Lista de cervezas |
| `/beers/:id` | Detalle de cerveza |
| `/items` | Lista de piezas |
| `/items/:id` | Detalle de pieza |
| `/gallery` | Galería de fotos |
| `/import` | Asistente de importación |
| `/trash` | Papelera |
| `/settings` | Ajustes y backups |

## 2. Pantallas

### 2.1 Panel (`/`)
- 5 tarjetas KPI: cervezas (con las pendientes de pieza), piezas (con las unidades), fotos, cervecerías, países.
- Barra segmentada de piezas por tipo (etiqueta/chapa/posavasos/cristal/otro) con leyenda y cifras. Sustituye al donut: con 5 partes se compara mejor.
- Barras horizontales top 10 países con bandera; las cervezas sin país se indican aparte.
- Barras de familias de estilo; las cervezas sin familia se indican aparte.
- Barras de notas medias en escala 0–5 (mía, RT, UT, BA, media, estilo), indicando las notas fuera de escala que se ignoran.
- Distribución de mi valoración en tramos de medio punto y rangos de fechas de cata y de adquisición.
- Cada tipo de pieza tiene un color fijo (paleta validada para daltonismo, claro y oscuro) que se usa también en sus iconos.

### 2.2 Lista de cervezas (`/beers`)
- Barra de filtros: texto, país (con bandera), cervecería, familia, formato, "con piezas"/"sin piezas".
- Tabla virtualizada: portada (miniatura), nombre, cervecería, país, estilo, ABV, nº piezas, nota mía.
- Acciones por fila: ver, editar, borrar.
- Botón primario "Nueva cerveza" → panel lateral (sheet) con el formulario.
- Estado vacío con CTA y enlace a Importar.

### 2.3 Detalle de cerveza (`/beers/:id`)
- Cabecera: nombre, cervecería, país + bandera, estilo, ABV, formato, volumen, vajilla.
- Pestañas: **Piezas**, **Notas**, **Fotos**.
- Piezas en grid de tarjetas con portada, tipo, cantidad y condición; botón "Añadir pieza".
- Notas de cata y notas externas (RT/UT/BA/media/mía) como barras.

### 2.4 Detalle de pieza (`/items/:id`)
- Galería de fotos con reordenación drag & drop; primera = portada.
- Formulario de atributos (código Colnect, año, cantidad, condición, valor, precio, fecha, tamaño, forma, material, notas, valoración de estrellas).
- Breadcrumb a la cerveza padre.

### 2.5 Galería (`/gallery`)
- Grid de miniaturas con filtro por tipo y país; clic abre visor con navegación por teclado.

### 2.6 Asistente de importación (`/import`) — 3 pasos
1. **Archivo**: arrastrar o seleccionar (`.csv`, `.xlsx`); muestra nombre, tamaño, tipo detectado, codificación (CSV) y número de columnas y filas.
2. **Mapeo**: tabla de columnas del archivo → campo destino (selector agrupado en Cerveza / Pieza; un campo no se puede asignar dos veces), previsualización de 5 filas, columnas ignoradas marcadas. Debajo: modo **Añadir** o **Reemplazar** (pide confirmación: el catálogo actual va a la papelera) y tipo de pieza por defecto. No deja importar sin columna de nombre, ni piezas sin columna de tipo o tipo por defecto. Durante la importación, barra de progreso y botón **Cancelar** (no queda nada importado).
3. **Resultado**: contadores (leídas, creadas, actualizadas, omitidas, con error), columnas ignoradas y tabla de errores y avisos (filtro "Solo errores", exportable a CSV); botones "Importar otro archivo" y "Ver piezas importadas" (o "Ver cervezas importadas").

Exportar: botón **Exportar** en Cervezas (CSV para Excel o Excel con cervezas y piezas) que respeta el filtro actual y abre el diálogo de guardar.

### 2.7 Papelera (`/trash`)
- Lista de cervezas y piezas borradas con fecha de borrado; restaurar o vaciar definitivamente (diálogo con recuento).

### 2.8 Ajustes (`/settings`)
- Pestañas: Datos (rutas, abrir carpeta), Backups (lista, crear, restaurar, retención), Exportar, Apariencia (tema), Acerca de (versión, esquema).
- La pestaña se guarda en la URL (`/settings?tab=backups`). Restaurar pide confirmación con la fecha y el tamaño y reinicia la app; también se puede elegir un ZIP fuera de la carpeta de backups. En solo lectura, crear y restaurar están desactivados.
- Barra inferior: fecha del último backup, "Haciendo backup…" o el aviso de fallo con **Reintentar**.

## 3. Componentes principales

| Componente | Uso |
|---|---|
| `CountryBadge` | Bandera 112×84 + nombre (carga desde `Banderas 112x84/<iso2>.png`) |
| `ItemKindIcon` | Icono y color por tipo de pieza |
| `PhotoGallery` | Grid + visor + reordenación |
| `RatingStars` | Valoración 1–5 con medias |
| `FilterBar` | Filtros combinables con chips |
| `DataTable` | Tabla virtualizada reutilizable |
| `ConfirmDialog` | Confirmaciones destructivas con recuento |
| `EmptyState` | Estado vacío con CTA |
| `ImportWizard` | Pasos de importación |
| `StatCard` / `SegmentedBar` / `BarList` / `MeterList` / `ColumnChart` | Estadísticas (HTML, sin librería de gráficos) |

## 4. Estados

| Estado | Comportamiento |
|---|---|
| Carga inicial | Skeletons en tabla y tarjetas (nunca spinner de pantalla completa) |
| Cargando mutación | Botón con spinner, formulario deshabilitado, optimismo con rollback |
| Error de comando | Toast rojo con `code` y `message`; botón "Reintentar" |
| Sin datos | `EmptyState` con CTA contextual |
| Sin resultados de filtro | "Ninguna cerveza coincide" + botón "Limpiar filtros" |
| Base bloqueada | Banner persistente: "Otra instancia tiene la base abierta: modo solo lectura" |
| Backup fallido | Aviso en barra inferior, no bloqueante |

## 5. Atajos de teclado

| Atajo | Acción |
|---|---|
| `Ctrl+K` | Búsqueda global (cervezas y piezas; ↑↓ e Intro) |
| `Ctrl+N` | Nueva cerveza |
| `Ctrl+Shift+N` | Nueva pieza (en la ficha de una cerveza; en otra pantalla lleva a Cervezas y avisa) |
| `Ctrl+I` | Importar |
| `Ctrl+B` | Backup ahora |
| `Esc` | Cerrar panel/diálogo |

## 6. Accesibilidad

- Contraste AA mínimo, foco visible, navegación completa por teclado.
- Todas las imágenes con `alt` descriptivo.
- Escalado 125–200 % sin pérdida de contenido.

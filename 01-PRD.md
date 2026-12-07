# 01 — PRD: Brewaria

## 1. Problema

El coleccionista de cerveza acumula tres tipos de objetos físicos (etiquetas, chapas, posavasos) y además degusta cientos de cervezas distintas. La información vive dispersa en hojas de cálculo, cajas y sitios externos (Colnect). No existe una herramienta local que una:

1. La ficha de la cerveza (cervecería, país, estilo, ABV, notas de cata).
2. Las piezas físicas coleccionables asociadas con su foto.
3. La consulta rápida ("¿tengo esta chapa?", "¿qué etiquetas españolas me faltan?").

## 2. Usuario objetivo

Un único usuario (el propietario de la colección), en su PC Windows 11, sin conexión a internet. No hay roles ni permisos.

## 3. Objetivos de producto

| ID | Objetivo | Métrica de éxito |
|---|---|---|
| O1 | Registrar una pieza con foto en menos de 30 s | Cronometrado en 5 altas reales |
| O2 | Encontrar cualquier cerveza/pieza por texto en menos de 200 ms | Medición con 1.000+ registros |
| O3 | No perder nunca datos | Backup automático diario + restauración documentada |
| O4 | No teclear a mano lo que ya está en Colnect | Importación CSV/Excel con informe de filas |

## 4. Historias de usuario

### H1 — Alta de cerveza
Como coleccionista quiero dar de alta una cerveza con cervecería, país, estilo, ABV y nota para tenerla en el catálogo.
**Criterios de aceptación**
- Campos obligatorios: `nombre`, `cervecería`, `país`, `formato`.
- Si la cervecería no existe, se crea en el mismo formulario.
- `ABV` se acepta como porcentaje (`5,6` o `5.6`) y se guarda como número.
- La cerveza aparece inmediatamente en la lista sin recargar.

### H2 — Añadir pieza a una cerveza
Como coleccionista quiero asociar una etiqueta, chapa o posavasos a una cerveza existente.
**Criterios de aceptación**
- Tipo obligatorio, uno de `etiqueta`, `chapa`, `posavasos`, `cristal`, `otro`.
- Se puede indicar código Colnect, año, cantidad, condición, valor estimado, precio pagado, fecha de adquisición, tamaño, forma, material, notas y valoración 1–5.
- Cantidad por defecto 1; si se repite una pieza idéntica (mismo código Colnect) se suma cantidad, no se duplica la fila salvo que el usuario lo fuerce.

### H3 — Fotos
Como coleccionista quiero adjuntar una o varias fotos por pieza.
**Criterios de aceptación**
- Formatos aceptados: `jpg`, `jpeg`, `png`, `webp`, `gif`, `bmp`, `tiff`.
- Se copia el archivo a la carpeta de datos (nunca se referencia el original).
- La misma foto no se guarda dos veces (deduplicación por hash SHA-256).
- La primera foto es la portada y se puede reordenar.
- Borrar una pieza sin usarse en otra parte elimina sus fotos huérfanas.

### H4 — Búsqueda y filtros
Como coleccionista quiero filtrar por texto, país, cervecería, estilo, tipo de pieza y notas.
**Criterios de aceptación**
- Búsqueda por texto libre sobre nombre de cerveza, cervecería, país y código Colnect.
- Filtros combinables y persistentes durante la sesión.
- Resultados en menos de 200 ms con 5.000 piezas.
- Contador de resultados visible.

### H5 — Estadísticas
Como coleccionista quiero ver el resumen de mi colección.
**Criterios de aceptación**
- Totales: cervezas, piezas, fotos, cervecerías, países.
- Desglose por tipo de pieza, por país y por estilo.
- Media de notas (RT, UT, BA, media, mía) y distribución de la valoración personal.
- Rango de fechas de adquisición.

### H6 — Importación desde Colnect
Como coleccionista quiero importar el CSV/Excel exportado de Colnect.
**Criterios de aceptación**
- Se aceptan `.csv` (UTF-8 y Windows-1252) y `.xlsx`.
- Vista previa con mapeo de columnas editable antes de confirmar.
- Cada fila crea o actualiza cerveza y pieza según el código Colnect.
- Informe final: filas leídas, creadas, actualizadas, ignoradas y errores con número de fila y motivo.
- La importación es transaccional por archivo:
  - Si el usuario la cancela o falla algo que no es de una fila (lectura del archivo, disco, BD), se hace `ROLLBACK` y no queda nada importado.
  - Si una fila no pasa la validación, se omite, se registra en `import_errors` y el resto de filas válidas se confirma (`COMMIT`).

### H7 — Backup y exportación
Como coleccionista quiero no perder datos y poder sacarlos.
**Criterios de aceptación**
- Backup automático al abrir la app si el último tiene más de 24 h.
- ZIP con `brewaria.db` + carpeta `photos/` con fecha en el nombre.
- Retención configurable de los últimos N backups (por defecto 10).
- Exportación a CSV y XLSX del catálogo completo o filtrado.

### H8 — Papelera
Como coleccionista quiero deshacer un borrado.
**Criterios de aceptación**
- Borrado lógico (`deleted_at`), visible en una vista Papelera.
- Restauración individual o vaciado definitivo con confirmación.

## 5. Requisitos funcionales

| ID | Requisito | Prioridad |
|---|---|---|
| RF-01 | CRUD de cervezas con validación de campos obligatorios | Must |
| RF-02 | CRUD de piezas ligadas a cerveza | Must |
| RF-03 | Gestión de fotos múltiples con deduplicación por hash | Must |
| RF-04 | Búsqueda de texto y filtros combinables | Must |
| RF-05 | Panel de estadísticas | Must |
| RF-06 | Importación CSV/Excel con mapeo y previsualización | Must |
| RF-07 | Backup automático y manual en ZIP | Must |
| RF-08 | Exportación CSV/XLSX | Must |
| RF-09 | Borrado lógico + papelera | Should |
| RF-10 | Gestión de listas maestras (países, estilos, formatos) | Should |
| RF-11 | Banderas de país en la UI desde `Banderas 112x84/` | Should |
| RF-12 | Búsqueda global (cerveza o pieza) desde atajo de teclado | Could |

## 6. Requisitos no funcionales

| ID | Requisito |
|---|---|
| RNF-01 | 100 % offline; ninguna petición de red salvo que el usuario importe un archivo |
| RNF-02 | Arranque < 2 s en un equipo con SSD |
| RNF-03 | Datos en `%APPDATA%\com.fpons.brewaria\` (SQLite + fotos + backups) |
| RNF-04 | Instalador MSI/NSIS firmado opcionalmente; sin servicios en segundo plano |
| RNF-05 | Migraciones de esquema versionadas y reversibles vía backup previo |
| RNF-06 | Accesible por teclado y compatible con escalado 125–200 % |
| RNF-07 | Sin telemetría ni analytics |
| RNF-08 | Toda operación de escritura dentro de una transacción SQLite |

## 7. Casos límite

1. **Dos cervecerías con el mismo nombre** en países distintos → la unicidad es `(nombre, país)`.
2. **Foto corrupta o gigante (> 20 MB)** → se rechaza con mensaje claro; no se bloquea el alta de la pieza.
3. **Importación con columnas desconocidas** → se ignoran y se listan en el informe.
4. **Código Colnect duplicado en el CSV** → última fila gana, se avisa.
5. **Base de datos bloqueada por otra instancia** → segunda instancia arranca en solo lectura con aviso.
6. **Disco lleno durante un backup** → se conserva el ZIP anterior y se muestra error.
7. **Cerveza sin piezas** → aparece en estadísticas como "pendiente de pieza".
8. **Caracteres no ASCII en nombres** (ß, Ø, æ, tildes) → se preservan; CSV se exporta en UTF-8 con BOM para Excel.
9. **Borrado de cerveza con piezas** → borrado en cascada lógica con confirmación que muestra cuántas piezas y fotos afecta.
10. **Fecha futura** en fecha de adquisición o consumo → se permite, se marca con aviso amarillo.

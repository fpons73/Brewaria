# 07 — Checklist de cierre de la v1

Pruebas manuales en la aplicación real. Cubren los criterios de cierre de `06-ROADMAP-TAREAS.md` que los tests automáticos no pueden demostrar. Marca cada casilla al comprobarla y anota lo que falle.

Datos de la app: `%APPDATA%\com.fpons.brewaria` (`brewaria.db`, `photos\`, `backups\`).

## 1. Instalación en Windows 11 limpio

- [ ] Copiar `app\src-tauri\target\release\bundle\nsis\Brewaria_0.1.0_x64-setup.exe` al PC limpio (o a una máquina virtual sin herramientas de desarrollo).
- [ ] Ejecutar el instalador. Termina sin errores (si falta WebView2, el instalador lo descarga o lo pide).
- [ ] Brewaria aparece en el menú Inicio y arranca.
- [ ] La primera ejecución crea `%APPDATA%\com.fpons.brewaria` con `brewaria.db`, `photos\` y `backups\`.
- [ ] Ajustes → Acerca de muestra la versión 0.1.0 y el esquema de la base.
- [ ] Funciona sin conexión: desconecta la red, reinicia la app y navega por todas las pantallas.

## 2. Importar la colección real (1.183 cervezas)

- [ ] Abrir la importación con Ctrl+I (o el botón «Importar»).
- [ ] Seleccionar el Excel real de la colección (con el selector o arrastrándolo a la ventana).
- [ ] Revisar el mapeo de columnas; corregir lo que no encaje.
- [ ] Revisar la vista previa: el número de filas, los errores y los avisos tienen sentido.
- [ ] Importar. Al terminar, el listado de cervezas muestra 1.183 cervezas.
- [ ] Comparar entre 5 y 10 cervezas al azar con el Excel: nombre, cervecera, país/región, estilo, graduación y piezas (etiquetas, chapas, posavasos).
- [ ] Comprobar algún caso difícil: acentos, caracteres especiales, celdas vacías, varios elementos en una misma cerveza.
- [ ] Las Estadísticas reflejan los totales esperados.
- [ ] Exportar a Excel y a CSV desde Ajustes → Exportar; los ficheros se abren y contienen las 1.183 cervezas.

## 3. Fotos y galería

- [ ] Añadir fotos a varias piezas con el selector de archivos.
- [ ] Aparecen en `photos\` y en la Galería.
- [ ] Filtrar la Galería por tipo y por país.
- [ ] Abrir el visor, recorrer las fotos con ← y → y usar «Ver pieza».
- [ ] Borrar una foto y vaciar la papelera; el archivo desaparece de disco.

## 4. Backup y restauración de extremo a extremo

- [ ] Al arrancar se hace el backup automático; la barra inferior muestra «Último backup: …».
- [ ] Crear un backup manual (Ctrl+B o Ajustes → Backups → «Crear backup ahora»). Aparece en la tabla y en `backups\`.
- [ ] Abrir el ZIP: contiene `brewaria.db` y `photos\`.
- [ ] Cambiar la retención a 2, crear 3 backups y comprobar que solo quedan los 2 más recientes. Volver a ponerla en 10.
- [ ] Anotar una cerveza de prueba, crear un backup y después **modificar o borrar** esa cerveza y alguna foto.
- [ ] Restaurar el backup desde la tabla: el diálogo «¿Restaurar este backup?» muestra la fecha y el tamaño; pulsar «Restaurar y reiniciar».
- [ ] La app se reinicia, avisa de que se aplicó la restauración y la cerveza y las fotos vuelven a estar como antes.
- [ ] Existe una carpeta `restore-<número>` con los datos anteriores a la restauración.
- [ ] Restaurar desde archivo («Restaurar desde archivo…») con un ZIP copiado a otra carpeta.
- [ ] Intentar restaurar un archivo que no sea un backup (un ZIP cualquiera): se rechaza y los datos actuales no cambian.

## 5. Segunda instancia (modo solo lectura)

- [ ] Con la app abierta, abrir otra ventana de Brewaria.
- [ ] La segunda muestra el aviso «Otra instancia tiene la base abierta: modo solo lectura».
- [ ] En la segunda se puede consultar, pero crear, editar, añadir fotos, hacer backup o restaurar está bloqueado o da error de solo lectura.
- [ ] La segunda no hace backup automático.
- [ ] Cerrar la primera y volver a abrir: arranca normal (sin el aviso).

## 6. Teclado y accesibilidad

- [ ] Tab desde el inicio: el primer foco es «Saltar al contenido» y lleva al contenido principal.
- [ ] Ctrl+K abre la búsqueda; las flechas recorren los resultados, Intro abre uno y Esc cierra.
- [ ] Ctrl+N abre una nueva cerveza; Ctrl+Shift+N (dentro del detalle de una cerveza) abre una nueva pieza.
- [ ] Recorrer formularios y diálogos solo con Tab, Shift+Tab, Intro y Esc; el foco siempre se ve.
- [ ] Ajustes → Apariencia: claro, oscuro y sistema se aplican y se conservan al reiniciar.

## 7. Desinstalación

- [ ] Desinstalar desde Configuración de Windows; la app desaparece del menú Inicio.
- [ ] Anotar si `%APPDATA%\com.fpons.brewaria` se conserva (los datos del usuario no deberían perderse sin avisar).

## Resultado

| Criterio de cierre (06) | Sección | Resultado |
|---|---|---|
| Instalador instalado en Windows 11 limpio | 1, 7 | |
| Colección real importada sin pérdida de datos | 2 | |
| Backup y restauración de extremo a extremo | 4 | |
| Verificaciones de todas las fases | 3, 5, 6 | |

Fallos encontrados:

-

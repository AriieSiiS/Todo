# AGENTS

## Rust es la app

Desde diciembre de 2026 la app es la de Rust (`rust/`, ver `README.md` y
`rust/PROGRESO.md`). El código de Flutter, el agente en Dart y Android están en
la rama `flutter`, solo de respaldo: no se desarrollan. Las lecciones de abajo
siguen valiendo para la app de Rust salvo las que hablan de Flutter.

## Lecciones

- Cuando se amplíen efectos de luces en Home Assistant, comprobar por separado el resultado físico y la opción seleccionable en el control individual solicitado; no presentar una automatización que sigue a otra luz como un efecto añadido a la bombilla.
- Cuando se diagnostique la conexión de Home Assistant en Android, conservar los errores ya aportados y verificar la versión y los permisos visibles antes de indicar rutas de ajustes; no reutilizar manuales de otros fabricantes ni dar por existente un permiso que el usuario no ve. Para consultar documentación de integraciones, usar las herramientas de búsqueda o un navegador separado, sin abrirla en Edge del usuario.

- Cuando se pidan actualizaciones de Home Assistant, ejecutarlas sin crear copias de seguridad adicionales salvo petición expresa del usuario.

- Cuando se cambie la vista de una colección, comprobar que sus portadas y apartados se puedan arrastrar y que el orden se guarde al soltar.

- Cuando una portada de manga muestre el título y el número de tomo, omitir la etiqueta de saga si repite el título y mantener el acceso desde «Ver tomos».

- Cuando se dividan series en temporadas, dar a cada temporada su propia ficha y ocultar «Marcar episodio visto» si está completada. Conservar las fechas registradas y usar la fecha de alta como estimación cuando el usuario lo indique. Al añadir series o juegos a Biblioteca, asumir que no están repetidos. En las películas guardar el título original y, si difiere, el título en inglés. En libros y películas añadir el enlace verificado de Goodreads o Letterboxd.
- Cuando se ajuste la vista mensual del Calendario, aprovechar la altura de las casillas para mostrar al menos tres entradas con la ventana maximizada y usar «+N más» solo para las que queden fuera.
- Cuando se genere el diccionario de lore desde Obsidian, publicar el contenido que el usuario tiene en sus fichas. Usar la ficha del libro para identificar el diccionario y no usar el capítulo ni el progreso como filtro. Cuando se muestre una ficha de lore, evitar repetir el nombre y mostrar el texto con el alto disponible, sin la fila de Wikipedia, Buscar y Cerrar.
- Cuando se añada un gráfico al resumen anual de lectura, conservar «Mes a mes» como vista inicial y ofrecer cada gráfico desde su sección. Ajustar el resumen al tamaño de la ventana y usar toda la altura del calendario, con todas las semanas del año visibles. Cuando se muestre lectura de KOReader, usar el mapa de la edición si existe; si falta, buscar un mapa compatible por ISBN o una fuente paginada antes de dar por cerrada la revisión. Calibre no garantiza ese mapa. Distinguir internamente pantallas y mapas sintéticos de páginas editoriales y conservar el porcentaje recibido sin mezclar totales. Contar las páginas leídas sobre el mismo mapa fijo, reuniendo sus fragmentos y conservando los segundos; no limitarse a renombrar pantallas. Si el usuario acepta una estimación, respetar su preferencia de mostrar solo «Página» en Todo, incluidas citas y descripciones del progreso.
- Cuando se ordene «Recientes», usar la hora de incorporación, cambio de estado o avance, separada de las ediciones de portada y de la fecha de finalización del historial. Mostrar porcentaje solo en libros y juegos en curso. Cuando se actualicen logros, notificar al instante a portadas, filtros y Recientes, y limitar las acciones masivas a la vista filtrada. Al registrar juegos, usar «Plataforma» para indicar dónde juega el usuario, con «PC» por defecto, salvo indicación expresa o exclusivas sin versión de PC, respetando excepciones como Bloodborne. No enumerar plataformas disponibles ni confundir Steam con la plataforma.

- Cuando se complete un libro o una película sin nota, ofrecer la valoración de 0 a 5 desde los flujos individuales. Cuando una obra esté enlazada a Biblioteca, mostrar su portada actual en Colecciones, incluida la tarjeta si se eligió esa obra como portada. Cuando se muestren Propósitos, compartir las vistas, las fichas y el menú contextual de Biblioteca, con portadas más grandes y acciones que respeten el año objetivo. Cuando se presenten citas en varias vistas, reutilizar las mismas acciones de edición, borrado con confirmación y copia, y distinguir la nota personal en cursiva. En las fichas de Biblioteca, fijar la misma altura de cabecera para todas y colocar saga y orden a la derecha del título; mantener los datos en una columna ajustada al alto disponible sin scroll. Ajustar los selectores de fila al contenido y a su tipografía, con el menú justo debajo. En lectura, integrar «Información» y «Citas» en la cabecera, omitir «Libro», permitir editar el progreso en «Información», colocar el porcentaje en la esquina de las portadas y mostrar página, total y capítulo al pasar el cursor. Aprovechar la altura de «Citas» con varias citas y edición individual, paginando solo las que no quepan, sin fechas, posiciones técnicas ni títulos o contadores redundantes.
- Cuando se ajuste el reposo del Kindle, desactivar el aviso nativo con `screensaver_show_message=false`, centrar la portada a pantalla completa sin deformarla ni añadir franjas y ocultar el reloj y los mensajes explicativos. Al despertar desde un libro, limpiar la portada con un refresco completo y recuperar la lectura; reservar Todo y la portada interactiva para cuando ya estuvieran abiertos. En navegación, hacer que la casa y el botón de explorador dentro de un libro abran «Mis libros», ofrecer un botón visible para volver a Todo, configurar KOReader en español y conservar Todo como inicio tras un arranque; al abrir un libro, mostrar un aviso breve sin rutas de archivos. En la vista de tareas, ocultar prioridades, indentar las subtareas con sus casillas, aprovechar la altura y equilibrar la cabecera.
- Cuando se presente Todo en un vídeo o una demo, usar capturas de su interfaz real como material principal. Para revisar la UI, capturar cada vista maximizada completa, incluidos menús y diálogos, antes y después de corregirla. Al ajustar un tema oscuro, adaptar también los fondos seleccionados y comprobar el contraste de textos y contadores en ambos temas.
- Cuando se pida ocultar el texto desde la rotación de la barra del Kindle, incluir un paso de solo barra, sin porcentaje, páginas ni tiempos, y conservar el interruptor de porcentaje en «Barra de estado». Mostrar el porcentaje total por defecto en los demás pasos, sin la etiqueta «Libro» ni un paso separado de porcentaje; usar todo el ancho entre márgenes con un trazo continuo sin marcas de capítulos y el dato debajo. Distinguir el tiempo del capítulo, conservar el formato de tiempo elegido y comprobar el carrusel mediante capturas y su persistencia, sin hora, batería ni páginas restantes.
- Cuando se actualice la instalación de Windows, recompilar también el agente LAN y verificar el ejecutable instalado, una operación real de lectura y su reinicio automático tras una caída, sin depender de abrir Ajustes; no interpretar un estado antiguo como prueba de que sigue activo. Al añadir textos al ejecutable nativo, compilar sus fuentes en UTF-8 y comprobar las tildes en el binario instalado.
- Cuando se cotejen o trasladen libros del Kindle, normalizar metadatos y enlazar las fichas existentes, incluidas las completadas, antes de crear otras; comprobar la apertura real de los formatos ofrecidos y preparar EPUB para AZW3/KF8.
- Cuando se pregunte cómo organizar un ómnibus en Todo, plantear la gestión dentro de la app. Al revisar su índice, distinguir las obras, sus capítulos y sus epígrafes y contrastar las entradas con los encabezados del texto.
- Cuando se instale o actualice una función del Kindle, mantener su fuente y pruebas en `kindle/`, verificarla en el Kindle definitivo y retirar los instaladores, marcadores informativos, volcados de diagnóstico y sus carpetas auxiliares. Comprobar la limpieza conservando componentes activos, credenciales, libros, progreso y citas. No preparar paquetes ni perfiles de traslado salvo petición nueva del usuario.
- Cuando se revise una pantalla congelada en KOReader, comprobar primero si el lector sigue vivo y revisar su error; probar los accesos a Todo desde lectura y explorador con las API de cierre propias de cada menú. Verificar también el refresco físico y los controles posteriores, porque el framebuffer no valida la tinta electrónica; mantener cancelables las consultas de red y probar con el PC inaccesible.
- Cuando se agrupen elementos en carpetas, ofrecer desagrupar y volver a agrupar desde la interfaz, y conservar esa elección al reiniciar.
- Cuando se amplíe la conexión de ChatGPT, reutilizar las herramientas del MCP local existente y añadir solo la adaptación necesaria del transporte y las escrituras de Todo abierto.
- Cuando se añadan tarjetas de Compras en Windows, ofrecer las acciones de edición y eliminación también mediante clic derecho, con confirmación antes de eliminar.
- Cuando el usuario pida consultar tareas en ChatGPT, devolver solo los títulos y abrir paneles únicamente si los solicita expresamente.
- Cuando se vaya a hacer un cambio grande de datos, guardar antes el snapshot con
  `tooling\guardar_antes_de_cambio.ps1` y no dejar copias sueltas en `runtime`.
  Las copias completas conservan solo las 2 últimas y se duplican en el disco E.
- Cuando un script guarde una credencial, validar su formato y distinguir el guardado local de la autenticación comprobada antes de comunicar éxito.

Guía corta para que cualquier chat o agente entienda este proyecto sin reexplorarlo entero.

## Supabase desactivado temporalmente

Supabase no está funcionando y debe ignorarse hasta que el usuario indique lo
contrario. Los datos locales son la única fuente de verdad: no se debe intentar
conectar, sincronizar, diagnosticar ni validar nada contra Supabase, ni bloquear
una tarea por su estado. Esta regla prevalece sobre cualquier flujo general o
skill que normalmente obligue a comprobar Supabase.

## Regla de idioma

Todo texto visible de la app y de la documentación propia del proyecto debe estar en castellano correcto, con tildes, `ñ` y signos adecuados. Antes de entregar cambios de UI hay que buscar y corregir textos sin acentos como `Categoria`, `Mas`, `rapido` o `sesion`, además de cualquier mojibake. No se deben introducir textos en inglés salvo nombres técnicos inevitables, marcas, APIs, claves internas o comandos no visibles.

A partir de ahora, todo cambio nuevo en este proyecto debe escribirse en castellano: textos visibles, mensajes de error propios, documentación, comentarios nuevos y nombres descriptivos de datos de ejemplo. Si un término técnico queda en inglés por convención del framework, debe estar justificado por ser identificador, API o nombre de herramienta.

## Objetivo del repo

App personal de Ale (no pública) para Windows, escrita en Rust con GPUI. Tareas,
notas, proyectos, calendario, Biblioteca, Hogar, Ropa, Miniaturas, Plantas,
Recetas, Gastos, Viajes, Diario, Wrapped y Ajustes. Solo tiene que verse bien
en sus dos pantallas (1080p y 2K): nada de opciones pensadas para otros
usuarios ni escalabilidad.

- Estado en `Documents\Todo\runtime\todo_state.json`, con un único escritor.
- Servidor MCP en Python (`mcp_server/`) sobre el mismo snapshot.
- Agente del Kindle en Rust (`todo-agente`).
- Fuera de la app de Rust, a propósito: Conocimiento y el modo mini.

## Lectura mínima recomendada

1. `README.md`
2. `rust/PROGRESO.md` (qué hay hecho y cómo se trabaja)
3. `rust/crates/todo-aplicacion/src/lib.rs` y `espacio.rs`
4. `rust/crates/todo-ui/src/lib.rs` y la carpeta de la pantalla que se toque
5. `mcp_server/README.md` si la tarea toca automatización o agentes externos

## Mapa rápido

Espacio de trabajo `rust/` (una caja por capa; las de abajo no conocen a las
de arriba):

- `todo-dominio`: tipos y reglas puras (tareas, agenda, Biblioteca…). Cada
  entidad guarda en `extra` los campos que no conoce, para no perder datos.
- `todo-almacen`: lectura, escritura atómica con respaldo `.previous`, candado
  `todo_state.json.lock`, escritor único, imágenes, Steam, Google Calendar,
  puente local para el Kindle y el MCP.
- `todo-aplicacion`: casos de uso sin interfaz. `Espacio` envuelve el
  `Estado` con consultas y comandos; ningún comando escribe en disco.
- `todo-ui-kit`: tema, fuentes, iconos y componentes base, sin lógica.
- `todo-ui`: pantallas (`src/pantallas/<sección>/`), shell, editores y
  Wrapped. Solo dibujan; la lógica va en `todo-aplicacion`.
- `todo-avisos`: avisos de Windows.
- `todo-app`: el ejecutable `todo-rust.exe` (arranque y ventana).
- `todo-agente`: agente del Kindle (`todo_lan_agent.exe`).

Otras carpetas: `kindle/` (complemento de KOReader), `mcp_server/`,
`web/home_twin/` (gemelo 3D en JavaScript), `assets/` (catálogo y portadas de
colecciones, música de Wrapped), `tooling/` (copias y scripts).

Colecciones: el catálogo está en `assets/colecciones/colecciones.json` con sus
portadas en `assets/colecciones/portadas/`. Las obras quitadas se guardan en
`visibilitySettings.hiddenCollectionWorks`.

## Normas de código

Las de `docs/migracion-rust.md` §5, resumidas:

- Archivos `.rs` de 300 líneas como máximo; funciones de 40 (clippy lo
  comprueba con `clippy.toml`). `rust/tooling/comprobar_tamanos.ps1` falla si
  un archivo nuevo pasa del límite.
- Vistas sin lógica: la lógica y sus pruebas en `todo-aplicacion`.
- Sin `unwrap()` fuera de pruebas en código nuevo.
- Código simple, sin sobreingeniería: la app es solo para Ale.

## Fuente de verdad según tarea

- UI: `rust/crates/todo-ui/src/pantallas/` y `rust/crates/todo-ui-kit/`.
- Lógica de producto: `rust/crates/todo-aplicacion/` y `todo-dominio/`.
- Persistencia e integraciones: `rust/crates/todo-almacen/`.
- MCP: `mcp_server/README.md`, `mcp_server/server.py`,
  `mcp_server/herramientas/`.


## Flujo rápido para añadir ropa

Cuando el usuario entregue fotos y pida añadir ropa, hay que leer y seguir
`skills/extract-clothing-to-todo/SKILL.md`. El camino normal funciona como una
línea de producción: foto, un render por prenda, retirada local del fondo e
inserción directa en la aplicación.

- Si varias prendas se ven completas, separadas y con detalle suficiente en una
  misma foto, esa única foto sirve como referencia para todas. Cada prenda sigue
  teniendo su propio render y su propia inserción.
- No usar lotes, manifiestos, aprobaciones ni clics del usuario salvo que pida
  expresamente revisar antes de guardar.
- No crear copias completas por cada prenda. Las copias completas se reservan
  para una petición expresa, recuperación o una operación destructiva de datos.
- Hacer una sola comprobación visual breve del render final antes de insertarlo.
  Tras recibir `savedLocally: true`, confirmar el identificador y terminar: no
  recontar repetidamente el armario, esperar la sincronización, reabrir la app ni
  repetir verificaciones que no puedan descubrir un fallo concreto.
- Un render que el usuario haya aprobado se reutiliza tal cual; nunca se vuelve
  a generar solo para retirar el fondo o introducirlo en Todo.

## Flujo rápido para añadir juegos, películas, series y libros a Biblioteca

Regla permanente: todo elemento que se añada a Biblioteca lleva metadatos y
portada, y todo en castellano salvo que el usuario indique lo contrario.

Para las portadas de películas y colecciones de cine, buscar en The Poster
Database (`theposterdb.com`) y usar el primer póster de la ficha exacta,
comprobando el título y el año cuando corresponda. Si el usuario facilita otra
imagen o indica otra fuente, usar esa preferencia.

En juegos, `platform` describe la plataforma en la que juega el usuario, no
la lista de versiones disponibles. Usar «PC» por defecto, también cuando se
utilice Steam; respetar otra plataforma indicada expresamente o, si no existe
versión de PC, la exclusiva correspondiente. Mantener las excepciones que el
usuario haya pedido, como Bloodborne en «PC».

1. Buscar datos reales (TMDB con `?language=es-ES`, Netflix, IGDB, Open
   Library…): título en castellano si existe, título original, año, director o
   autor, género, duración, país, sinopsis y reparto. Si hay varias obras con
   el mismo nombre, elegir la más probable y decirlo. Si es una serie y no una
   película, usar `media_type: series`.
   Para libros y películas, localizar también su ficha: Goodreads para libros
   y Letterboxd para películas (las series y los juegos no llevan enlace).
2. Descargar la portada (p. ej. `https://image.tmdb.org/t/p/w500/<ruta>.jpg`) a
   `C:\Users\aries\Documents\Todo\library_covers\` y usar esa ruta absoluta en
   `cover_url`, igual que el resto de portadas.
3. Guardar antes una foto del snapshot con
   `tooling\guardar_antes_de_cambio.ps1 -Etiqueta <tarea>`.
4. Con Todo (`todo-rust.exe`) cerrado, llamar a `create_library_item_impl` de
   `mcp_server/herramientas/biblioteca.py` con `TODO_MCP_DISABLE_REMOTE=1`
   (Supabase está desactivado y, sin esa variable, el MCP intenta conectar y
   falla). Estado `pending` para pendientes; sinopsis y reparto van en `note`.
   Pasar también `external_url` con la ficha de Goodreads o Letterboxd.
5. Comprobar que `libraryItems` creció en uno y terminar, sin abrir la app.

Enlace a Goodreads o Letterboxd (campo `externalUrl` del elemento, `external_url`
en el MCP): es obligatorio al completar los metadatos de un libro o una película.
- Libros: `https://www.goodreads.com/book/show/<id>-<slug>`. Preferir la edición
  en castellano con más valoraciones; la búsqueda `goodreads.com/search?q=` responde
  por HTTP normal.
- Películas: `https://letterboxd.com/film/<slug>/`. Letterboxd bloquea `curl`; abrir
  `letterboxd.com/film/<slug>/` en el navegador integrado y comprobar título, año
  y director antes de guardar (`og:title`).
- Mangas: enlazar siempre el tomo 1 en Goodreads, aunque la serie tenga más tomos.
- Juegos: enlazar la página de Steam (`https://store.steampowered.com/app/<appid>/`) solo si el juego está en Steam; los demás (p. ej. Bloodborne) sin enlace.
- Si hay duda razonable entre varias fichas, no adivinar: dejar el elemento sin
  enlace y preguntar al usuario.
- En la app se edita en el diálogo del elemento y se abre con el botón de la ficha
  de detalle.

## Flujo rápido para añadir plantas

Cuando el usuario pida añadir una planta a su colección, hay que leer y seguir
`skills/add-plant-to-todo/SKILL.md`. Se verifican por separado la especie, los
cuidados y la seguridad para gatos, se prepara una imagen si no se ha aportado
ninguna y se guarda la ficha con sus rutinas mediante el MCP local.

- No inferir la toxicidad por el nombre común ni por la familia botánica.
- Usar fuentes hortícolas y veterinarias fiables y guardar sus enlaces.
- Tras recibir `savedLocally: true`, confirmar el identificador y terminar sin
  abrir la app ni esperar a la sincronización remota.

## Validación recomendada

Desde `rust/`:

```text
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
powershell -ExecutionPolicy Bypass -File tooling\comprobar_tamanos.ps1
```

`todo-rust.exe --comprobar <carpeta> <pasos…>` abre la app en una ventana
oculta con clics simulados y capturas; necesita `TODO_RUST_DATOS` apuntando a
una copia de los datos.

## Actualización de la instalación de Windows

Siempre que se actualice la aplicación hay que actualizar también la
instalación que abren los accesos de la barra de tareas, Inicio y escritorio:

```text
C:\Users\aries\AppData\Local\Programs\Todo-rust\todo-rust.exe
```

- Subir antes la versión de `rust/Cargo.toml` (es la que se ve en la barra).
- Instalar con `rust\tooling\instalar.ps1 -Abrir`: compila la versión final,
  cierra Todo, copia el ejecutable, instala el agente del Kindle en
  `%LOCALAPPDATA%\Programs\Todo\todo_lan_agent.exe` y lo vuelve a abrir.
- Si Todo está abierto, se cierra siempre sin preguntar y se vuelve a abrir.
- Compilar siempre desde `main` actualizado.

La app Flutter de respaldo sigue en `%LOCALAPPDATA%\Programs\Todo\todo.exe`
(rama `flutter`). Al borrarla, conservar `todo_lan_agent.exe` de esa carpeta.


## Copia y recuperación de datos

La guía canónica es `RECUPERACION_DATOS.md`. Cuando el usuario pida «recupera
los datos de la copia de seguridad» o algo equivalente, hay que seguirla
directamente, sin investigar otra vez las rutas ni restaurar solo el JSON.

- La fuente activa está en `C:\Users\aries\Documents\Todo`.
- Las copias completas están en `C:\Users\aries\Documents\Todo Backups`.
- Cerrar Todo (`todo-rust.exe` y, si está abierto, `todo.exe`) y mantenerlo cerrado durante toda la operación.
- Usar `tooling\restore_todo_backup.ps1`: valida hashes, crea una copia
  preventiva, restaura snapshot y recursos, y vuelve a verificarlos.
- No omitir ropa, recetas, hogar, portadas ni conocimiento.
- Solo comunicar éxito si el script devuelve `restaurado_y_verificado`.

Para crear otra copia recuperable se usa
`tooling\backup_todo_data_full.ps1` con la app cerrada. El script rota (2
últimas), duplica en `E:\Todo Backups externo` y se ejecuta solo cada domingo
a las 04:00. Detalles en `RECUPERACION_DATOS.md`.

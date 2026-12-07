# Progreso de la migración a Rust

Plan: `docs/migracion-rust.md` (cerrado). Alcance final: todo salvo
Conocimiento y el modo mini; Compras solo como lista de deseos y Enfoque como
pantalla vacía. Migración terminada el 2026-12-02: Rust es la app diaria.

## Cómo trabajar

- Compilar y probar en Windows: `cargo test -p <caja>` y `cargo build -p todo-app`
  desde `rust/` (o `compilar.ps1`, que deja el registro en `target/compilar.log`).
- Datos: desde el 2026-12-02 la app usa los datos reales de `Documents\Todo`.
  Para pruebas, `TODO_RUST_DATOS` apunta a una copia (`Documents\Todo-rust`).
  Las rutas `Documents\Todo-rust\…` que salen más abajo son de la etapa de
  pruebas: ahora cuelgan de `Documents\Todo`.
- Referencias visuales de Flutter: `docs/referencia-ui/flutter/*.png`
  (`rust/tooling/capturar_referencias.ps1`). Capturas de la app Rust:
  `rust/tooling/captura.ps1 -Proceso todo-rust`. También hay de Flutter
  «Tu año de lectura», las pestañas de Biblioteca, la saga, la edición de
  una nota y la agenda, la semana y los diálogos del Calendario.
- Para usar a diario, la compilación optimizada: `cargo build --release -p
  todo-app` (`target\release\todo-rust.exe`). La de desarrollo es bastante
  más lenta.
- Imágenes (`todo-ui-kit/src/imagen.rs`): se reducen en la CPU al tamaño del
  hueco, redondeado, y se reutilizan mientras valgan. De cada imagen grande
  se guarda una copia mediana (480×720 como mucho) en
  `%LOCALAPPDATA%\todo-rust\miniaturas` (se puede borrar); al arrancar se
  preparan en segundo plano las de las portadas.
- Iconos: `rust/tooling/generar_iconos.py` genera `todo-ui-kit/src/iconos.rs`
  a partir de los iconos de Flutter (fuente `MaterialIcons-Regular.otf`).

## Hecho

- [x] Espacio de trabajo Cargo, normas de clippy (`clippy.toml`).
- [x] `todo-dominio`: entidades con `extra` para conservar campos desconocidos,
      fechas como Dart, enumerados con valor por defecto, agenda (día lógico,
      recurrencias, tareas del día, orden).
- [x] `todo-almacen`: lectura con respaldo `.previous`, escritura atómica,
      candado compatible con Dart, escritor único, prueba de ida y vuelta con
      los datos reales (pasa con el snapshot actual y el `.previous`).
- [x] GPUI (gpui-kit 0.11) compila en Windows (3 min la primera vez).
- [x] Hoy: cabecera, filtros y orden, filas con subtareas, menú «…», borrar,
      Completadas, Semana activa y Nota rápida (lista).
- [x] Editor de tareas (nueva y editar): todos los campos, selectores de fecha
      y hora (también escribiendo la fecha), y el diálogo «Personalizar».
      Diferencia buscada: al pulsar un aviso rápido en «Personalizar» el número
      del campo se actualiza (en Flutter se quedaba con el anterior).
- [x] Hoy: arrastrar tareas por el asa para ordenarlas (sin la animación de
      las demás filas al apartarse ni el desplazamiento automático en listas
      largas) y pulsación larga para empezar a seleccionar.
- [x] Barra lateral: ordenar las secciones arrastrando los seis puntos
      (componente común `componentes/lista_ordenable.rs`, copia de
      `SliverReorderableList`: hueco animado y vuelta al soltar). Diferencia:
      la entrada que flota no crece al 102 % (GPUI no escala elementos).
      Las secciones que faltan en `navOrder` van tras su anterior, como Dart.
- [x] Pantalla completa con F11 y el botón de la barra lateral.
- [x] Texto igual que Flutter: interletraje activado, suavizado en grises y
      negrita simulada para los `TextStyle` sueltos (Flutter no carga el
      archivo en negrita: engorda el regular y deja sus avances). Los estilos
      del tema (`titleMedium`, botones…) usan los archivos de cada peso.
      Bordes de 1,4 px como los pinta Flutter (`todo-ui-kit/src/borde.rs`).
      El gris sale de la textura ClearType promediada, como Skia: la textura
      en gris de DirectWrite dejaba las letras en escalera a 100 % (parche en
      `vendor/gpui-pre-windows`, ver `vendor/LEEME.md`). Diferencia que queda:
      Flutter coloca algunos textos a medio píxel en vertical y se ven un poco
      más blandos.
- [x] Categorías: rejilla ordenable por arrastre (componente común
      `componentes/rejilla.rs`, también para Notas), búsqueda, detalle con
      tareas, rutinas y proyectos, menú «…» (pausar/activar y borrar) y
      diálogo de borrar.
- [x] Editor de categoría («Nueva categoría» y «Editar»), con «Elegir icono»
      y «Elegir color» (degradado, deslizadores y campo hexadecimal).
      Diferencia buscada: un icono elegido fuera del catálogo de 33 muestra ya
      el icono de etiqueta de reserva (Flutter lo enseña hasta reiniciar y
      luego también cae en la etiqueta).
      Las etiquetas de los botones se miden con avances del regular, como en
      Flutter (`Texto::boton`); el botón de contorno lleva 17 px + borde.
- [x] Proyectos: tablero con filtros y orden, resumen, «Próximas tareas» con
      «Ver todas las tareas», vista del proyecto (métricas, tareas, completar)
      y editor («Nuevo proyecto» y «Editar») con tareas iniciales,
      recordatorios, categorías e icono y color.
      Diferencias buscadas: la fecha de los hitos es «Jue 3 dic» (Flutter
      repetía el día: «Jue 3 3 dic»); un icono fuera del catálogo se ve ya como
      carpeta (Flutter lo hace tras reiniciar).
- [x] Calendario: mes, semana, agenda, día, detalle y diálogos de evento y
      de bloque, con selectores de fecha y hora propios del kit.
      En Mes, la navegación y «Hoy» comparten barra con las pestañas. La
      cuadrícula usa las semanas que incluyen algún día del mes y muestra las
      entradas que caben en cada día. «+N más» cuenta las que quedan fuera.
- [x] Ropa: Armario (búsqueda, píldoras, rejilla), ficha, editor de prenda
      (imagen elegida o pegada, normalizada como en Flutter), Conjuntos (ver,
      nuevo, editar, render), Planificador, Lavandería, Maletas (lista,
      detalle, nueva, duplicar, añadir conjunto), Estadísticas e «Importar
      ropa» (lotes con `manifest.json`).
      Las imágenes nuevas y los lotes van a `Documents\Todo-rust\wardrobe`;
      las de Flutter solo se leen. La ficha tiene zoom (1–4).
- [x] Miniaturas: lista con cifras y filtros, ficha completa (resumen con
      giro de 360°, montaje, pintura con su guía, figuras y galería), visor
      de fotos, editor de caja y todos sus diálogos. Las imágenes recortadas
      se pintan ya recortadas para que las esquinas salgan redondeadas.
- [x] Hogar: inventario, ficha (zoom, documentos, «Archivar»), editor
      («Añadir compra» y «Editar artículo», con imagen pegada, fechas y PDF),
      códigos QR con flores y el gemelo 3D en un WebView2 con su servidor
      local en 127.0.0.1. La primera vez se copian del visor de Flutter las
      cookies y el almacenamiento local (distribuciones y nombres).
      Diferencias: el visor tiene esquinas rectas (es una ventana nativa) y
      la pestaña Compras queda fuera de la migración.
      Home Assistant: el visor actual no usa luces ni tiempo, así que no hay
      nada visible que migrar; la conexión sigue en la app de Flutter.
- [x] Ajustes: todas las tarjetas (regla del día con «Día anterior»/«Día
      siguiente», notificaciones, Kindle, Google Calendar, Steam, copias de
      seguridad, Ropa, secciones y pestañas con su diálogo, Categorías,
      Completadas, estado del sistema y consejos), en una o dos columnas.
      Diferencias buscadas: no está «Conexión Android» (retirado); Kindle,
      Google y Steam solo se leen (sus botones avisan con un mensaje, y Rust
      no escribe la configuración del agente ni el almacén seguro).
      Ojo con el patrón: un `Container` de Flutter con `padding` y `Border.all`
      suma 1 px de borde al relleno (aquí el borde es una capa encima).
- [x] Completadas (desde Ajustes): resumen con cifras y anillo semanal,
      Hoy / Esta semana / Más antiguas de 10 en 10, reabrir con el círculo o
      con «⋮ › Recuperar tarea», «Estadísticas rápidas» (también en diálogo),
      «Recuperar una tarea» y «Resumen semanal» con sus flechas y «Copiar».
      El resumen sigue contando gastos, enfoque, diario y viajes aunque esas
      pantallas no se migren (se leen del JSON tal cual).
      Diferencia: el texto del resumen no se puede seleccionar con el ratón;
      se copia entero con «Copiar».
      Ojo: en escritorio Flutter usa densidad compacta, así que los botones
      que piden 38 de alto miden 30 y el `IconButton` de 34 mide 26.
- [x] Esc cierra el diálogo o menú de encima en todas las pantallas (antes
      solo salía de pantalla completa), como en Flutter.
- [x] Notas: lista y cuadrícula ordenables (fijadas aparte), ficha con
      editor de bloques que guarda al dejar de escribir, «Nueva nota» con
      plantillas, emoji, categorías e imágenes, archivadas y nota rápida desde
      Hoy (también con Ctrl+Mayús+N).
- [x] Biblioteca: portadas, columnas y panel de un tipo con sus filtros;
      panel lateral (Recientes, Años y Totales); menú del clic derecho,
      borrar, progreso y valoración al completar; editor de obras y de
      propósitos; ficha con Información, Citas, Estadísticas y Logros; lista
      entera de un tipo; citas de la cabecera y «Tu año de lectura» (todas
      sus pestañas y vistas).
      Ajustes → Marcos de Biblioteca permite elegir un color para cada estado.
      Los menús separan las acciones de estado de «Editar portada y datos» y
      se puede seleccionar y copiar el texto de las fichas y de la colección.
      Los botones del pie mantienen sus etiquetas en una línea. Los editores
      empiezan directamente por sus campos y Colecciones muestra la rejilla
      sin cabecera plegable cuando solo hay un grupo visible.
      Las colecciones mixtas aparecen en cada sección aplicable y en «De varios
      tipos». Cada tarjeta abre la colección filtrada como se está mostrando.
      En Biblioteca y Propósitos, el botón derecho sobre el espacio libre
      abre las opciones de alta manual. Las acciones de cabecera tienen
      ayuda al pasar el ratón y las etiquetas de portada comparten fila si caben.
      Las series se guardan por temporadas numeradas y comparten la portada
      al incorporarse. Los propósitos también se cuentan por temporada.
      La ficha muestra el número de temporada y abre «Ver temporadas», con
      las acciones de edición de Colecciones. Wrapped cuenta las temporadas
      por separado y destaca las series cuyas temporadas conocidas ya has visto.
      Los mangas con tomos se registran por entrega desde «Ver tomos». Cada
      entrega conserva estado, portada y capítulos propios. Wrapped distingue
      libros y tomos, y señala cuándo se terminan todos los tomos disponibles.
      La portada del tomo omite la etiqueta de saga si repite su título.
      En una colección abierta, arrastrar una portada dentro de su apartado
      o una cabecera cambia el orden. Se guarda la posición en la que se
      soltó y el orden de las obras ocultas se conserva.
      Al dividir una ficha antigua, la fecha y el progreso detallado quedan en
      la temporada identificada. Las anteriores se marcan vistas si el progreso
      indica que ya se llegó a una posterior, sin asignarles un día de visionado.
      Las películas con título en castellano conservan el título original
      al comienzo de sus notas, junto con la sinopsis y las notas previas.
      Cuando el original está en otro idioma, se anota también el título en
      inglés. El incremento de episodios y capítulos se ofrece en obras
      pendientes o en curso.
      Los mangas del catálogo tienen una ficha por serie. Desde **Ver tomos**
      en la ficha se abre la colección para consultar y cambiar el estado de cada
      tomo.

      En el selector de portada de Colecciones, las miniaturas y los botones se
      ajustan al ancho del diálogo. Si hay muchas portadas, la cuadrícula se
      desplaza en vertical.

      «Citas de tus libros» se abre en «Por libro». A la izquierda aparecen las
      portadas y el número de citas. A la derecha, las del libro elegido se pueden
      ordenar por página o por fecha. «Todas» muestra la lista conjunta y ambas
      vistas comparten la búsqueda y el filtro «Con nota». Cuando KOReader guardó
      la fecha del subrayado, aparece junto a la página y el capítulo.
      El libro con la última cita añadida aparece primero por separado. Los demás
      libros abiertos se ordenan por su última cita. Los terminados se agrupan por
      saga o, si no tienen saga, por autor, y los grupos más recientes aparecen
      primero según sus citas y fechas de finalización. Arrastra los libros dentro
      de su grupo para guardar un orden personal.

      En Biblioteca, «Editar cita» abre un diálogo amplio. La cita y la nota
      personal tienen sus propios controles de negrita, cursiva, subrayado y
      tachado. El botón «» rodea la selección con comillas angulares o coloca
      el cursor entre ambas comillas. El formato se conserva al volver a abrir
      la cita.
      La portada de un libro en curso muestra las páginas de la edición aunque
      todavía no se haya registrado la página actual.
- [x] Colecciones: secciones plegables con sus tarjetas y búsqueda; la saga
      abierta (Ver, «Añadir todas»/seleccionar con confirmación, quitadas,
      apartados plegables); portadas con quitar/añadir; ficha de la obra del
      catálogo (estado, «Avisarme ese día», Anterior/Siguiente con flechas);
      menús del clic derecho; portada de la tarjeta (obra, pegar o archivo);
      borrar colección; editor de obras del catálogo. Las chapas de saga y
      universo abren su colección.
      Diferencias: las tarjetas no crecen al pasar el ratón y la saga sin
      imagen de fondo no usa la portada desenfocada (GPUI no escala ni
      desenfoca); «Ver» usa marcas en vez de casillas; al abrir una saga desde
      una chapa se cierra la ficha (Flutter la dejaba debajo).
      Portadas y apartados se reordenan arrastrando, con la vista previa del
      orden; diferencias: las demás portadas saltan a su sitio sin deslizarse
      y la cabecera arrastrada no se limita al eje vertical.
      Otras de Biblioteca: el globo de ayuda sale sin retraso, el texto de
      las citas no se selecciona con el ratón y los degradados de las
      gráficas van relativos al trazo.
- [x] Avisos (`todo-avisos`): mismos avisos que Flutter (tareas, comienzo
      y cierre del día, cobros de pagos fijos), programados en Windows desde
      un hilo propio que agrupa los cambios. Identidad propia
      `AlejandroAfonso.Todo.Rust`; con los datos reales retira los avisos que
      dejó programados Flutter para que no lleguen repetidos. «Enviar prueba»
      y «Probar alarma importante» funcionan ya.
      Diferencia: la alarma importante es un aviso de Windows de tipo alarma
      (suena en bucle con «Posponer» 5 minutos y «Detener») en vez de la
      ventana propia de Flutter; funciona también con la app cerrada.
      Mientras se use la copia de datos NO se programa nada (duplicaría los
      de Flutter): se activa solo al pasar a `Documents\Todo`.
- [x] Una sola ventana: la segunda instancia pasa su enlace por un puerto
      local (47631) y se cierra. Pulsar un aviso abre `todo-rust:tarea/<id>`
      (registrado solo por la compilación release): Hoy con esa tarea.
- [x] «Crear copia ahora»: confirmación, guarda lo pendiente, lanza
      `tooling/backup_todo_data_full.ps1` y cierra la app; el guion la vuelve
      a abrir. Solo con los datos reales (con la copia de la migración avisa
      como antes, para que la rotación no borre copias buenas).

- [x] Club de lectura (en Libros): «Por clubes» y «Por fecha», tarjetas
      con hoja de calendario, «Próxima» y «Por confirmar»; menú (añadir a
      Biblioteca, Goodreads, editar, quitar) y editor de sesión con
      sugerencias de libros y clubes.
- [x] Wrapped (Libros, Pantalla, Juegos y General): las mismas
      diapositivas, reproductor con música y transiciones, «Personalizar»
      (portada, libro del año, colores, música, diapositivas y qué cuenta) y
      el aviso de Wrapped listo. «Descargar» guarda las imágenes y el vídeo
      a 1080×1920 y 30 fps (vídeo con ffmpeg) dibujando en una ventana
      oculta, con progreso y cancelar. Para probar sin abrir la app:
      `todo-rust --exportar-wrapped libros 2026 <carpeta> [video]`.
      Comparado con el vídeo exportado desde Flutter: misma disposición.
- [x] Diario: recuerdos de un día como hoy, ánimo de las dos últimas
      semanas, entradas por mes y editor del día (ánimo, texto, foto,
      cambiar de día y eliminar). Las fotos nuevas van a
      `Documents\Todo-rust\journal`.
- [x] Viajes: activos y archivados, próximos y pasados con su cuenta
      atrás, editor (con la maleta de Ropa al crear), detalle con reservas,
      documentos (PDF o enlace), maleta asociada, archivar y eliminar. Los
      PDF nuevos van a `Documents\Todo-rust\trips`. El calendario y el
      resumen leen ya los viajes tipados (antes un viaje salía un solo día).
- [x] Plantas: rejilla con búsqueda y píldoras de ubicación y seguridad
      para gatos, ficha (cuidados, rutinas, fuentes y notas), historial
      visual con comparación de dos fotos, editor con imagen y rutinas que
      crean y mantienen sus tareas en la categoría «Plantas», archivar y
      eliminar (con sus tareas). Las imágenes nuevas van a
      `Documents\Todo-rust\plants`. Como en Flutter, los botones de imagen
      del editor apenas se ven en modo oscuro (fondo claro fijo y tinta del
      tema).
- [x] Recetas: catálogo con búsqueda, píldoras (todo, favoritas y
      categorías) y corazón de favorita; ficha con ingredientes
      (condimentos marcados), pasos, crear compra, planificar cocina,
      editar y archivar; editor con imagen (elegir o pegar); importar desde
      una dirección web (schema.org) o un JSON; lista de la compra a mano.
      Menús semanales: tarjetas con sus platos, semana abierta con
      selección por días y comidas, lista consolidada con precios, comprar
      la semana o una selección y editar la planificación (elegir receta
      por comida). Las compras crean listas en «Compras» como Flutter. Las
      imágenes nuevas van a `Documents\Todo-rust\recipes`. Cambio
      respecto a Flutter: «1 comida planificada» en singular.
- [x] Compras (pestaña de Hogar) como lista de deseos: búsqueda,
      píldoras de estado, prioritarias, categorías y subcategorías,
      carpetas por subcategoría (desagrupar y agrupar de nuevo), ficha con
      precios y enlace, menú del botón derecho, editor con opciones de
      compra e imagen, comprado o pendiente y eliminar. Sin seguimiento de
      precios ni avisos (decisión de Ale). Las imágenes nuevas van a
      `Documents\Todo-rust\shopping`.
- [x] Gastos y pagos: vista mensual (gasto por categoría, balance de
      los últimos meses, historial con editar, duplicar y borrar), resumen
      rápido, últimos movimientos, filtros (texto, categoría, método,
      recurrentes) y exportar JSON o CSV al portapapeles; resumen anual con
      tabla por categoría y mes; pagos fijos (registrar cobro, editar,
      eliminar, activar), categorías y métodos de pago con su interruptor.
      Datos tipados en `todo-dominio/src/gastos.rs`. Cambio respecto a
      Flutter: «Mayor categoría» muestra «-» si no hay gastos.
- [x] Enfoque: solo la cabecera y un aviso de sección vacía, como
      marcador (decisión de Ale). Con esto todas las secciones del menú
      están en Rust (Conocimiento y el modo mini quedan fuera).
- [x] Comprobar pantallas sin tocar la de verdad: `TODO_RUST_DATOS=<copia>
      todo-rust --comprobar <carpeta> seccion:journal clic:x,y foto:nombre…`
      abre la app en una ventana oculta, simula ratón y teclas y guarda
      capturas (pasos en `todo-ui/src/comprobar.rs`). Lanzarlo con
      `Start-Process -WindowStyle Hidden` para no abrir consolas.
- [x] Pasada de limpieza: `cargo clippy --workspace --all-targets` sin
      ningún aviso (funciones de 40 líneas como mucho y 5 parámetros) y
      `cargo fmt` aplicado. Comprobado con capturas que no cambia nada:
      las 17 secciones (`target/capturas_todas.ps1`), las 83 diapositivas
      de Wrapped (`--exportar-wrapped`) y los editores de Plantas, Hogar
      y Compras se ven igual que antes, píxel a píxel.

- [x] Documentación final: «Todo en Rust: guía de pantallas» (Claude Docs)
      con qué hace cada pantalla, sus capturas (Rust en ventana oculta a
      1920×1040 lógicos sobre una copia de los datos,
      `target/capturas_doc4.ps1`) y la columna de importancia para Ale.
- [x] Comprobado: Categorías con ventana estrecha pone el detalle debajo
      en dos columnas, como Flutter; el título del editor de Notas sale ya
      con el borde de foco. El espaciado de párrafos del editor de Notas se
      queda como está en Rust (decisión de Ale).
- [x] La página ya no se sale de la ventana cuando es más estrecha que la
      pantalla (Notas la ensanchaba): el hueco de la página en la raíz
      lleva `min_w_0`.

- 2026-12-02: cambio final. Rust (1.0.0) es la app diaria sobre los datos
  reales de `Documents\Todo`; `TODO_RUST_DATOS` solo para pruebas. Avisos:
  se tolera que Windows no sepa decir si están activados (sin acceso con el
  AUMID) y un fallo suelto ya no corta el resto (88 = 88 con Flutter). Pulsar
  un aviso abre la tarea y «Crear copia ahora» hizo una copia real correcta.
  Icono y versión en el exe (`build.rs`), `tooling/instalar.ps1` instala en
  `%LOCALAPPDATA%\Programs\Todo-rust` y cambia los accesos (copia de los
  originales en `%LOCALAPPDATA%\Todo\accesos_flutter`). Flutter se conserva.
  La copia semanal también espera a que `todo-rust` esté cerrado.

- 2026-12-02: puente local como el de Flutter (`todo_almacen::puente` +
  `todo_aplicacion::puente`): con Rust abierto, el agente Kindle y el
  adaptador de ChatGPT mandan sus órdenes a la app (agenda, libros, marcas,
  lectura de KOReader, tareas y notas del MCP) con recibos por `request_id`.
  Steam por el MCP se hizo después (abajo). Probado en real: agenda, libros y Hoy.

- Kindle y Steam (2026-12-02): botones de Kindle en Ajustes (activar con
  Todo cerrado, revocar, instalar el complemento). Steam desde Rust con la
  misma conexión guardada por Flutter: guardar y comprobar, ver juegos y
  logros, desconectar, limpiar la lista de deseados (token de sesión),
  actualizar logros de la vista y de la ficha en Biblioteca, y las órdenes
  de Steam del MCP por el puente (en segundo plano). Campo de texto con
  clave oculta.

- Google Calendar (2026-12-02): conexión OAuth (PKCE, servidor local en
  127.0.0.1, `todo_almacen::google`) con la misma sesión y ajustes que
  Flutter; lectura incremental con `syncToken` (completa cada 60 días o si
  Google lo pide), subida y borrado de eventos y de tareas enlazadas.
  Sincroniza al abrir, cada 5 minutos, tras cada cambio y con «Sincronizar
  ahora». La sesión guardada caducó el 16/11 (la app OAuth está en modo de
  prueba: los permisos duran 7 días); hay que desconectar y conectar.

- Rendimiento (2026-12-02, `target/medida/medir.ps1`, 3 arranques de cada
  una con la misma copia de datos): Rust usa 110 MB al abrir frente a 195 de
  Flutter, 165 MB privados tras 33 cambios de sección frente a 470, y 45 ms
  de CPU por cambio de sección frente a 120. Instalada ocupa 49 MB frente a
  489. La ventana tardaba 2,3 s: al abrir se comprobaba la sesión vieja del
  puente llamando a un puerto cerrado, que en Windows tarda 2 s en fallar.
  Arreglado: ahora sale con todo dibujado en ~0,5 s (Flutter enseña la
  ventana vacía a los 0,4 s y la rellena después). En reposo Rust gasta
  ~1,8 % de un núcleo frente a 0,8: es el hilo de vsync de GPUI, que
  invalida la ventana en cada refresco de pantalla; no compensa parchearlo.
  `TODO_RUST_TIEMPOS=<archivo>` apunta los tiempos de cada paso al abrir.

- Agente del Kindle en Rust (2026-12-02, crate `todo-agente`, binario
  `todo_lan_agent.exe` con el icono de Todo): sustituye al de Dart (65 MB de
  memoria) y usa ~2 MB. Solo Kindle: agenda, libros, marcas, lectura, lore
  (diccionarios StarDict desde Obsidian) y `/v1/health`; Android retirado.
  Mismo certificado y huella, mismo puerto 47832, mismos archivos de
  `%LOCALAPPDATA%\Todo\lan_sync`. Con Todo abierto pasa las órdenes al
  puente; con Todo cerrado las hace él si la marca `kindle_enabled` existe.
  La app Rust toma el candado de escritor (`todo_state.json.lock`) mientras
  está abierta, como Flutter. Se instala en
  `%LOCALAPPDATA%\Programs\Todo\todo_lan_agent.exe` (la carpeta de Flutter:
  la tarea «Todo - Android local» y la regla del cortafuegos apuntan ahí);
  el de Dart queda como `todo_lan_agent.dart.exe`. `tooling/instalar.ps1` lo
  compila e instala. OJO: al borrar Flutter hay que conservar ese exe (o
  mover tarea y regla del cortafuegos, que pide administrador).

## Pendiente

- Notas: separación de los títulos de bloque.

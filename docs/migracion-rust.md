# Migración de Todo a Rust

> **Estado: cerrado (2 de diciembre de 2026).** La migración está hecha y la
> app de Rust es la de diario sobre los datos reales. Lo hecho y lo pendiente
> está en `rust/PROGRESO.md`. Este documento queda como historia del plan; sus
> normas de código (§5) siguen vigentes. Las preguntas de §10 ya están
> respondidas (ver «Alcance acordado») y la fase Mac (§3, Fase 8) no se hará
> mientras Ale no tenga un Mac. El MCP sigue en Python: en Rust solo está el
> puente local que usan el Kindle y el adaptador de ChatGPT con Todo abierto.

Documento de planificación escrito el 27 de noviembre de 2026, antes de tocar código.

Objetivo de Ale: pasar Todo de Flutter/Dart a Rust, solo para **Windows y Mac**, sin móvil, con **todas las funciones actuales**, con la **UI exactamente igual** y aprovechando el cambio para dejar el código con buenas normas, sin los bloques y archivos gigantes de ahora. La app es solo para Ale: nada de escalabilidad ni de usuarios en general.

---

## Alcance acordado con Ale (27-11-2026)

**Entra en la migración solo lo que aparece en la barra lateral:** Hoy, Notas, Proyectos, Categorías, Calendario, Biblioteca, Hogar, Miniaturas, Ropa y Ajustes. Todo lo demás queda **fuera por ahora**: Conocimiento (editor de bloques, visor PDF y reproductor), Wrapped, Diario, Enfoque, Plantas, Recetas, Compras y seguimiento de precios, Gastos, Viajes, Completadas como pantalla propia, modo mini y Club de lectura, salvo que se demuestre que forman parte de una de las diez pantallas.

> **Alcance ampliado (Ale, 2026-11-30):** entra TODO salvo Conocimiento y el modo mini: también Completadas, Club de lectura, Wrapped, Diario, Viajes, Plantas, Recetas, Gastos, Compras (solo como lista de deseos, sin avisos ni seguimiento de precios) y Enfoque (solo una pantalla vacía de marcador). El resto de este apartado queda como historia del plan inicial.

Respuestas de Ale: sin Android (se retira), sin Mac por ahora (se diseña con capa de plataforma pero solo se prueba Windows), «igual» = posiciones, tamaños, colores, fuentes y comportamiento, el gemelo 3D sigue como vista web, el MCP en Python se mantiene hasta que el de Rust pase las pruebas, la versión Rust trabaja con una copia de los datos, no habrá funciones nuevas durante la migración y el orden de pantallas lo decide el plan.

Consecuencias del recorte:

- **Desaparecen los tres riesgos más caros:** editor de bloques (`appflowy_editor`), visor PDF (`pdfrx`) y vídeo/audio de Conocimiento (`media_kit`).
- El spike de §6.3 ya no incluye el editor de bloques ni el PDF.
- Lo que quede fuera sigue funcionando en la app Flutter actual, que se conserva instalada hasta que Ale decida cerrar esa parte. Hasta entonces, la entrada a lo excluido es la app antigua.
- Los datos de las áreas excluidas **se conservan intactos** en el JSON (campo `extra`, §5.5): la app Rust no los pierde aunque no tenga pantalla para ellos.
- **Por confirmar:** si el gemelo 3D y Home Assistant cuentan dentro de Hogar, y si Completadas y la ficha de detalle de Biblioteca hay que incluirlas. El plan las trata como parte de Hoy y de Biblioteca.

---

## 0. Resumen en diez líneas

1. **Estrategia:** migrar poco a poco (patrón «estrangulador»), nunca reescribir de golpe. La app Flutter sigue siendo la que se usa a diario hasta que la versión Rust la iguala.
2. **Orden:** primero lo que no tiene pantalla (núcleo de datos, agente LAN/Kindle, servidor MCP), después el diseño visual y las pantallas de la más simple a la más compleja.
3. **Contrato de datos:** el archivo `runtime/todo_state.json` no cambia de formato durante la migración. Lo leen Flutter, Python, el Kindle y el nuevo Rust a la vez; por eso es la red de seguridad.
4. **UI recomendada:** **GPUI** (con la librería `gpui-component`), condicionada a un **spike de 2 semanas** con criterios claros de abandono. Plan B: **Slint**.
5. **«Exactamente igual»** se define como mismas posiciones, tamaños, colores, tipografías y comportamiento, comprobado con capturas comparadas. El suavizado de texto de Skia (Flutter) y el de Rust no será idéntico al píxel; eso no se puede garantizar con ningún framework.
6. **Reglas de código:** archivos de 300 líneas como máximo, funciones de 40, vistas sin lógica, un único escritor de datos con cola y errores de guardado visibles, y comprobaciones automáticas que rechazan lo que se pase del límite.
7. **Android:** retirarlo (congelar su código en una rama/etiqueta). El Kindle sigue funcionando porque depende del agente, que se reescribe en Rust con el mismo protocolo.
8. **MCP:** se reescribe en Rust, pero **después** del núcleo, y con las herramientas actuales como especificación de pruebas.
9. **Gemelo 3D:** el visor Three.js (JavaScript) se conserva y se incrusta en una vista web. Rust 100 % puro aquí significaría rehacer el 3D, y no compensa.
10. **Lo difícil de verdad:** el editor de bloques de Conocimiento (hoy `appflowy_editor`), el visor de PDF, el vídeo y la entrada de texto con tildes. Se prueban en el spike antes de comprometerse.

---

## 1. Qué hay hoy (análisis del repo)

Medido sobre la carpeta del proyecto:

| Zona | Archivos | Líneas | Comentario |
| --- | ---: | ---: | --- |
| `lib/presentation/` | 69 | ~68.300 | 68 % del código. Casi todo en `shell/` (48.500 líneas) |
| `lib/application/` | 27 | ~10.600 | `TodoWorkspace` repartido en 18 archivos `part` |
| `lib/services/` | 36 | ~10.600 | Integraciones: Steam, Home Assistant, calendario, copias, notificaciones… |
| `lib/domain/` | 38 | ~5.400 | Entidades y contrato del snapshot |
| `lib/mobile/` | 13 | ~3.800 | App Android |
| `lib/data/` | 7 | ~500 | Almacén local con archivo |
| `packages/todo_core/` | — | ~2.500 | Lógica compartida con el agente y el Kindle |
| `lan_sync_agent/` | — | ~1.250 | Agente HTTPS ligero (puerto 47832) |
| `mcp_server/` (Python) | — | ~11.500 sin entornos | MCP, adaptador de ChatGPT, herramientas por área |
| Nativo Windows (`windows/runner`) | — | ~1.100 C++ | Barra de tareas, alarma importante |
| `kindle/` (Lua + sh) | — | ~1.800 | Complemento de KOReader, no se migra |
| Pruebas | 73 archivos | 170 `testWidgets`, 259 `test` | Se reutilizan como especificación |

En total, unas **100.000 líneas de Dart** en `lib/` y 120.000 con paquetes y pruebas.

### Los problemas de estructura que quiere corregir Ale

- **33 archivos de más de 1.000 líneas** y 59 de más de 500. Los mayores: `miniatures_page.dart` (3.726), `library_colecciones.dart` (3.051), `calendar_page.dart` (2.931), `recipes_page.dart` (2.502), `expenses_page.dart` (2.485), `inbox_page.dart` (2.295), `today_page.dart` (2.273), `library_editor.dart` (2.181), `knowledge_service.dart` (2.083).
- **67 archivos usan `part of`**: es una forma de partir un archivo sin separar de verdad las responsabilidades (todo comparte el mismo espacio de nombres y el mismo estado). `app_shell.dart` y `TodoWorkspace` son los ejemplos principales.
- **`TodoWorkspace` es la fuente de verdad de todo** (tareas, ropa, hogar, biblioteca, gastos, miniaturas…), y `AppShell` lo observa entero, así que cualquier cambio reconstruye mucho.
- La propia auditoría (`AUDITORIA_RENDIMIENTO.md` y `AUDITORIA_INTEGRAL_2026-09-28.md`) ya lista: guardados sin cola (`_persist` con varios puntos de entrada), escrituras concurrentes MCP↔Flutter, falta de estado visible de error al guardar, decodificación de imágenes en el hilo de la interfaz.
- Mezcla de lógica y pantalla: hay 126 `showDialog` y 105 `TextField` repartidos por las páginas, no por componentes reutilizables.

### Lo que juega a favor

- Hay un **dominio ya separado** (`domain/`, `todo_core`) con un contrato JSON claro.
- Hay un **candado de archivo** (`todo_state.json.lock`) que ya coordina a la app con el agente.
- Hay **259 + 170 pruebas** y capturas de revisión de UI: sirven de especificación.
- El tema está concentrado en `todo_theme.dart` (242 líneas) y usa pocas tipografías (Plus Jakarta Sans, Fraunces, Cormorant Garamond, Bricolage Grotesque y las fuentes propias `Titular`/`Texto`/`Serif`).
- Supabase está desactivado: se elimina en vez de migrarse.

### Dependencias de Flutter y su equivalente en Rust

| Hoy (Dart) | En Rust | Dificultad |
| --- | --- | --- |
| `flutter_riverpod` | Modelo propio de GPUI (`Entity`) o cola de comandos; sin librería extra | Media |
| `sqlite3` (FTS5) | `rusqlite` con SQLite incluido | Baja |
| `supabase_flutter`, `oauth2` | Supabase se elimina; OAuth del calendario con la caja `oauth2` + redirección local | Baja |
| `http` | `reqwest` | Baja |
| `image`, `archive`, `crypto` | `image`, `zip`, `sha2` | Baja |
| `timezone` | `chrono` + `chrono-tz` (o `jiff`) | Baja |
| `flutter_secure_storage` | `keyring` (Credential Manager en Windows, Llavero en Mac) | Baja |
| `file_selector` | `rfd` | Baja |
| `url_launcher` | `open` | Baja |
| `super_clipboard` (imágenes) | `arboard` | Baja |
| `multicast_dns` | `mdns-sd` | Baja |
| `flutter_local_notifications` + puente C++ de alarma | `windows` (toast) / `notify-rust` o API nativa en Mac | Media |
| `google_fonts` | Fuentes incluidas en el ejecutable (no descargarlas) | Baja |
| `just_audio` (sonidos y música ambiente) | `rodio` + `symphonia` | Baja |
| `media_kit` (vídeo, fondo de monitor y Wrapped) | `libmpv` o `ffmpeg` mediante una caja de enlace | **Alta** |
| `pdfrx` (visor PDF) | `pdfium-render` | **Alta** |
| `appflowy_editor` (Conocimiento) | Editor de bloques propio | **Muy alta** |
| `flutter_inappwebview` (gemelo 3D) | `wry` (WebView2 / WKWebView) | **Alta** (incrustarlo en la ventana) |
| `mobile_scanner`, `qr_flutter`, `workmanager` | No hacen falta sin móvil | — |
| `win32_registry`, scripts `.ps1` | `windows`/`winreg` detrás de un trait de plataforma | Media |

---

## 2. Principios de la migración

1. **Cada paso deja la app usable.** Nunca hay un periodo largo con «la app no funciona».
2. **Un solo contrato de datos.** El JSON actual manda. Rust lo lee y lo escribe conservando campos que no conoce (ver §5.5), de modo que no se pierde nada si Flutter o Python escriben campos nuevos.
3. **Paridad primero, mejoras después.** Cada pantalla se migra con el mismo comportamiento. Las mejoras (cola de guardado, errores visibles) se hacen en el núcleo, no cambiando la pantalla.
4. **No se portan archivos, se portan funciones.** Cada archivo grande de Dart se parte en módulos pequeños al migrarlo (una «ficha de migración» por pantalla, ver §3.4). Traducir línea a línea los 3.700 líneas de miniaturas sería repetir el problema.
5. **Las pruebas actuales son la especificación.** Se portan antes que el código que prueban.
6. **Una prueba antes que el cambio.** Si algo se rompe, Ale vuelve a un commit anterior (decisión ya tomada: todo en `main`).
7. **Datos intactos.** Antes de cada hito, copia con `tooling\guardar_antes_de_cambio.ps1`. La versión Rust trabaja con una **copia de los datos** hasta que se declare lista (ver §3.5).

---

## 3. Plan de migración por fases

Tamaños: S = días, M = 1-2 semanas, L = 3-6 semanas, XL = 2 meses o más. Son estimaciones gruesas con ayuda de IA y a ritmo de hilos de trabajo, no compromisos. Cada fase tiene **criterio de salida** y no se empieza la siguiente sin cumplirlo.

### Fase 0 · Red de seguridad y reglas (M)

Sin escribir Rust de producto todavía.

- **Capturas de referencia de cada pantalla** de la app Flutter actual: modo claro y oscuro, 1080p y 2K, con datos reales (ya hay práctica de revisión en `revision-ui.md` y `REVISION_VISUAL_TEMAS.md`). Se guardan en `docs/referencia-ui/`. Sirven para comparar la versión Rust.
- **Inventario de funciones**: lista de cada pantalla, diálogo, menú contextual, atajo y argumento de arranque (`--section=`, `--new-task`, `--compact`…). Es la lista de paridad.
- **Instantáneas de datos**: 3 o 4 `todo_state.json` reales (con datos personales, solo en local, nunca en un repositorio público) para pruebas de ida y vuelta.
- **Extraer los tokens de diseño** de `todo_theme.dart`: colores, radios, sombras, espaciados, tamaños de texto, por tema.
- **Escribir las reglas de código** de §5 y las comprobaciones automáticas (script y configuración de `clippy`).
- Decidir **versión de Rust fija** (`rust-toolchain.toml`) y el nombre del espacio de trabajo.

*Criterio de salida:* inventario y capturas completos; reglas aprobadas por Ale.

### Fase 1 · Espacio de trabajo y núcleo de dominio (L)

Crear el espacio de trabajo Cargo (ver §5.1) y migrar **solo lógica pura**, sin interfaz:

- Entidades y enums de `domain/` y `todo_core` (`Tarea`, `Proyecto`, `Categoria`, `ElementoBiblioteca`, ropa, hogar, recetas, plantas, gastos, miniaturas, viajes…).
- Lectura y escritura del snapshot con `serde`, **conservando campos desconocidos**.
- Lógica de producto que hoy está en `TodoWorkspace*` y servicios puros: día lógico configurable, recurrencias, agenda, filtros y ordenaciones, estadísticas de lectura, Wrapped, resúmenes, enlaces a Goodreads/Letterboxd/Steam, etc.
- Port de las pruebas Dart de dominio a pruebas Rust.

Prueba clave: **ida y vuelta**. Para cada `todo_state.json` real: leerlo en Rust, escribirlo y comprobar que es equivalente al original (mismo contenido JSON, orden de claves aparte). Si falla un solo campo, no se sigue.

*Criterio de salida:* ida y vuelta perfecta con todos los snapshots; pruebas de lógica portadas en verde.

### Fase 2 · Almacén de datos con escritor único (M)

Se hace antes que ninguna pantalla porque arregla los fallos conocidos de la auditoría:

- **Un único escritor** (un hilo/tarea con cola). Todo cambio entra como comando; nada escribe a la vez.
- Escritura atómica: archivo temporal, `fsync`, renombrado, copia `.previous`.
- **Candado compatible** con el actual `todo_state.json.lock` mientras convivan procesos Flutter, Python y Rust.
- Número de revisión para detectar que otro proceso cambió el archivo.
- **Estado de guardado visible** (guardado / guardando / error) que luego mostrará la UI.
- Integración con el sistema de copias actual (`Documents\Todo Backups`, rotación de 2, duplicado en E:).
- Pruebas de fallo: disco lleno, archivo bloqueado, proceso muerto a mitad de escritura, dos escritores.

*Criterio de salida:* pruebas de fallo en verde; el almacén Rust puede sustituir al de Dart sin cambiar el archivo.

### Fase 3 · Servicios sin pantalla (L)

Cada servicio es una caja aparte con su prueba, y se pueden entregar uno a uno:

1. **Agente LAN / Kindle** (`lan_sync_agent`, 1.250 líneas): HTTPS en el puerto 47832, certificados, mDNS, perfiles de credencial limitados, `/v1/kindle/agenda`, `/books`, `/completions`, `/reading`, cola sin conexión. Con `axum` + `rustls`. Es el mejor primer entregable real: es un proceso aparte, ya tiene pruebas en Lua (`kindle/tests`) y scripts (`test_lan_sync_*.ps1`) que sirven de comprobación. **El protocolo v1 no cambia**, así el Kindle no se toca.
2. **Servidor MCP** (ver §7.2).
3. **Steam** (biblioteca, horas, logros, lista de deseados, caché de diez minutos).
4. **Home Assistant** (`home_assistant_controller.dart`, 1.667 líneas): HTTP y WebSocket.
5. **Calendario** (Google OAuth y REST), **notificaciones**, **alarma importante**, **copias completas**.
6. **Seguimiento de precios**: adaptador contra la API local de `changedetection.io` (ver §7.5).
7. **Capa de plataforma** (`todo-platform`): rutas de usuario, barra de tareas, notificaciones, inicio automático, abrir carpetas. Todo lo que hoy es `USERPROFILE`, PowerShell o C++ se esconde detrás de un trait, con la implementación de Windows primero y la de Mac después.

*Criterio de salida:* el agente Rust sustituye al Dart en la instalación y el Kindle sigue funcionando (agenda, marcas y lectura), incluido el reinicio automático tras caída (regla de AGENTS.md).

### Fase 4 · Spike de interfaz (S-M, **dos semanas máximo**)

Antes de comprometerse con un framework de UI. Detalle en §6.3. Resultado: decisión GPUI o Slint, por escrito, con capturas.

### Fase 5 · Sistema de diseño y shell (L)

- Crate `todo-ui-kit`: tokens (colores, espaciados, tipografías, radios), temas claro/oscuro, y los componentes base: botón, chip, campo de texto, selector, menú contextual, diálogo, tarjeta, portada, barra de filtros, tooltip, aviso inferior, reordenar por arrastre, etc.
- **Una sola implementación de cada patrón de alineación.** Ejemplo: la barra de Biblioteca (chips de categoría a la izquierda y filtros en la misma fila a la derecha, en todas las pestañas) es **un componente**, no código repetido por pestaña. Así la regla de alineación de Ale se cumple por construcción.
- Shell: barra lateral, navegación, reproductor, modo compacto (`--compact`), argumentos de arranque (`--section=…`, `--new-task`, `--quick-capture`), icono en la barra de tareas.
- Galería de componentes (una pantalla interna con todos los componentes en ambos temas) para revisar alineaciones de un vistazo.
- Herramienta de **comparación de capturas** (`tooling/comparar_ui`): toma la captura Rust, la de referencia Flutter, y marca diferencias de posición y color.

*Criterio de salida:* la galería y el shell vacío coinciden con la referencia en ambos temas y en 1080p y 2K.

### Fase 6 · Pantallas, de la más sencilla a la más compleja

Cada pantalla es un hito independiente: ficha de migración, componentes, vista, pruebas, comparación de capturas, aprobación de Ale.

| Orden | Pantallas | Tamaño | Riesgo principal |
| ---: | --- | :-: | --- |
| 1 | Hoy, Proyectos, Categorías | L | Es lo que más usa Ale; reordenar por arrastre, subtareas con sangría |
| 2 | Notas | M | Captura rápida y conversión de notas en tareas o proyectos |
| 3 | Calendario | M | Alineación de semanas y eventos |
| 4 | Ajustes (con secciones plegadas por defecto) | M | Muchas opciones, pero simples |
| 5 | Ropa, Miniaturas | L | Cuadrículas de imágenes, importaciones, fichas |
| 6 | Hogar (y gemelo 3D si Ale lo confirma) | M-L | Incrustar la web (ver §7.3) |
| 7 | Biblioteca (pestañas, fichas, colecciones, propósitos) | XL | La más delicada: barra de filtros, portadas, chapas, efectos (borde plateado de 100 %), arrastre persistente |

**Fuera de alcance:** Conocimiento y modo mini (alcance ampliado el 2026-11-30; ver arriba).

La app Rust se prueba **junto a** la de Flutter, no encima (ver §3.5).

### Fase 7 · Cambio de instalación (S)

Cuando la lista de paridad esté completa:

1. Copia completa de datos.
2. La instalación de Windows pasa a ser el ejecutable Rust (el acceso de la barra de tareas apunta a él; versión visible en la barra).
3. Se conserva la última versión Flutter en una etiqueta de Git (`flutter-final`) y la instalada como respaldo unas semanas.
4. Se eliminan de `main`: `lib/` de Flutter, `windows/`, `android/`, `lib/mobile`, Supabase, dependencias Dart. El Python del MCP se retira cuando el MCP Rust pase todas las pruebas.

### Fase 8 · Mac (L, opcional y al final)

El código de la UI es el mismo (GPUI y Slint funcionan en macOS). Hay que:

- Implementar el trait de plataforma de Mac (notificaciones, llavero, rutas, inicio automático con `launchd`).
- Sustituir lo específico de Windows: scripts `.ps1`, registro, Tarea programada, `dxgi`…
- Probar en un Mac real. **Pregunta pendiente para Ale: ¿tiene un Mac disponible para probar?** Sin uno, la compatibilidad con Mac no se puede garantizar.
- Firma y notarización de Apple si se quiere instalar fuera de su propio equipo; para uso personal basta con ejecutarla localmente.

---

### 3.4 La ficha de migración (por cada pantalla)

Antes de tocar una pantalla se rellena una ficha corta en `docs/migracion/<pantalla>.md`:

1. Archivos de Dart que cubre y su tamaño.
2. Lista de funciones visibles (de la lista de paridad) y de acciones del menú contextual.
3. Estado que lee y comandos que lanza (nombres del dominio).
4. Descomposición en módulos Rust (máximo 300 líneas cada uno).
5. Pruebas de Dart que se portan.
6. Capturas de referencia.
7. Casos límite que Ale ya pidió (por ejemplo, las «Lecciones» de AGENTS.md: reglas de «Recientes», altura de cabecera de las fichas, etc.). **Todas las lecciones de AGENTS.md son requisitos funcionales** y se marcan como prueba o como comprobación de captura.

### 3.5 Convivencia entre Flutter y Rust durante la migración

El riesgo real es que **dos aplicaciones con estado propio en memoria escriban el mismo archivo**; es justo el fallo que ya apunta la auditoría.

Propuesta simple:

- Durante las fases 1-6, la app Rust trabaja con **su propia copia de datos** (`Documents\Todo-rust\runtime`), que se vuelve a copiar desde la real cuando Ale quiera (un comando). La app Flutter sigue siendo la que usa a diario. Así no hay riesgo de corromper datos reales.
- Cada pantalla Rust se estrena en **modo solo lectura** para comparar con Flutter lado a lado; la escritura se activa cuando pasan las pruebas.
- Los servicios sin pantalla (agente LAN, MCP) sí sustituyen a los actuales en la instalación real, porque son procesos que ya hoy toman el candado y escriben de forma coordinada.
- El cambio de «Flutter diario» a «Rust diario» se hace una sola vez, en la Fase 7.

La alternativa (ambas apps sobre los mismos datos, con una lanzando a la otra con `--section=X` para lo que falte) es más cómoda pero reintroduce justo el problema de concurrencia; no la recomiendo.

---

## 4. Qué hacer mientras dura la migración

- **Nuevas funciones:** si la zona ya está migrada, solo en Rust. Si no, en Flutter, anotadas en `docs/migracion/pendientes-paridad.md` para portarlas después. Congelar todo sería lo más limpio, pero Ale sigue usando y ampliando la app a diario.
- **Datos añadidos** (juegos, libros, ropa, plantas, propósitos) no necesitan compilar nada y no cambian.
- Las reglas de instalación de AGENTS.md (cerrar `todo.exe` sin preguntar, cambiar la versión en la barra de tareas, instalar siempre desde `main` y en release) se mantienen y se trasladan al script de instalación nuevo.
- `AGENTS.md` se actualiza en cada fase (mapa rápido nuevo, comandos de validación nuevos), conservando las «Lecciones».

---

## 5. Normas de código para el código nuevo

Pensadas para que **los fallos se eviten por diseño** y para que no vuelvan los archivos gigantes. Se aplican a todo el código nuevo, y muchas se comprueban con herramientas, no con buena voluntad.

### 5.1 Estructura del espacio de trabajo

Un espacio de trabajo Cargo con cajas pequeñas y un sentido único de dependencias (cada caja solo puede depender de las de más abajo):

```text
todo/
  Cargo.toml                 (espacio de trabajo, versiones fijas)
  rust-toolchain.toml
  clippy.toml
  crates/
    todo-dominio/            tipos y reglas puras. Sin entrada/salida, sin async, sin UI
    todo-aplicacion/         casos de uso: comandos, consultas, eventos. Sin UI
    todo-almacen/            snapshot JSON, escritor único, copias, candado
    todo-integraciones/      steam, home assistant, calendario, precios, oauth
    todo-plataforma/         trait + implementaciones Windows y Mac (notificaciones, rutas…)
    todo-ui-kit/             tokens, temas, componentes base. Sin lógica de producto
    todo-ui/                 pantallas (vistas + modelos de vista)
    todo-app/                binario principal: arranque, argumentos, ensamblado
    todo-agente/             binario del agente LAN/Kindle
    todo-mcp/                binario del servidor MCP
  tooling/                   scripts de comprobación e instalación
  docs/
```

Reglas de dependencia (se comprueban en un script):

- `todo-dominio` no depende de nada del proyecto ni de async ni de la UI.
- `todo-aplicacion` depende solo de `todo-dominio`.
- `todo-ui` no puede importar `todo-almacen` ni `todo-integraciones`: habla con la aplicación mediante comandos y consultas.
- `todo-agente` y `todo-mcp` reutilizan `todo-dominio`, `todo-aplicacion` y `todo-almacen`; **no hay segunda copia de la lógica** (hoy está duplicada entre Dart y Python).

### 5.2 Estructura de una pantalla

```text
todo-ui/src/pantallas/biblioteca/
  mod.rs            solo declara módulos y expone `Biblioteca`  (< 40 líneas)
  modelo.rs         ModeloBiblioteca: qué datos y qué filtros ve la pantalla
  acciones.rs       lo que hace el usuario (enum) y cómo se traduce a comandos
  vista.rs          compone las partes (< 150 líneas)
  partes/
    barra.rs        barra de filtros
    cuadricula.rs   cuadrícula de portadas
    ficha.rs        ficha de detalle
    menu.rs         menú contextual
    dialogos/…      un archivo por diálogo
  pruebas.rs
```

Una pantalla de 3.700 líneas como Miniaturas se parte así en unas 12-20 piezas de menos de 250 líneas.

### 5.3 Límites de tamaño (comprobados por script)

| Elemento | Objetivo | Límite duro |
| --- | ---: | ---: |
| Archivo `.rs` | 200 líneas | **300** |
| Función | 25 líneas | **40** |
| Función de vista (`render`) | 40 líneas | **60** (se parte en `fn cabecera()`, `fn cuerpo()`…) |
| Parámetros de una función | 3 | **5** (más → struct con nombre) |
| Anidación de bloques | 2 | **3** |
| Campos de un struct de estado | 10 | **15** |

Cómo se aplica:

- `clippy.toml`: `too-many-lines-threshold = 40`, `cognitive-complexity-threshold = 12`, `too-many-arguments-threshold = 5`.
- Script `rust/tooling/comprobar_tamanos.ps1` que **falla** si un archivo pasa de 300 líneas sin estar en su lista de excepciones (archivos heredados de antes del script, que se van partiendo). `instalar.ps1` lo ejecuta antes de compilar. Los `unwrap()` fuera de pruebas los vigila clippy (`unwrap_used`).
- Excepciones solo con comentario `// excepción-tamaño: motivo` y revisión de Ale. Los datos generados o tablas grandes viven en archivos de datos (`.json`, `.ron`), no en código.
- Sin `include!` ni equivalentes de `part of`: **un módulo = un archivo con responsabilidad única**.

### 5.4 Separación de interfaz y lógica

- **La vista solo dibuja.** No calcula filtros, ordenaciones, fechas, estadísticas ni reglas de negocio. Esas cosas viven en `todo-aplicacion` o `todo-dominio` y se prueban sin UI.
- Flujo de una sola dirección: **Acción del usuario → Comando → Aplicación cambia el estado → Evento → La vista se vuelve a dibujar**. La vista nunca modifica datos directamente.
- Cada pantalla tiene un **modelo de vista**: una estructura de datos ya preparada (texto formateado, listas ya filtradas, estados de botones). La función de vista es casi una traducción de ese modelo a elementos. El modelo se puede probar sin abrir ninguna ventana.
- Los diálogos son componentes con **entrada** (datos iniciales) y **salida** (resultado o cancelación), reutilizables; no se escriben diálogos nuevos dentro de las páginas.
- **Alineación por construcción:** ninguna vista pone márgenes ni tamaños sueltos. Se usan solo las piezas del kit (`fila_barra`, `fila_chips`, `tarjeta`, `cabecera_ficha`…) y los tokens (`ESPACIO_S`, `ESPACIO_M`…). Un comprobador rechaza números mágicos de píxeles en `todo-ui/src/pantallas/`.
- **Antes de dar por buena una pantalla**: captura real en ambos temas y en 1080p y 2K, comparada con la de referencia. Es la regla ya fijada por Ale («verificar con captura real antes de decir que está»).

### 5.5 Datos y estado

- **Tipos fuertes en lugar de textos sueltos:** identificadores propios (`IdTarea`, `IdLibro`), enumeraciones para estados, `Option` para lo opcional, sin valores centinela ni cadenas vacías con significado.
- **Un solo estado de aplicación**, dividido en **áreas** (`tareas`, `biblioteca`, `ropa`…) con su propio módulo, comandos y pruebas. Las pantallas se suscriben solo a su área, no a todo (corrige el problema de `AppShell` observándolo todo).
- **Un único escritor de datos** (§Fase 2). Prohibido escribir el archivo de datos desde ningún otro sitio.
- **Los comandos son funciones puras** `aplicar(estado, comando) -> Resultado<(estado, eventos), Error>`: mismos datos de entrada, mismo resultado. Sin reloj ni azar escondidos: la hora y los identificadores se inyectan, de modo que las pruebas son exactas.
- **Compatibilidad del JSON:** cada entidad guarda además un `extra: Map<String, Valor>` (`#[serde(flatten)]`) con los campos que no reconoce, para no perderlos si otra versión de la app (Flutter, Python) los escribió. Los campos nuevos tienen `#[serde(default)]`.
- **Versión del formato** con migraciones numeradas y probadas (`migrar_v12_a_v13`), nunca cambios silenciosos.
- **Imágenes:** descodificación y miniaturas en segundo plano, con caché; la interfaz nunca espera por una imagen (corrige un punto abierto de la auditoría).
- **Ninguna operación lenta en el hilo de la UI**: disco, red, imágenes e importaciones van en tareas `tokio`/hilos; el resultado vuelve como evento.

### 5.6 Errores

- Nada de `unwrap()`, `expect()` ni `panic!` en código de producto (`clippy::unwrap_used = "deny"`). Solo en pruebas.
- Errores con tipos (`thiserror`) por caja; nunca `String` como error.
- Todo error de usuario o de entorno llega a la interfaz como un **aviso** (texto en castellano, con acción si procede) y queda en un registro (`Documents\Todo\logs`). Un fallo de guardado se muestra siempre; nunca se traga.
- `#![forbid(unsafe_code)]` en todas las cajas excepto `todo-plataforma`, donde cada `unsafe` lleva comentario de seguridad.

### 5.7 Nombres, idioma y textos

- Mantener la regla de AGENTS.md: **código nuevo en castellano**. Los identificadores van en castellano **sin tildes ni ñ** (`tarea`, `anio`, `diseno`) porque son más seguros entre herramientas; la palabra de la API o de Rust que sea inglesa (`Result`, `Option`, `Vec`) se deja tal cual.
- **Todos los textos visibles viven en un módulo de textos** (`todo-ui/src/textos/`), nunca en mitad del código de una vista. Una prueba recorre ese módulo y falla si encuentra textos sin tildes habituales (`Categoria`, `Mas`, `rapido`, `sesion`…) o mojibake: es la comprobación de idioma de AGENTS.md hecha automática.
- Comentarios y documentación en castellano correcto.
- Las funciones se nombran por lo que hacen; nada de `utils.rs`, `helpers.rs`, `varios.rs`.

### 5.8 Pruebas

- **Dominio y aplicación:** pruebas unitarias en el mismo módulo (`#[cfg(test)]`), rápidas y sin disco. Fechas, recurrencias y el día lógico con pruebas de propiedades (`proptest`).
- **Almacén:** pruebas de ida y vuelta con los snapshots reales y pruebas de fallo (§Fase 2).
- **Integraciones:** servidores simulados locales; nunca contra Steam, Google o Home Assistant reales en las pruebas automáticas.
- **Pantallas:** (a) pruebas del modelo de vista sin ventana y (b) **capturas de referencia comparadas** por la herramienta `comparar_ui`, con un margen pequeño. Si el framework no permite renderizar sin ventana, se hace con captura de pantalla real en el script, como ya se hace hoy.
- **Agente y MCP:** pruebas de contrato (peticiones y respuestas guardadas) que reutilizan las existentes (`mcp_server/test_*.py`, `kindle/tests/*.lua`, `tooling/test_lan_sync_*.ps1`).
- Una corrección de fallo **empieza con una prueba que falla**.
- Se ejecutan con `cargo nextest`, y se vuelven a lanzar solo las que fallan mientras se arregla.

### 5.9 Dependencias y herramientas

- Pocas dependencias, versiones fijas, revisadas con `cargo deny` (licencias, avisos de seguridad) y `cargo audit`. El framework de UI se fija a una versión o revisión concreta; las actualizaciones son un cambio propio y no se mezclan con otros.
- `rustfmt` y `clippy` sin avisos como requisito de cada commit (`-D warnings`).
- Compilar siempre desde `main` actualizado y solo en modo *release* para instalar (regla actual de INSTALACIONES).
- Un `README.md` de menos de una pantalla por caja; las decisiones grandes en `docs/adr/NNN-titulo.md` (qué se decidió, por qué, qué se descartó).
- Sin `TODO` sueltos en el código: lo pendiente va a `docs/migracion/pendientes-paridad.md`.

### 5.10 Qué se les pide a los agentes de IA que trabajen en esto

Se añade a `AGENTS.md` una sección fija:

1. Leer la ficha de migración de la pantalla antes de empezar.
2. No superar los límites de §5.3; si hace falta, partir el módulo.
3. No añadir lógica a las vistas.
4. Ejecutar `tooling/comprobar.ps1` y las pruebas de la caja tocada.
5. Antes de decir que una pantalla está lista: captura real comparada con la de referencia, en ambos temas y tamaños, más lista de paridad marcada.
6. Informar a Ale solo de lo que cambia y de que ya puede probarlo (regla actual de comunicación).

---

## 6. Framework de interfaz

### 6.1 Qué necesita esta app

Por lo observado en el código, lo que más pesa para elegir:

- **~100 campos de texto** (105 `TextField`) en español: tildes, `ñ`, teclas muertas, pegado, selección, deshacer.
- **Muchísimos diálogos y menús contextuales** (126 `showDialog`, 12 `showMenu`).
- **Dibujo propio** (12 `CustomPaint`): gráficos de lectura, calendario de lectura anual, efectos de portada, diapositivas de Wrapped.
- **Imágenes en cantidad**: portadas de Biblioteca, ropa, plantas, recetas, con cuadrículas largas.
- **Arrastrar y soltar y reordenar** (listas de tareas, orden manual de colecciones).
- **Contenido especial**: web (gemelo 3D), PDF, vídeo, audio y un editor de texto por bloques.
- **Escritorio de alta densidad**, no móvil: ventana grande, dos monitores (1080p y 2K).
- **Apariencia ya definida**: la app Flutter es la referencia; el marco nuevo debe permitir controlar cada píxel.

### 6.2 Comparación

| Criterio | **GPUI** (Zed) | **Slint** | Iced | Otros |
| --- | --- | --- | --- | --- |
| Estilo | UI en Rust con elementos encadenados (`div().flex().gap()`), muy parecido a utilidades de CSS | UI en archivos `.slint` declarativos + lógica en Rust | Arquitectura «Elm» en Rust (estado → mensaje → vista) | egui (modo inmediato): no encaja con un diseño fijo y cuidado. Dioxus/Tauri: llevan una web dentro, no es «Rust puro» |
| Madurez | **Sin versión 1.0**: la API cambia con frecuencia. Lo usa Zed y, según Ale, el cliente nuevo de Discord | **Estable (1.x)**, con compromiso de compatibilidad | Sin 1.0, más estable que GPUI en la práctica, lo usa COSMIC | — |
| Windows y Mac | Sí (Zed funciona en ambos) | Sí | Sí | — |
| Rendimiento y fluidez | Excelente (GPU, pensado para ir a 120 fps) | Muy bueno (varios motores de dibujo) | Bueno | — |
| Control exacto del píxel y dibujo propio | **Muy alto**: se pinta en una API de bajo nivel y se puede crear cualquier elemento | Alto en lo declarativo; el dibujo propio es **más limitado** (trazos y rutas, no un lienzo libre) | Alto con un lienzo (`canvas`) | — |
| Entrada de texto | Sólida (la de un editor de código), con deshacer, selección y teclas muertas; **hay que comprobarlo en español** | Buena, con IME | Aceptable; ha mejorado | — |
| Componentes ya hechos | La caja **`gpui-component`** ofrece decenas (campos, tablas, selectores, pestañas, diálogos, gráficos) | Biblioteca de componentes incluida (varios estilos) | Menos | — |
| Separa interfaz y lógica «por diseño» | Depende de la disciplina (todo es Rust) → por eso las reglas de §5 | **Sí por diseño**: la vista está en otro lenguaje y archivo, y solo ve propiedades | Sí (Elm) | — |
| Documentación y comunidad | Escasa; hay que leer el código de Zed | Muy buena | Buena | — |
| Licencia | Apache-2.0 | GPLv3, o licencia gratuita de escritorio con atribución, o comercial. **Para uso personal no es problema** | MIT | — |
| Web incrustada (gemelo 3D) | Posible con `wry`; **hay que probarlo** | Posible con `wry` en otra ventana; incrustar es más difícil | Igual | — |
| Editor de bloques | Se construye sobre su motor de texto (el de Zed es muy potente) | Hay que construirlo desde cero con limitaciones | Hay que construirlo | — |
| Compilación | Pesada (minutos) | Media | Media | — |
| Riesgo principal | La API cambia; la documentación es mínima | Dibujo propio y el editor de bloques | Entrada de texto y ecosistema pequeño | — |

### 6.3 Recomendación

**GPUI + `gpui-component`, condicionado a un spike de dos semanas. Plan B: Slint.**

Por qué GPUI:

- Es el que mejor encaja con una app **densa, de escritorio y con dibujo propio**, que es lo que es Todo.
- Da **control total del píxel**, necesario para el «exactamente igual».
- Su motor de texto y de entrada es el de un editor de código: es la mejor base para el **editor de bloques** de Conocimiento y para 100 campos de texto.
- Es 100 % Rust y solo para Windows y Mac, justo el objetivo de Ale.
- Se parece a cómo se compone hoy en Flutter (árbol de elementos con estilos).

Por qué no lo es todo:

- **No tiene versión estable.** Hay que fijar la versión, y las actualizaciones serán trabajo propio. Para una app personal sin urgencias es asumible, pero hay que saberlo.
- Documentación escasa: hay que apoyarse en el código fuente de Zed y de `gpui-component`.
- Es la opción que **más depende de la disciplina**, porque todo es Rust y es fácil volver a crear archivos enormes de vistas. Por eso las reglas de §5.3 y §5.4 son obligatorias y están automatizadas.

Cuándo elegir **Slint** en su lugar:

- Si el spike falla en entrada de texto, ventana web o capturas (ver abajo).
- Si Ale valora más una API estable y una vista totalmente separada de la lógica que la libertad de dibujo.
- Coste: el dibujo propio (gráficos de lectura, efectos, Wrapped) y el editor de bloques serían más trabajosos, y probablemente haya que resolver algunos con imágenes generadas desde Rust.

**Spike de dos semanas** (Fase 4). Se construye con GPUI una pantalla real (Hoy, con datos reales y el tema real) y pruebas puntuales. Se supera si:

1. **Texto en español:** escribir tildes, `ñ`, teclas muertas, pegar, seleccionar, deshacer y mover el cursor en campos de una línea y multilínea, sin fallos.
2. **Diseño:** reproduce Hoy con diferencias de posición de 1 px o menos respecto a la captura de Flutter, en 1080p y 2K, y con dos monitores de distinto escalado.
3. **Capturas de pantalla automáticas** de la ventana para comparar (con o sin modo sin ventana).
4. **Web incrustada** (`wry`) funcionando dentro de la ventana, con un mensaje de ida y vuelta (necesario para el gemelo 3D).
5. **Cuadrícula de 2.000 portadas** con desplazamiento fluido y decodificación en segundo plano.
6. **Reordenar por arrastre** una lista de tareas con subtareas.
7. ~~Editor de bloques mínimo~~ (fuera de alcance por ahora).
8. **Compilación:** tiempo de compilación completa y tamaño del ejecutable aceptables (el objetivo es que la instalación no pese mucho más que los ~180 MB actuales).

**Criterio de abandono:** si fallan los puntos 1, 3 o 4, se pasa a Slint (o se reevalúa) antes de invertir más.

### 6.4 Fuentes y apariencia

- Las fuentes (Plus Jakarta Sans, Fraunces, Cormorant Garamond, Bricolage Grotesque, y las propias) se **incluyen en el ejecutable**; ya no se descargan en tiempo de ejecución.
- «Igual» se mide con la herramienta de comparación y con la revisión de Ale. Se aceptan diferencias mínimas en el suavizado del texto, que es distinto entre el motor de Flutter (Skia) y el de Rust.
- Los dos temas (claro y oscuro) y los fondos seleccionados se definen como datos (tokens), no como código repetido por pantalla.

---

## 7. Qué hacer con cada componente que no es la UI

### 7.1 App de Android

**Recomendación: retirarla.** Sin móvil en el objetivo, mantenerla obliga a conservar Flutter.

- Congelar el código en una etiqueta (`android-final`) y una rama de archivo; no se borra la historia.
- `lib/mobile/` (3.800 líneas: tareas, ropa, compras, escáner QR, sincronización) no se migra.
- El agente LAN conserva por ahora los perfiles Android ya existentes (están descritos como compatibles en `KINDLE.md`); se podrán eliminar cuando Ale lo decida.
- **El Kindle sigue**: su complemento Lua y sus scripts no cambian, y el agente Rust mantiene el protocolo v1.
- Si en el futuro Ale quiere ver algo en el móvil: una **página web de solo lectura** servida por el propio agente en la red local (sin aplicación nativa). No se hace ahora.

**Pregunta para Ale:** ¿se sigue usando la app de Android a diario (tareas, compras, ropa)? Si sí, conviene dejarla funcionando con el agente hasta el final y planificar su retirada en la Fase 7.

### 7.2 Servidor MCP

Hoy es Python (`server.py` y `herramientas/`, unas 11.500 líneas con las pruebas) con un adaptador para ChatGPT y un túnel.

- Se reescribe en Rust como **`todo-mcp`**, con la caja oficial `rmcp`, **reutilizando el núcleo y el almacén**. Así desaparece la tercera copia de la lógica (Dart, Python y ahora una sola en Rust) y se arregla la concurrencia MCP↔app, porque ambos pasan por el mismo escritor.
- Orden: después de las Fases 1-2 y junto con el agente. Se hace herramienta por herramienta, con las pruebas actuales (`test_server.py`, `test_chatgpt_server.py`, `test_shopping.py`…) como especificación: mismas entradas, mismas salidas.
- Se conservan los nombres de las herramientas y sus parámetros: los flujos actuales de AGENTS.md (añadir juegos/libros/películas, ropa, plantas, portadas) siguen funcionando. Habrá que actualizar esos flujos si algún paso hoy llama a funciones Python (`create_library_item_impl`).
- El adaptador de ChatGPT y el túnel (`chatgpt_*.py`) se migran al final; es la parte menos crítica.
- Entretanto, el MCP en Python **sigue vigente** y la regla de bloqueo evita colisiones.
- Los **scripts de utilidad de una sola vez** (`generate_home_twin_*.py`, `import_isaac_wiki.py`, `translate_isaac_dataset.py`, etc.) **no se migran**: son herramientas de desarrollo y pueden seguir en Python sin afectar a la app.

### 7.3 Gemelo 3D (home twin)

Hoy: un visor en Three.js (JavaScript, `web/gemelo`, compilado a `assets/home_twin_web/scene.js`), un servidor web local en Dart que lo sirve y una conexión con Home Assistant.

- **El visor JavaScript se conserva tal cual**; es un recurso, no código de la app. Reescribirlo en Rust (por ejemplo con `bevy`) supondría rehacer meses de modelado y no mejora nada visible.
- En Rust: un servidor local mínimo (`axum`, o servir los archivos incluidos) y una **vista web incrustada** con `wry` (WebView2 en Windows, WKWebView en Mac). Los mensajes entre la app y el visor (luces, persianas, clima, selección) siguen siendo JSON por `postMessage`, igual que ahora.
- Control de Home Assistant en `todo-integraciones` (HTTP + WebSocket).
- **Riesgo:** incrustar la vista web dentro de la ventana de GPUI. Se prueba en el spike. Si no se puede, el plan alternativo es abrir el gemelo en **su propia ventana** de la app.
- Esto implica que «100 % Rust» no será literal en esta pantalla: hay un componente web (WebView2/WKWebView + JavaScript). Es la única excepción razonable.

### 7.4 Steam, calendario, notificaciones, copias, plataforma

- **Steam:** `reqwest` + clave guardada con `keyring`; mismo comportamiento (caché de diez minutos, comparación de logros por identificador, vínculos locales, token de sesión para horas del plan familiar). Las pruebas se portan desde `docs/STEAM.md` y los tests de Dart.
- **Calendario (Google):** `oauth2` con redirección local; mismo flujo.
- **Notificaciones y alarma importante:** `windows` (toast) y el puente C++ actual (`important_alarm_bridge.cpp`, `shell_bridge.cpp`) se reescriben en Rust con `windows-rs`. En Mac, con notificaciones nativas.
- **Copias de seguridad:** se conserva el sistema actual (`Documents\Todo Backups`, rotación de 2, duplicado en E:, copia semanal del domingo a las 04:00, `_antes-de-cambios`). La lógica se pasa a `todo-almacen`; el registro de la tarea programada y los `.ps1` quedan como instaladores finos que llaman al binario Rust. En Mac usarían `launchd`.
- **Instalación:** `tooling/install_todo_windows.ps1` se actualiza para el binario Rust (compilación *release* obligatoria, cierre y reapertura de `todo.exe` sin preguntar, y verificación del agente instalado).

### 7.5 Seguimiento de precios (`price_tracker`)

Hoy es un servicio Python con `changedetection.io` + Playwright + Edge, de arranque propio.

- **No se reescribe en la primera fase.** Es un servicio externo con su propia vida; Rust solo necesita el **adaptador** (la API local en `127.0.0.1` con clave) y el historial SQLite.
- La app Rust mantiene el mismo comportamiento: seguimiento cada 24 horas, varias opciones por tarjeta, avisos y respeto a «Notificaciones».
- Más adelante, si Ale quiere dejar de depender de Python, se podría sustituir por un comprobador propio en Rust. Eso es un proyecto aparte: sin Amazon y con Edge de por medio, es complicado, y no aporta función nueva. Queda como idea futura.

### 7.6 Kindle

- `kindle/todo.koplugin` (Lua) y los scripts de arranque **no cambian**.
- El agente Rust debe cumplir las pruebas Lua existentes y los scripts `test_lan_sync_live.ps1` y `test_lan_sync_recovery.ps1` (incluido el reinicio automático tras caída).

### 7.7 Supabase

Se **elimina**: está desactivado en AGENTS.md y no se migra. También salen sus SQL (`supabase/`) y `supabase_cloud_service.dart`, en la Fase 7.

---

## 8. Riesgos y cómo se controlan

| Riesgo | Efecto | Control |
| --- | --- | --- |
| GPUI cambia su API | Trabajo de actualización | Versión fija, actualizaciones aparte, Plan B Slint |
| Editor de bloques, PDF y vídeo de Conocimiento | Eran las piezas más caras | **Fuera de alcance por ahora**; se retoman solo si Ale lo pide |
| UI «igual» | Diferencias sutiles de espaciado o texto | Capturas de referencia, comparación automática y revisión de Ale pantalla a pantalla |
| Pérdida de datos | Daño grave | Copia de datos, escritor único, pruebas de ida y vuelta, copias antes de cada hito |
| Dos apps con estado propio | Corrupción de datos | Datos separados hasta la Fase 7 (§3.5) |
| Funciones que se olvidan | Regresiones | Lista de paridad + «Lecciones» de AGENTS.md convertidas en pruebas o comprobaciones |
| Tiempo | Muchos meses | Entregas útiles desde la Fase 3 (agente y MCP); la UI se puede detener sin perder lo hecho |
| Mac sin probar | Fallos al final | Capa de plataforma desde el principio; probar en un Mac real en cuanto haya |
| Compilaciones lentas de Rust | Trabajo más lento | Cajas pequeñas, `sccache`, perfil de desarrollo optimizado |

**Qué se puede decir ya, con honestidad:** es un proyecto de **meses**, no de semanas. Son ~100.000 líneas de Dart, de las que dos tercios son interfaz. Las fases 1-3 dan valor por sí solas (datos más seguros, agente y MCP unificados); las fases 5-6 son las caras.

---

## 9. Próximos pasos propuestos

1. Ale revisa este documento y responde a las preguntas de §10.
2. Fase 0: capturas de referencia, inventario de paridad, tokens de diseño y reglas de código (este documento pasa a `docs/adr/001-migracion-rust.md`).
3. Fase 1 en un hilo con modelo grande (cambio estructural): crear el espacio de trabajo y migrar el dominio con la prueba de ida y vuelta.
4. En paralelo, cuando haya ritmo: el agente LAN en Rust (Fase 3.1) como primer entregable instalable.
5. Spike de GPUI (Fase 4) en cuanto el dominio esté listo; decisión por escrito.

---

## 10. Preguntas abiertas para Ale

1. **¿Android?** ¿Se usa a diario? Si no, se retira ya (recomendado).
2. **¿Tiene un Mac** para probar? Sin él, «Mac» es un objetivo sin garantía.
3. **¿Vale el criterio de «igual»** como posiciones, tamaños, colores, fuentes y comportamiento, aceptando diferencias mínimas en el suavizado del texto?
4. **¿Se acepta que el gemelo 3D siga siendo una vista web** con el visor JavaScript actual?
5. **¿Conserva el MCP en Python** hasta que el de Rust pase todas las pruebas? (recomendado)
6. **¿Datos separados** durante la migración (§3.5) o prefiere probar sobre los reales (más riesgo)?
7. **¿Orden de pantallas:** ¿empezamos por Hoy como se propone, o por la que más le moleste hoy?
8. **Nuevas funciones durante el cambio:** ¿se siguen haciendo en Flutter y se portan después?

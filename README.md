# Todo

App personal de tareas, biblioteca, hogar y demás para Windows, escrita en
Rust con GPUI. Es la app de diario desde diciembre de 2026.

La versión anterior en Flutter (con el agente en Dart y la app de Android) se
conserva en la rama `flutter`, solo como respaldo.

## Carpetas

- `rust/`: la app. Espacio de trabajo con `todo-dominio`, `todo-almacen`,
  `todo-aplicacion`, `todo-ui-kit`, `todo-ui`, `todo-app` (binario
  `todo-rust`), `todo-avisos` y `todo-agente` (agente del Kindle,
  `todo_lan_agent.exe`). Registro de cambios en `rust/PROGRESO.md`.
- `assets/`: logo, portadas de colecciones, música de Wrapped y el gemelo 3D
  (`assets/home_twin_web`), que la app lee del repositorio.
- `web/home_twin/`: fuente del gemelo 3D (JavaScript).
- `kindle/`: complemento de KOReader para el Kindle y sus pruebas.
- `mcp_server/`: servidor MCP en Python y adaptador de ChatGPT.
- `tooling/`: copias de seguridad, instalación del Kindle, certificado del
  agente y otros scripts.
- `docs/`: documentación (Kindle, Steam, plan de la migración a Rust).

## Biblioteca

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

## Datos

Los datos viven en `Documents\Todo` (`runtime\todo_state.json`) y no están en
el repositorio. Las copias completas van a `Documents\Todo Backups` (y al disco
E). Ver `RECUPERACION_DATOS.md`.

## Compilar e instalar

Desde `rust/`:

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
powershell -ExecutionPolicy Bypass -File tooling\instalar.ps1 -Abrir
```

`instalar.ps1` compila la versión final, cierra Todo, copia `todo-rust.exe` a
`%LOCALAPPDATA%\Programs\Todo-rust`, instala el agente del Kindle en
`%LOCALAPPDATA%\Programs\Todo\todo_lan_agent.exe` y mantiene los accesos
directos.

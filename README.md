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
- `web/home_twin/`: fuente del gemelo 3D (JavaScript) que usa la app.
  `web/gemelo/` es el visor nuevo, aparte (ver su `README.md`).
- `kindle/`: complemento de KOReader para el Kindle y sus pruebas.
- `mcp_server/`: servidor MCP en Python y adaptador de ChatGPT.
- `tooling/`: copias de seguridad, instalación del Kindle, certificado del
  agente y otros scripts.
- `docs/`: documentación (Kindle, Steam, plan de la migración a Rust).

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

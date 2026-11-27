# Progreso de la migración a Rust

Plan: `docs/migracion-rust.md`. Alcance: Hoy, Notas, Proyectos, Categorías,
Calendario, Biblioteca, Hogar, Miniaturas, Ropa y Ajustes (con Completadas,
ficha de detalle de Biblioteca, gemelo 3D y Home Assistant dentro de Hogar).

## Cómo trabajar

- Compilar y probar en Windows: `cargo test -p <caja>` y `cargo build -p todo-app`
  desde `rust/` (o `compilar.ps1`, que deja el registro en `target/compilar.log`).
- Datos: la app en Rust usa SOLO la copia `Documents\Todo-rust\runtime`.
  Nunca escribe en `Documents\Todo`.
- Referencias visuales de Flutter: `docs/referencia-ui/flutter/*.png`
  (`rust/tooling/capturar_referencias.ps1`). Capturas de la app Rust:
  `rust/tooling/captura.ps1 -Proceso todo-rust`.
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

## Pendiente

Ver la lista de comprobación en el hilo y la sección de pantallas del plan.

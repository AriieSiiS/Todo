//! Sistema de diseño de Todo: tokens del tema, fuentes, iconos y componentes.
//! Ninguna pantalla pone colores, tamaños ni márgenes sueltos: usa esto.
//!
//! Los valores salen de `lib/app/todo_theme.dart` y de los widgets de Flutter
//! para que la app en Rust se vea igual.

pub mod aviso;
pub mod boton;
pub mod casilla;
pub mod dialogo;
pub mod fuentes;
pub mod icono;
pub mod iconos;
pub mod menu;
pub mod panel;
pub mod superficie;
pub mod tema;
pub mod texto;

pub use tema::Tema;

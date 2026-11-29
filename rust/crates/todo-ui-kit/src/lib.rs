//! Sistema de diseño de Todo: tokens del tema, fuentes, iconos y componentes.
//! Ninguna pantalla pone colores, tamaños ni márgenes sueltos: usa esto.
//!
//! Los valores salen de `lib/app/todo_theme.dart` y de los widgets de Flutter
//! para que la app en Rust se vea igual.

pub mod aviso;
pub mod bloques;
pub mod borde;
pub mod boton;
pub mod campo;
pub mod casilla;
pub mod chip;
pub mod color;
pub mod deslizador;
pub mod desplegable;
pub mod dialogo;
pub mod fuentes;
pub mod globo;
pub mod icono;
pub mod iconos;
pub mod iconos_mdi;
pub mod imagen;
pub mod interruptor;
pub mod lista;
pub mod marco;
pub mod menu;
pub mod pagina;
pub mod panel;
pub mod pastilla;
pub mod pestanas;
pub mod progreso;
pub mod segmentado;
pub mod selector_fecha;
pub mod selector_hora;
pub mod sombra;
pub mod superficie;
pub mod tema;
pub mod texto;
pub mod visor;

pub use tema::Tema;

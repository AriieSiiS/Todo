//! Interfaz de Todo con GPUI.
//!
//! - `datos`: el modelo compartido (estado + escritor único).
//! - `editores`: diálogos de edición compartidos (tareas).
//! - `shell`: ventana, fondo, barra lateral y marco de página.
//! - `pantallas`: una carpeta por sección.

pub mod datos;
pub mod editores;
pub mod pantallas;
pub mod shell;

pub use shell::raiz::Raiz;

//! Interfaz de Todo con GPUI.
//!
//! - `componentes`: piezas de pantalla compartidas (rejilla ordenable).
//! - `datos`: el modelo compartido (estado + escritor único).
//! - `editores`: diálogos de edición compartidos (tareas).
//! - `shell`: ventana, fondo, barra lateral y marco de página.
//! - `pantallas`: una carpeta por sección.

pub mod componentes;
pub mod datos;
pub mod editores;
pub mod pantallas;
pub mod shell;
pub mod wrapped;

pub use shell::raiz::Raiz;

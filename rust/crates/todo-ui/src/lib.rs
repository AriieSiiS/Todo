//! Interfaz de Todo con GPUI.
//!
//! - `componentes`: piezas de pantalla compartidas (rejilla ordenable).
//! - `datos`: el modelo compartido (estado + escritor único).
//! - `editores`: diálogos de edición compartidos (tareas).
//! - `shell`: ventana, fondo, barra lateral y marco de página.
//! - `pantallas`: una carpeta por sección.
//! - `oculta` y `comprobar`: ventanas ocultas que se leen de la GPU (exportar
//!   el Wrapped y comprobar pantallas sin tocar la de verdad).

pub mod componentes;
pub mod comprobar;
pub mod datos;
pub mod editores;
pub mod google;
pub mod oculta;
pub mod pantallas;
pub mod puente_steam;
pub mod shell;
pub mod wrapped;

pub use shell::raiz::Raiz;

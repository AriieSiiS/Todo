//! Biblioteca: juegos, libros, pelis y series, y sus propósitos.

pub mod alta;
pub mod anual;
pub mod cambios;
pub mod citas;
pub mod club;
pub mod colecciones;
pub mod consulta;
pub mod editor;
pub mod estadisticas;
pub mod ficha;
pub mod orden;
pub mod progreso;
pub mod steam;
pub mod temporadas;
pub mod textos;
pub mod wikis;

pub use consulta::Filtros;
pub use orden::Orden;

#[cfg(test)]
mod pruebas;

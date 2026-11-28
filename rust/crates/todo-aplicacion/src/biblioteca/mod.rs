//! Biblioteca: juegos, libros, pelis y series, y sus propósitos.

pub mod cambios;
pub mod consulta;
pub mod ficha;
pub mod orden;
pub mod progreso;
pub mod textos;

pub use consulta::Filtros;
pub use orden::Orden;

#[cfg(test)]
mod pruebas;

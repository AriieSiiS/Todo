//! Wrapped: el resumen animado del año (`lib/presentation/wrapped`).
//!
//! - `lienzo`, `piezas`, `fondo`: lienzo lógico de 360 × 640, portadas,
//!   paletas y fondo vivo.
//! - `musica`, `reproductor`, `vista`: reproducción con su música.
//! - `calculado`: el resumen con los datos que toma prestados.
//! - `diapositiva`, `diapositivas`: el contenido de cada tipo.
//! - `pantalla`: un Wrapped abierto (cálculo, ajustes y reproductor).

mod aviso;
mod calculado;
mod descargas;
mod diapositiva;
mod diapositivas;
pub(crate) mod exportar;
mod fondo;
mod lienzo;
mod musica;
mod pantalla;
mod personalizar;
mod piezas;
mod prueba;
mod reproductor;
mod vista;

pub use aviso::AvisoWrapped;
pub use pantalla::{leer_ajustes, EventoWrapped, PantallaWrapped};
pub use prueba::exportar_sin_ventana;

//! Una diapositiva del Wrapped (`DiapositivaWrapped`).

use std::rc::Rc;

use gpui_kit::{AnyElement, App, Window};

use super::lienzo::Lienzo;
use super::piezas::Paleta;

/// Dibuja la diapositiva con su avance `t`. Las entradas deben acabar hacia
/// `t = 0,75`: la imagen que se descarga es el fotograma final.
pub type Construir = Rc<dyn Fn(&Lienzo, &mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
pub struct Diapositiva {
    /// Identificador estable, usado en `ocultar` y en el nombre de la imagen.
    pub id: &'static str,
    /// Nombre legible en el panel de personalización.
    pub nombre: &'static str,
    pub paleta: Paleta,
    /// Multiplicador de la duración base.
    pub duracion: f32,
    pub construir: Construir,
}

/// Duración en segundos de cada diapositiva.
pub fn duraciones(diapositivas: &[Diapositiva], segundos: i64) -> Vec<f32> {
    diapositivas.iter().map(|d| segundos as f32 * d.duracion).collect()
}

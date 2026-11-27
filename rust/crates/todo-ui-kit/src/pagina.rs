//! Cabecera de las páginas (`_PageHeader` con `compact` y el botón pegado
//! al borde): título de 40 px en Cormorant Garamond y, a la derecha, la acción.

use gpui_kit::{div, prelude::*, px, Div, SharedString};

use crate::fuentes;
use crate::texto::Texto;
use crate::Tema;

pub fn cabecera(titulo: impl Into<SharedString>, accion: impl IntoElement, tema: &Tema) -> Div {
    let titulo = Texto::new(titulo, tema.texto_fuerte).familia(fuentes::SERIF_TITULAR).tam(40.0).peso(700).alto(1.0).espaciado(0.0);
    div()
        .flex()
        .flex_none()
        .items_start()
        .min_h(px(48.0))
        .child(div().flex_1().min_w_0().child(titulo))
        .child(div().w(px(12.0)))
        .child(accion)
}

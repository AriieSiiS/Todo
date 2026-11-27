//! Pastilla de filtro (`_FilterPill`): 38 de alto, borde de la página y,
//! elegida, el acento al 16 % con el texto en negrita. El fondo es opaco y
//! tapa la tinta de `InkWell`, así que no cambia al pasar el ratón.

use gpui_kit::{div, prelude::*, px, Div, SharedString, Stateful};

use crate::icono::Icono;
use crate::superficie::borde_de_color;
use crate::tema::con_alfa;
use crate::texto::Texto;
use crate::Tema;

pub fn filtro(id: impl Into<SharedString>, texto: impl Into<SharedString>, icono: Option<char>, elegida: bool, tema: &Tema) -> Stateful<Div> {
    let fondo = if elegida { con_alfa(tema.acento, 0.16) } else { tema.panel };
    div()
        .id(id.into())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .h(px(38.0))
        // 14 de relleno más el borde, que en Flutter ocupa sitio.
        .px(px(15.0))
        .rounded_full()
        .bg(fondo)
        .cursor_pointer()
        .child(borde_de_color(tema.borde_pagina, 19.0))
        .when_some(icono, |d, icono| d.child(Icono::new(icono, tema.acento).tam(16.0)).child(div().w(px(7.0))))
        .child(Texto::new(texto, tema.texto_fuerte).peso(if elegida { 700 } else { 500 }).una_linea())
}

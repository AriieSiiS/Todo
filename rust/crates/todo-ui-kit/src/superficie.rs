//! Tarjeta de superficie de las pantallas (`_SurfaceCard` en Dart).

use gpui_kit::{div, point, prelude::*, px, BoxShadow, Div, Rgba};

use crate::tema::{argb, hsla};
use crate::Tema;

pub const RADIO: f32 = 26.0;

/// Fondo `panel`, radio 26, borde fino y sombra suave.
///
/// En Flutter el borde se pinta sin ocupar sitio: el contenido empieza en el
/// borde exterior. Por eso aquí el borde es una capa encima del fondo y no
/// mueve el contenido. Se añade como primer hijo para que el contenido se
/// pinte por encima, igual que en Flutter.
pub fn superficie(tema: &Tema) -> Div {
    div()
        .relative()
        .bg(tema.panel)
        .rounded(px(RADIO))
        .shadow(vec![BoxShadow {
            color: hsla(argb(0x1000_0000)),
            offset: point(px(0.0), px(10.0)),
            blur_radius: px(20.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .child(borde(tema, RADIO))
}

/// Borde que no ocupa sitio (capa absoluta del tamaño del padre).
pub fn borde(tema: &Tema, radio: f32) -> Div {
    borde_de_color(tema.borde_panel, radio)
}

pub fn borde_de_color(color: Rgba, radio: f32) -> Div {
    div().absolute().top_0().left_0().size_full().rounded(px(radio)).border_1().border_color(color)
}

/// Divisor horizontal de 1 px (`Divider(height: 1)`).
pub fn divisor(tema: &Tema) -> Div {
    div().w_full().h(px(1.0)).flex_none().bg(tema.m3_divisor)
}

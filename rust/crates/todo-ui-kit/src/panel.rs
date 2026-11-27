//! Paneles y tarjetas con borde fino (`Card` del tema de Flutter).

use gpui_kit::{div, prelude::*, px, Div};

use crate::Tema;

/// Tarjeta del tema: fondo `panel`, borde `line` y radio 18.
pub fn tarjeta(tema: &Tema) -> Div {
    div().bg(tema.panel).border_1().border_color(tema.borde_panel).rounded(px(18.0))
}

/// Panel con radio propio (muchas vistas usan 24 o 28).
pub fn panel(tema: &Tema, radio: f32) -> Div {
    div().bg(tema.panel).border_1().border_color(tema.borde_panel).rounded(px(radio))
}

//! Interruptor de Material 3 (`Switch`).
//!
//! Ocupa 60 × 40 (densidad compacta de escritorio) con la pista de 52 × 32
//! en el centro. Apagado: pista `surfaceContainerHighest` con borde
//! `outline` y bolita de 16; encendido: pista primaria y bolita de 24.

use gpui_kit::{div, prelude::*, px, Div, ElementId, SharedString, Stateful};

use crate::Tema;

const GRUPO: &str = "interruptor";

pub fn interruptor(id: impl Into<SharedString>, encendido: bool, tema: &Tema) -> Stateful<Div> {
    let (pista, borde, bolita, bolita_raton, tam) = if encendido {
        (tema.m3_primario, None, tema.m3_sobre_primario, tema.m3_contenedor_primario, 24.0)
    } else {
        (tema.m3_contenedor_maximo, Some(tema.m3_contorno), tema.m3_contorno, tema.m3_variante, 16.0)
    };
    let mut carril = div()
        .w(px(52.0))
        .h(px(32.0))
        .rounded_full()
        .bg(pista)
        .flex()
        .items_center()
        .px(px((32.0 - tam) / 2.0))
        .child(div().size(px(tam)).rounded_full().bg(bolita).group_hover(GRUPO, move |s| s.bg(bolita_raton)));
    carril = if encendido { carril.justify_end() } else { carril.justify_start() };
    if let Some(borde) = borde {
        carril = carril.border_2().border_color(borde).px(px((32.0 - tam) / 2.0 - 2.0));
    }
    div()
        .id(ElementId::Name(id.into()))
        .group(GRUPO)
        .flex_none()
        .w(px(60.0))
        .h(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(carril)
}

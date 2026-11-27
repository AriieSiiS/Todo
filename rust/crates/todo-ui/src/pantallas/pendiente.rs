//! Marcador para las secciones que aún no están hechas en Rust.

use gpui_kit::{div, prelude::*, px, App, Window};
use todo_dominio::enumerados::Seccion;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use crate::shell::barra_lateral::destino;

#[derive(IntoElement)]
pub struct Pendiente {
    seccion: Seccion,
}

impl Pendiente {
    pub fn new(seccion: Seccion) -> Self {
        Self { seccion }
    }
}

impl RenderOnce for Pendiente {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let (_, nombre) = destino(self.seccion);
        div()
            .size_full()
            .p(px(22.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(Texto::titulo_pagina(nombre, tema.texto_fuerte))
            .child(Texto::cuerpo("Esta pantalla todavía no está migrada.", tema.texto_suave))
    }
}

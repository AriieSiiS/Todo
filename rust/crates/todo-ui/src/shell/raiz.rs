//! Vista raíz: fondo degradado, barra lateral y página actual
//! (`AppShell` en `shell_chrome.dart`).

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, px, Context, Entity, Window};
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::Tema;

use crate::datos::Datos;
use crate::pantallas::Pantallas;
use crate::shell::barra_lateral::BarraLateral;

pub struct Raiz {
    datos: Entity<Datos>,
    pantallas: Pantallas,
}

impl Raiz {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, pantallas: Pantallas::default() }
    }
}

impl Render for Raiz {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::segun(self.datos.read(cx).espacio.estado.modo_oscuro);
        if cx.try_global::<Tema>() != Some(&tema) {
            cx.set_global(tema);
        }
        let seccion = self.datos.read(cx).espacio.seccion();
        let pagina = self.pantallas.vista(seccion, &self.datos, cx);
        div()
            .size_full()
            .flex()
            .flex_row()
            .bg(linear_gradient(
                135.0,
                linear_color_stop(tema.fondo_inicio, 0.0),
                linear_color_stop(tema.fondo_fin, 1.0),
            ))
            .font_family(todo_ui_kit::fuentes::SANS)
            .child(BarraLateral::new(self.datos.clone()))
            .child(
                div().flex_1().h_full().pt(px(20.0)).pr(px(20.0)).pb(px(36.0)).pl(px(20.0)).child(
                    div()
                        .size_full()
                        .bg(tema.superficie_pagina)
                        .rounded(px(30.0))
                        .relative()
                        .overflow_hidden()
                        .child(borde_de_color(tema.borde_pagina, 30.0))
                        .child(pagina),
                ),
            )
    }
}

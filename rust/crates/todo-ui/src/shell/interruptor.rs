//! Interruptor de Material 3 a escala, como el `Switch` dentro de un
//! `FittedBox` de 42×36 de la barra lateral.

use gpui_kit::{div, prelude::*, px, App, Rgba, Window};
use todo_ui_kit::tema::{argb, con_alfa};

#[derive(IntoElement)]
pub struct Interruptor {
    activo: bool,
    color_activo: Rgba,
}

impl Interruptor {
    pub fn new(activo: bool, color_activo: Rgba) -> Self {
        Self { activo, color_activo }
    }
}

/// Escala del FittedBox: el Switch de M3 mide 60×48 y cabe en 42×36.
const ESCALA: f32 = 42.0 / 60.0;

impl RenderOnce for Interruptor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ancho = 52.0 * ESCALA;
        let alto = 32.0 * ESCALA;
        let (pomo, fondo, borde) = if self.activo {
            (24.0 * ESCALA, self.color_activo, self.color_activo)
        } else {
            (16.0 * ESCALA, argb(0x0000_0000), con_alfa(argb(0xFF8E_9286), 1.0))
        };
        let hueco = (alto - pomo) / 2.0;
        let pomo_div = div()
            .size(px(pomo))
            .rounded_full()
            .bg(if self.activo { argb(0xFFFF_FFFF) } else { borde });
        div().w(px(42.0)).h(px(36.0)).flex().items_center().justify_center().child(
            div()
                .w(px(ancho))
                .h(px(alto))
                .rounded_full()
                .bg(fondo)
                .border(px(2.0 * ESCALA))
                .border_color(borde)
                .flex()
                .items_center()
                .when(self.activo, |d| d.justify_end())
                .px(px(hueco - 2.0 * ESCALA))
                .child(pomo_div),
        )
    }
}

//! Aviso en la parte de abajo (`SnackBar` fijo de Material 3).
//!
//! Ocupa todo el ancho de la ventana, como el del `Scaffold` del armazón:
//! fondo `inverseSurface`, texto `bodyMedium` con 14 px arriba y abajo,
//! 16 a la izquierda y la acción en `inversePrimary` con 8 de margen.
//! Quien lo muestra decide cuándo quitarlo (Flutter: 4 s).

use std::rc::Rc;

use gpui_kit::{anchored, deferred, div, point, prelude::*, px, App, BoxShadow, SharedString, Window};

use crate::boton;
use crate::tema::{argb, hsla};
use crate::texto::Texto;
use crate::Tema;

type Accion = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Aviso {
    texto: SharedString,
    accion: Option<(SharedString, Accion)>,
}

impl Aviso {
    pub fn new(texto: impl Into<SharedString>) -> Self {
        Self { texto: texto.into(), accion: None }
    }

    pub fn accion(mut self, texto: impl Into<SharedString>, accion: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.accion = Some((texto.into(), Rc::new(accion)));
        self
    }
}

impl RenderOnce for Aviso {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let accion = self.accion.map(|(texto, accion)| {
            div().px(px(8.0)).child(
                boton::texto_de_color("aviso-accion", texto, tema.m3_primario_inverso).on_click(move |_, w, cx| accion(w, cx)),
            )
        });
        let barra = div()
            .id("aviso")
            .w_full()
            .pl(px(16.0))
            .flex()
            .items_center()
            .bg(tema.m3_inverso)
            .shadow(sombra())
            .occlude()
            .child(div().flex_1().py(px(14.0)).child(Texto::cuerpo(self.texto, tema.m3_sobre_inverso)))
            .children(accion);
        let capa = div().w(ventana.width).h(ventana.height).flex().flex_col().justify_end().child(barra);
        deferred(anchored().position(point(px(0.0), px(0.0))).child(capa)).with_priority(5)
    }
}

/// Elevación 6.
fn sombra() -> Vec<BoxShadow> {
    vec![
        BoxShadow { color: hsla(argb(0x3300_0000)), offset: point(px(0.0), px(3.0)), blur_radius: px(5.0), spread_radius: px(-1.0), inset: false },
        BoxShadow { color: hsla(argb(0x2400_0000)), offset: point(px(0.0), px(6.0)), blur_radius: px(10.0), spread_radius: px(0.0), inset: false },
        BoxShadow { color: hsla(argb(0x1F00_0000)), offset: point(px(0.0), px(1.0)), blur_radius: px(18.0), spread_radius: px(0.0), inset: false },
    ]
}

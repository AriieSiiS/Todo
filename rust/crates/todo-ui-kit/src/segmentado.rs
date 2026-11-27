//! Control segmentado en píldora (`_PrioritySegmentedControl`).
//!
//! Borde fijo `0xFF7B8764`, segmentos con 12 de relleno, el elegido en
//! `primaryContainer` y la marca de 16 que aparece solo en él (el hueco se
//! reserva siempre, así que las etiquetas no se mueven).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, Div, Window};

use crate::icono::Icono;
use crate::tema::argb;
use crate::texto::Texto;
use crate::{iconos, Tema};

pub type AlElegir = Rc<dyn Fn(usize, &mut Window, &mut App)>;

pub fn segmentado(id: &'static str, opciones: &[&'static str], elegida: usize, al_elegir: AlElegir, tema: &Tema) -> Div {
    let total = opciones.len();
    let segmentos = opciones.iter().enumerate().map(|(n, texto)| {
        let marcado = n == elegida;
        let (fondo, tinta) = if marcado {
            (tema.m3_contenedor_primario, tema.m3_sobre_contenedor_primario)
        } else {
            (tema.m3_contenedor_maximo, tema.m3_sobre_menu)
        };
        let marca = div().w(px(16.0)).when(marcado, |d| d.child(Icono::new(iconos::CHECK_ROUNDED, tema.m3_sobre_contenedor_primario).tam(16.0)));
        let al_elegir = al_elegir.clone();
        let mut segmento = div()
            .id((id, n))
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(fondo)
            .cursor_pointer()
            .hover(move |s| s.bg(crate::tema::velo(fondo, tinta)))
            .on_click(move |_, w, cx| al_elegir(n, w, cx))
            .child(marca)
            .child(div().w(px(8.0)))
            .child(Texto::cuerpo(*texto, tinta).peso(500).una_linea());
        if n == 0 {
            segmento = segmento.rounded_l_full();
        }
        if n + 1 == total {
            segmento = segmento.rounded_r_full();
        }
        segmento
    });
    div()
        .relative()
        .w_full()
        .h(px(48.0))
        .flex()
        .rounded_full()
        .border_1()
        .border_color(argb(0xFF7B_8764))
        .children(segmentos)
}

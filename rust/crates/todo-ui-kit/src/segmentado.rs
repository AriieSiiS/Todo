//! Controles segmentados: la píldora de prioridad
//! (`_PrioritySegmentedControl`) y `SegmentedButton` de Material 3.
//!
//! La píldora tiene borde fijo `0xFF7B8764`, segmentos con 12 de relleno, el elegido en
//! `primaryContainer` y la marca de 16 que aparece solo en él (el hueco se
//! reserva siempre, así que las etiquetas no se mueven).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, Div, Rgba, Stateful, TextRun, Window};

use crate::icono::Icono;
use crate::tema::{argb, con_alfa};
use crate::texto::Texto;
use crate::{fuentes, iconos, Tema};

pub type AlElegir = Rc<dyn Fn(usize, &mut Window, &mut App)>;

pub fn segmentado(id: &'static str, opciones: &[&'static str], elegida: usize, al_elegir: AlElegir, tema: &Tema) -> Div {
    let total = opciones.len();
    let segmentos = opciones.iter().enumerate().map(|(n, texto)| {
        let marcado = n == elegida;
        let (fondo, tinta) =
            if marcado { (tema.m3_contenedor_primario, tema.m3_sobre_contenedor_primario) } else { (tema.m3_contenedor_maximo, tema.m3_sobre_menu) };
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
    div().relative().w_full().h(px(48.0)).flex().rounded_full().border_1().border_color(argb(0xFF7B_8764)).children(segmentos)
}

/// Opción elegida de un `SegmentedButton` y qué hacer al cambiarla.
pub struct Eleccion {
    pub elegida: usize,
    pub al_elegir: AlElegir,
}

/// `SegmentedButton` de Material 3 con la densidad compacta de escritorio:
/// 32 de alto contando el borde `outline`, rayas de 1 entre segmentos y
/// todos del ancho del más ancho. El elegido va en `secondaryContainer`
/// con la marca de 18 delante del texto (solo en él, así que el ancho
/// depende de cuál esté elegido, como en Flutter).
pub fn botones(id: &'static str, opciones: &[&'static str], eleccion: Eleccion, tema: &Tema, window: &Window) -> Div {
    let elegida = eleccion.elegida;
    let ancho = opciones.iter().enumerate().map(|(n, texto)| ancho_texto(texto, window) + 24.0 + if n == elegida { 26.0 } else { 0.0 }).fold(0.0, f32::max);
    let segmentos = opciones.iter().enumerate().map(|(n, texto)| {
        let (segmento, tinta) = segmento((id, n), ancho, &eleccion, tema);
        segmento
            .when(n == elegida, |d| d.child(Icono::new(iconos::CHECK_ROUNDED, tinta).tam(18.0)).child(div().w(px(8.0))))
            .child(Texto::boton(*texto, tinta).una_linea())
    });
    fila(segmentos, tema)
}

/// `SegmentedButton` con un icono de 18 en cada segmento y sin la marca
/// del elegido (`showSelectedIcon: false`): todos miden lo mismo.
pub fn con_iconos(id: &'static str, opciones: &[(char, &'static str)], eleccion: Eleccion, tema: &Tema, window: &Window) -> Div {
    let ancho = opciones.iter().map(|(_, texto)| ancho_texto(texto, window) + 24.0 + 26.0).fold(0.0, f32::max);
    let segmentos = opciones.iter().enumerate().map(|(n, (icono, texto))| {
        let (segmento, tinta) = segmento((id, n), ancho, &eleccion, tema);
        segmento.child(Icono::new(*icono, tinta).tam(18.0)).child(div().w(px(8.0))).child(Texto::boton(*texto, tinta).una_linea())
    });
    fila(segmentos, tema)
}

/// Un segmento vacío, con su fondo, su raya y su clic; devuelve también su tinta.
fn segmento(id: (&'static str, usize), ancho: f32, eleccion: &Eleccion, tema: &Tema) -> (Stateful<Div>, Rgba) {
    let n = id.1;
    let marcado = n == eleccion.elegida;
    let tinta = if marcado { tema.m3_sobre_tonal } else { tema.m3_sobre_menu };
    let al_elegir = eleccion.al_elegir.clone();
    let segmento = div()
        .id(id)
        .w(px(ancho))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .when(n > 0, |d| d.border_l_1().border_color(tema.m3_contorno))
        .when(marcado, |d| d.bg(tema.m3_tonal))
        .cursor_pointer()
        .hover(move |s| s.bg(con_alfa(tinta, 0.08)))
        .on_click(move |_, w, cx| al_elegir(n, w, cx));
    (segmento, tinta)
}

fn fila(segmentos: impl IntoIterator<Item = Stateful<Div>>, tema: &Tema) -> Div {
    div().flex_none().h(px(32.0)).flex().rounded_full().overflow_hidden().border_1().border_color(tema.m3_contorno).children(segmentos)
}

/// Ancho de `labelLarge` (14 px, peso 500). Flutter no cuenta aquí el
/// espaciado entre letras (medido en la captura).
fn ancho_texto(texto: &str, window: &Window) -> f32 {
    let mut fuente = fuentes::fuente(fuentes::SANS);
    fuente.weight = gpui_kit::FontWeight(500.0);
    let corrida = TextRun { len: texto.len(), font: fuente, color: gpui_kit::black(), background_color: None, underline: None, strikethrough: None };
    let linea = window.text_system().layout_line(texto, px(14.0), &[corrida], None);
    f32::from(linea.width)
}

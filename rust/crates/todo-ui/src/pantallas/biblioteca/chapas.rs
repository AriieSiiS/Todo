//! Chapas de las esquinas de una portada: el tipo a la izquierda y, a la
//! derecha, la temporada, el 100 % de logros, la nota y las veces vista.

use gpui_kit::{div, prelude::*, px, AnyElement, Div, Rgba};
use todo_aplicacion::biblioteca::{progreso, textos};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;

use super::comun;
use super::portadas::sombra;

const FONDO_CHAPA: u32 = 0xD920_2732;
const DORADO: u32 = 0xFFF7_D36B;
const BLANCO: Rgba = argb(0xFFFF_FFFF);

/// Chapa redonda oscura con borde blanco suave.
fn chapa_oscura(borde: Rgba) -> Div {
    div().relative().flex().items_center().bg(argb(FONDO_CHAPA)).rounded_full().child(div().absolute().inset_0().rounded_full().border_1().border_color(borde))
}

pub(super) fn chapa_tipo(e: &ElementoBiblioteca) -> Div {
    chapa_oscura(con_alfa(BLANCO, 0.18)).size(px(28.0)).justify_center().child(Icono::new(comun::icono(e.tipo), comun::color(e.tipo)).tam(15.0))
}

/// Temporada de una serie, gemela de la chapa del tipo.
pub(super) fn chapa_temporada(temporada: i64) -> Div {
    let texto = Texto::new(format!("T{temporada}"), BLANCO).tam(11.0).peso(800).alto(1.0);
    chapa_oscura(con_alfa(BLANCO, 0.18)).size(px(28.0)).justify_center().child(texto)
}

/// Temporada, 100 %, nota y veces vista, en columna y separadas 5.
pub(super) fn chapas_derecha(e: &ElementoBiblioteca, platino: bool) -> Option<Div> {
    let veces = progreso::veces_vista(e);
    let mut lista: Vec<AnyElement> = Vec::new();
    lista.extend(e.temporada.map(|n| chapa_temporada(n).into_any_element()));
    if platino {
        let texto = Texto::new("100 %", argb(DORADO)).tam(11.0).peso(800).alto(1.0);
        let chapa = chapa_oscura(con_alfa(argb(DORADO), 0.85))
            .h(px(28.0))
            .px(px(8.0))
            .gap(px(5.0))
            .child(Icono::new(i::EMOJI_EVENTS_ROUNDED, argb(DORADO)).tam(16.0))
            .child(texto);
        lista.push(chapa.into_any_element());
    }
    if let Some(v) = e.valoracion {
        let texto = Texto::new(textos::valoracion(v), BLANCO).tam(11.0).peso(800);
        let chapa =
            chapa_oscura(con_alfa(BLANCO, 0.22)).px(px(8.0)).py(px(5.0)).gap(px(4.0)).child(Icono::new(i::STAR_ROUNDED, argb(DORADO)).tam(13.0)).child(texto);
        lista.push(chapa.into_any_element());
    }
    if veces > 1 {
        let verde = argb(0xFF60_7A4D);
        let chapa = div()
            .flex()
            .items_center()
            .gap(px(3.0))
            .px(px(8.0))
            .py(px(6.0))
            .rounded_full()
            .bg(argb(0xDDEF_F4E7))
            .shadow(vec![sombra(0xFF00_0000, 0.22, (4.0, 10.0, 0.0))])
            .child(Icono::new(i::REPLAY_ROUNDED, verde).tam(15.0))
            .child(Texto::new(format!("x{veces}"), verde).tam(11.0).peso(900));
        lista.push(chapa.into_any_element());
    }
    (!lista.is_empty()).then(|| div().absolute().top(px(8.0)).right(px(8.0)).flex().flex_col().items_end().gap(px(5.0)).children(lista))
}

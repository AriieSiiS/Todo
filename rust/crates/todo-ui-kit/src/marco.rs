//! Caja de los campos de formulario (`InputDecorator` con el tema de Todo).
//!
//! Relleno `paper`, radio 18, borde `line` (musgo de 1,4 con el foco) que no
//! ocupa sitio, como `OutlineInputBorder`. Con densidad compacta una línea
//! mide 48: 12 arriba y abajo. Medido en la captura: el texto empieza a 20
//! del borde, o a 44 si hay icono delante (el icono, a 8).

use gpui_kit::{div, prelude::*, px, AnyElement, Div, Rgba};

use crate::icono::Icono;
use crate::Tema;

pub const ALTO: f32 = 48.0;
pub const RADIO: f32 = 18.0;

/// Borde exterior que no ocupa sitio.
fn borde(color: Rgba, ancho: f32) -> Div {
    div().absolute().top_0().left_0().size_full().rounded(px(RADIO)).border(px(ancho)).border_color(color)
}

/// Caja vacía: el que la usa pone el contenido.
pub fn caja(tema: &Tema, enfocada: bool) -> Div {
    let (color, ancho) = if enfocada { (tema.acento, 1.4) } else { (tema.borde_panel, 1.0) };
    div().relative().w_full().min_h(px(ALTO)).bg(tema.panel).rounded(px(RADIO)).child(borde(color, ancho))
}

/// Caja con su contenido colocado: icono opcional, contenido y algo al
/// final (la flecha de un desplegable o el contador de un campo).
pub fn campo(tema: &Tema, enfocada: bool, icono: Option<char>, contenido: impl IntoElement, final_: Option<AnyElement>) -> Div {
    let derecha = if final_.is_some() { 12.0 } else { 20.0 };
    let mut fila = div().flex().items_center().w_full().min_h(px(ALTO)).pr(px(derecha));
    fila = match icono {
        Some(c) => fila.pl(px(8.0)).child(Icono::new(c, tema.m3_variante)).child(div().w(px(12.0))),
        None => fila.pl(px(20.0)),
    };
    let fila = fila.child(div().flex_1().min_w_0().py(px(12.0)).child(contenido)).children(final_);
    caja(tema, enfocada).child(fila)
}

//! Caja de los campos de formulario (`InputDecorator` con el tema de Todo).
//!
//! Relleno `paper`, radio 18, borde `line` (musgo de 1,4 con el foco) que no
//! ocupa sitio, como `OutlineInputBorder`. Con densidad compacta una línea
//! mide 48: 12 arriba y abajo. Medido en la captura: el texto empieza a 20
//! del borde, o a 44 si hay icono delante (el icono, a 8).

use gpui_kit::{div, prelude::*, px, AnyElement, App, Div, Entity, Rgba, SharedString, Window};

use crate::borde::anillo;
use crate::campo::Campo;
use crate::icono::Icono;
use crate::texto::Texto;
use crate::Tema;

pub const ALTO: f32 = 48.0;
pub const RADIO: f32 = 18.0;

/// Caja vacía: el que la usa pone el contenido.
pub fn caja(tema: &Tema, enfocada: bool) -> Div {
    let (color, ancho) = if enfocada { (tema.acento, 1.4) } else { (tema.borde_panel, 1.0) };
    div().relative().w_full().min_h(px(ALTO)).bg(tema.panel).rounded(px(RADIO)).child(anillo(color, ancho, RADIO))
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

/// Etiqueta subida al borde (`labelText` flotante): 12 px y un hueco en el
/// borde del color del relleno. `izquierda` es dónde empieza el hueco.
pub fn etiqueta_flotante(texto: impl Into<SharedString>, color: Rgba, relleno: Rgba, izquierda: f32) -> Div {
    let hueco = div().absolute().left_0().right_0().top(px(9.0)).h(px(1.5)).bg(relleno);
    div()
        .absolute()
        .top(px(-9.0))
        .left(px(izquierda))
        .px(px(4.0))
        .child(hueco)
        .child(Texto::new(texto, color).tam(12.0).alto(1.5).espaciado(0.4).una_linea())
}

/// Campo con `labelText`: vacío y sin foco, la etiqueta se ve dentro (la
/// pinta el propio `Campo`); si no, sube al borde. Medido en la captura de
/// la búsqueda de Categorías: con radio 18 el hueco empieza a 17 del borde.
pub fn con_etiqueta(tema: &Tema, entidad: &Entity<Campo>, icono: Option<char>, window: &Window, cx: &App) -> Div {
    let campo_ = entidad.read(cx);
    let enfocado = campo_.enfocado(window);
    let caja = campo(tema, enfocado, icono, entidad.clone(), None);
    let mut envoltorio = div().relative().w_full().child(caja);
    if campo_.etiqueta_arriba(window) && !campo_.texto_etiqueta().is_empty() {
        let color = if enfocado { tema.m3_primario } else { tema.m3_variante };
        envoltorio = envoltorio.child(etiqueta_flotante(campo_.texto_etiqueta().clone(), color, tema.panel, 17.0));
    }
    envoltorio
}

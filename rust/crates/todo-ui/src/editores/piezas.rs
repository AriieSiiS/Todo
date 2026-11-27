//! Piezas comunes de los editores (`editor_components.dart`): cabecera y
//! pie de los diálogos grandes, cajas de borde suave y tarjetas laterales.

use gpui_kit::{div, prelude::*, px, Div, IntoElement, SharedString, Stateful};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos, Tema};

/// Caja de borde suave (`_softBorderBox`): `outlineVariant`, radio 16.
pub(crate) fn caja_suave(tema: &Tema) -> Div {
    div().border_1().border_color(tema.m3_divisor).rounded(px(16.0))
}

/// `_dialogHeader`: título, subtítulo y el botón de cerrar (que se devuelve
/// aparte para que cada editor le ponga su acción).
pub(crate) fn cabecera(titulo: impl Into<SharedString>, subtitulo: impl Into<SharedString>, cerrar: Stateful<Div>, tema: &Tema) -> Div {
    div()
        .flex()
        .items_start()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(Texto::titular(titulo, tema.texto_fuerte))
                // 6 en Flutter; su línea de 33,4 px deja un píxel más que la nuestra.
                .child(div().h(px(7.0)))
                .child(Texto::cuerpo(subtitulo, tema.texto_suave)),
        )
        .child(cerrar)
}

/// Botón de cerrar de la cabecera.
pub(crate) fn boton_cerrar(id: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    boton::de_icono(id, iconos::CLOSE_ROUNDED, tema.m3_variante)
}

/// `_AsideCard`: caja suave con título de 18 en negrita y subtítulo.
pub(crate) fn tarjeta_lateral(titulo: &'static str, subtitulo: &'static str, contenido: impl IntoElement, tema: &Tema) -> Div {
    caja_suave(tema)
        .w_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .child(Texto::new(titulo, tema.texto_fuerte).tam(18.0).peso(700))
        .child(div().h(px(4.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave))
        .child(div().h(px(12.0)))
        .child(contenido)
}

/// `_summaryLine`: icono musgo de 16, 10 de separación y el texto.
pub(crate) fn linea_resumen(icono: char, texto: impl Into<SharedString>, tema: &Tema) -> Div {
    div()
        .pb(px(10.0))
        .flex()
        .items_center()
        .child(Icono::new(icono, argb(0xFF70_835D)).tam(16.0))
        .child(div().w(px(10.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(texto, tema.texto_fuerte)))
}

/// `_tagChip`: pastilla de 13 px en peso 600, 10 × 5 de relleno.
pub(crate) fn chip_etiqueta(texto: &'static str, fondo: gpui_kit::Rgba, tinta: gpui_kit::Rgba) -> Div {
    div().flex_none().px(px(10.0)).py(px(5.0)).rounded_full().bg(fondo).child(Texto::new(texto, tinta).tam(13.0).peso(600))
}

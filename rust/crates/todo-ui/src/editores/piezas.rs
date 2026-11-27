//! Piezas comunes de los editores (`editor_components.dart`): cabecera y
//! pie de los diálogos grandes, cajas de borde suave y tarjetas laterales.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, ElementId, IntoElement, SharedString, Stateful};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::{argb, con_alfa};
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

/// `_AsideCard`: caja suave con título de 18 en negrita y, si hay, subtítulo.
pub(crate) fn tarjeta_lateral(titulo: &'static str, subtitulo: Option<&'static str>, contenido: impl IntoElement, tema: &Tema) -> Div {
    caja_suave(tema)
        .w_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .child(Texto::new(titulo, tema.texto_fuerte).tam(18.0).peso(700))
        .when_some(subtitulo, |d, s| d.child(div().h(px(4.0))).child(Texto::cuerpo(s, tema.texto_suave)))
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
pub(crate) fn chip_etiqueta(texto: impl Into<SharedString>, fondo: gpui_kit::Rgba, tinta: gpui_kit::Rgba) -> Div {
    div().flex_none().px(px(10.0)).py(px(5.0)).rounded_full().bg(fondo).child(Texto::new(texto, tinta).tam(13.0).peso(600))
}

/// `IconButton` con icono de 18.
pub(crate) fn boton_pequeno(id: impl Into<SharedString>, icono: char, tema: &Tema) -> Stateful<Div> {
    let color = tema.m3_variante;
    div()
        .id(ElementId::Name(id.into()))
        .flex_none()
        .size(px(40.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(con_alfa(color, 0.08)))
        .child(Icono::new(icono, color).tam(18.0))
}

/// `suffixText` «N/máximo» de un campo: solo con foco o con texto.
pub(crate) fn contador(largo: usize, maximo: usize, visible: bool, tema: &Tema) -> Option<AnyElement> {
    visible.then(|| {
        div()
            .self_start()
            .pt(px(12.0))
            .pr(px(8.0))
            .child(Texto::new(format!("{largo}/{maximo}"), tema.m3_variante).tam(16.0).espaciado(0.5).una_linea())
            .into_any_element()
    })
}

/// Colores de `_ColorPicker`.
pub(crate) const COLORES: [u32; 9] = [0xFF60_7A5A, 0xFFC8_A46A, 0xFFAA_5C4D, 0xFF6A_7D93, 0xFF8C_6D8A, 0xFFF2_A67A, 0xFF8F_B6EF, 0xFFAA_D5A1, 0xFFB7_AAA3];

/// `_ColorPicker`: círculos de 28 con aro negro de 2 en el elegido, en filas
/// con 10 de separación.
pub(crate) fn circulos_color<T: 'static>(elegido: u32, cx: &Context<T>, poner: impl Fn(&mut T, u32, &mut Context<T>) + Clone + 'static) -> Div {
    let circulos = COLORES.iter().map(|&valor| {
        let aro = if valor == elegido { argb(0xFF00_0000) } else { con_alfa(argb(0xFF00_0000), 0.0) };
        let poner = poner.clone();
        div()
            .id(("color", valor as usize))
            .size(px(28.0))
            .flex_none()
            .rounded_full()
            .bg(argb(valor))
            .border(px(2.0))
            .border_color(aro)
            .cursor_pointer()
            .on_click(cx.listener(move |e, _, _, cx| poner(e, valor, cx)))
    });
    div().flex().flex_wrap().gap(px(10.0)).children(circulos)
}

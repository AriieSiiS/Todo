//! Subtareas y notas del editor.

use gpui_kit::{div, prelude::*, px, Context, Div, SharedString, Window};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos, Tema};

use super::formulario::{caja_de_campo, hueco, seccion};
use super::{subtarea, EditorTarea};
use crate::editores::etiqueta;

/// Caja de borde suave (`_softBorderBox`): `outlineVariant`, radio 16.
pub(super) fn caja_suave(tema: &Tema) -> Div {
    div().border_1().border_color(tema.m3_divisor).rounded(px(16.0))
}

/// `IconButton` con icono de 18.
pub(super) fn boton_pequeno(id: impl Into<SharedString>, icono: char, tema: &Tema) -> gpui_kit::Stateful<Div> {
    let color = tema.m3_variante;
    div()
        .id(gpui_kit::ElementId::Name(id.into()))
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

pub(super) fn subtareas(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    let primario = tema.m3_primario;
    // `TextButton.icon` con relleno 8/10 y tamaño mínimo cero.
    let anadir = div()
        .id("anadir-subtarea")
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .hover(move |s| s.bg(con_alfa(primario, 0.08)))
        .child(Icono::new(iconos::ADD_ROUNDED, primario).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta("Añadir subtarea", primario))
        .on_click(cx.listener(|e, _, window, cx| {
            let tema = Tema::actual(cx);
            let campo = subtarea(String::new(), &tema, window, cx);
            e.subtareas.push(campo);
            cx.notify();
        }));
    let cabecera = div().h(px(24.0)).flex().items_center().child(etiqueta("Subtareas", tema)).child(div().flex_1()).child(anadir);
    let mut columna = div().flex().flex_col().child(cabecera).child(hueco(6.0));
    if !e.subtareas.is_empty() {
        let filas = e.subtareas.iter().enumerate().map(|(n, campo)| {
            let quitar = boton_pequeno(SharedString::from(format!("quitar-subtarea-{n}")), iconos::DELETE_OUTLINE_ROUNDED, tema)
                .on_click(cx.listener(move |e, _, _, cx| {
                    if n < e.subtareas.len() {
                        e.subtareas.remove(n);
                    }
                    cx.notify();
                }));
            let fila = div()
                .px(px(12.0))
                .py(px(10.0))
                .flex()
                .items_center()
                .child(Icono::new(iconos::DRAG_INDICATOR_ROUNDED, argb(0xFFB6_ADA0)))
                .child(div().w(px(8.0)))
                .child(Icono::new(iconos::CHECK_BOX_OUTLINE_BLANK_ROUNDED, argb(0xFF8D_8477)).tam(18.0))
                .child(div().w(px(10.0)))
                .child(div().flex_1().min_w_0().child(campo.clone()))
                .child(quitar);
            div().flex().flex_col().when(n > 0, |d| d.child(divisor(tema))).child(fila)
        });
        columna = columna.child(caja_suave(tema).flex().flex_col().children(filas));
    }
    columna
}

/// Notas: de 3 a 5 líneas y el contador «N/300» (visible con foco o texto).
pub(super) fn notas(e: &EditorTarea, tema: &Tema, window: &Window, cx: &Context<EditorTarea>) -> Div {
    let campo = e.notas.read(cx);
    let largo = campo.texto().encode_utf16().count();
    let contador = (campo.enfocado(window) || largo > 0).then(|| {
        div()
            .self_start()
            .pt(px(12.0))
            .pr(px(8.0))
            .child(Texto::new(format!("{largo}/300"), tema.m3_variante).tam(16.0).espaciado(0.5).una_linea())
            .into_any_element()
    });
    seccion("Notas", caja_de_campo(&e.notas, None, contador, window, cx), tema)
}

//! «Tareas iniciales» del editor de proyectos.
//!
//! Como en Flutter, el asa de arrastrar se dibuja pero no reordena.

use gpui_kit::{div, prelude::*, px, Context, Div, SharedString};
use todo_aplicacion::formato;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::formulario::hueco;
use super::{EditorProyecto, Fecha};
use crate::editores::etiqueta;
use crate::editores::piezas::{boton_pequeno, caja_suave};

pub(super) fn seccion(e: &EditorProyecto, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    let anadir = boton::texto_con_icono("anadir-inicial", i::ADD_ROUNDED, "Añadir tarea", tema)
        .on_click(cx.listener(|e, _, window, cx| e.anadir_borrador(window, cx)));
    let cabecera = div().flex().items_center().child(etiqueta("Tareas iniciales", tema)).child(div().flex_1()).child(anadir);
    let lista = if e.borradores.is_empty() {
        caja_suave(tema).p(px(14.0)).child(Texto::cuerpo("Sin tareas iniciales todavía.", tema.texto_suave))
    } else {
        caja_suave(tema).flex().flex_col().children((0..e.borradores.len()).map(|n| fila(e, n, tema, cx)))
    };
    div()
        .flex()
        .flex_col()
        .child(cabecera)
        .child(hueco(4.0))
        .child(Texto::new("Arrastra para reordenar · Agrega fecha límite para lo importante.", tema.texto_suave).tam(13.0))
        .child(hueco(8.0))
        .child(lista)
}

/// Asa, casilla, título, día y papelera.
fn fila(e: &EditorProyecto, n: usize, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    let borrador = &e.borradores[n];
    let dia = div()
        .id(SharedString::from(format!("dia-inicial-{n}")))
        .flex_none()
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(12.0))
        .bg(tema.m3_contenedor_maximo)
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(move |e, _, window, cx| e.abrir_fecha(Fecha::Borrador(n), window, cx)))
        .child(Icono::new(i::CALENDAR_MONTH_OUTLINED, tema.m3_sobre_menu).tam(16.0))
        .child(div().w(px(8.0)))
        .child(Texto::cuerpo(formato::fecha_corta(borrador.dia), tema.texto_fuerte).una_linea());
    let quitar = boton_pequeno(SharedString::from(format!("quitar-inicial-{n}")), i::DELETE_OUTLINE_ROUNDED, tema).on_click(cx.listener(
        move |e, _, _, cx| {
            e.cambiar(cx, |e| {
                if n < e.borradores.len() {
                    e.borradores.remove(n);
                }
            })
        },
    ));
    let fila = div()
        .px(px(12.0))
        .py(px(10.0))
        .flex()
        .items_center()
        .child(Icono::new(i::DRAG_INDICATOR_ROUNDED, argb(0xFFB6_ADA0)))
        .child(div().w(px(8.0)))
        .child(Icono::new(i::CHECK_BOX_OUTLINE_BLANK_ROUNDED, argb(0xFF8D_8477)).tam(18.0))
        .child(div().w(px(10.0)))
        .child(div().flex_1().min_w_0().child(borrador.titulo.clone()))
        .child(div().w(px(10.0)))
        .child(dia)
        .child(quitar);
    div().flex().flex_col().when(n > 0, |d| d.child(divisor(tema))).child(fila)
}

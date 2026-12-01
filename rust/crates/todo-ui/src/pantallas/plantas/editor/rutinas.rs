//! Tarjeta de una rutina en el editor (`_routineEditor`): tipo, título,
//! instrucciones, frecuencia con su intervalo, meses activos, primera
//! fecha y si está activa.

use gpui_kit::{div, prelude::*, px, Context, Div, Window};
use todo_aplicacion::plantas_tareas::etiqueta_cuidado;
use todo_dominio::enumerados::TipoRecurrencia;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::formulario::{con_error, con_etiqueta, con_marco, hueco};
use super::{Borrador, EditorPlanta, Fecha, Menu};

/// Opciones de «Frecuencia».
pub(super) const FRECUENCIAS: [(TipoRecurrencia, &str); 5] = [
    (TipoRecurrencia::Diaria, "Diaria"),
    (TipoRecurrencia::CadaXDias, "Cada X días"),
    (TipoRecurrencia::Semanal, "Semanal"),
    (TipoRecurrencia::Mensual, "Cada X meses"),
    (TipoRecurrencia::Anual, "Anual"),
];

/// Tipo de cuidado y el botón para quitar la rutina.
fn arriba(n: usize, r: &Borrador, tema: &Tema, cx: &Context<EditorPlanta>) -> Div {
    let tipo = desplegable::campo(format!("tipo-rutina-{n}"), &Opcion::texto(etiqueta_cuidado(r.tipo)), None, &r.medida_tipo, tema).on_click(cx.listener(
        move |e, _, _, cx| {
            e.menu = Some(Menu::Tipo(n));
            cx.notify();
        },
    ));
    let quitar = boton::de_icono(format!("quitar-rutina-{n}"), i::DELETE_OUTLINE_ROUNDED, tema.m3_variante).on_click(cx.listener(move |e, _, _, cx| {
        if n < e.rutinas.len() {
            e.rutinas.remove(n);
        }
        e.menu = None;
        cx.notify();
    }));
    div().flex().items_center().child(div().flex_1().min_w_0().child(con_etiqueta(tipo, "Tipo", tema))).child(div().w(px(8.0)).flex_none()).child(quitar)
}

/// Primera fecha y el interruptor «Activa».
fn abajo(n: usize, r: &Borrador, tema: &Tema, cx: &Context<EditorPlanta>) -> Div {
    let primera = boton::texto_con_icono(format!("primera-rutina-{n}"), i::EVENT_OUTLINED, format!("Primera fecha: {}", r.primera.format("%d/%m/%Y")), tema)
        .on_click(cx.listener(move |e, _, _, cx| e.abrir_fecha(Fecha::Rutina(n), cx)));
    let activa = interruptor(format!("activa-rutina-{n}"), r.activa, tema).on_click(cx.listener(move |e, _, _, cx| {
        if let Some(r) = e.rutinas.get_mut(n) {
            r.activa = !r.activa;
        }
        cx.notify();
    }));
    div().flex().items_center().child(primera).child(div().flex_1()).child(activa).child(Texto::cuerpo("Activa", tema.texto_fuerte))
}

pub(super) fn tarjeta(n: usize, r: &Borrador, tema: &Tema, window: &Window, cx: &Context<EditorPlanta>) -> Div {
    let arriba = arriba(n, r, tema, cx);
    let frecuencia_actual = FRECUENCIAS.iter().find(|(f, _)| *f == r.frecuencia).map_or(FRECUENCIAS[0].1, |(_, t)| t);
    let frecuencia = desplegable::campo(format!("frecuencia-rutina-{n}"), &Opcion::texto(frecuencia_actual), None, &r.medida_frecuencia, tema).on_click(
        cx.listener(move |e, _, _, cx| {
            e.menu = Some(Menu::Frecuencia(n));
            cx.notify();
        }),
    );
    let repeticion = div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(con_etiqueta(frecuencia, "Frecuencia", tema)))
        .child(div().w(px(10.0)).flex_none())
        .child(div().w(px(110.0)).flex_none().child(con_marco(&r.intervalo, tema, window, cx)));
    let abajo = abajo(n, r, tema, cx);
    let error = r.sin_titulo.then_some("Escribe un título");
    let columna = div()
        .p(px(14.0))
        .flex()
        .flex_col()
        .child(arriba)
        .child(hueco(10.0))
        .child(con_error(con_marco(&r.titulo, tema, window, cx), error, tema))
        .child(hueco(10.0))
        .child(con_marco(&r.instrucciones, tema, window, cx))
        .child(hueco(10.0))
        .child(repeticion)
        .child(hueco(10.0))
        .child(con_marco(&r.meses, tema, window, cx))
        .child(hueco(6.0))
        .child(abajo);
    let tarjeta = div().relative().bg(tema.panel).rounded(px(18.0)).child(columna).child(borde_de_color(tema.borde_panel, 18.0));
    div().pb(px(12.0)).child(tarjeta)
}

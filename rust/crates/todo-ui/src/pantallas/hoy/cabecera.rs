//! Cabecera de Hoy (`_ReferenceTodayHeader` y `_ReferenceHeaderControls`).

use gpui_kit::{div, prelude::*, px, Context, SharedString};
use todo_aplicacion::formato;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::tema::{argb, con_alfa, velo};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use super::dialogos::DialogoHoy;
use super::menus::{self, MenuHoy};
use super::{PantallaHoy, Vista};

pub fn cabecera(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let dia = v.pantalla.dia;
    let titulo = if v.es_hoy() { "Hoy" } else { formato::dia_largo(dia) };
    let mut fecha = div()
        .flex()
        .items_center()
        .child(Texto::new(formato::fecha_numerica(dia), v.tema.texto_suave).tam(15.0).alto(1.2));
    if !v.espacio.rutinas_pausadas().is_empty() {
        let boton = div()
            .id("rutinas-en-pausa")
            .size(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .on_click(cx.listener(|p, _, _, cx| p.abrir_dialogo(DialogoHoy::Rutinas, cx)))
            .child(Icono::new(i::PAUSE_CIRCLE_OUTLINE_ROUNDED, v.tema.texto_suave).tam(18.0));
        fecha = fecha.child(div().w(px(8.0))).child(boton);
    }
    div()
        .flex()
        .items_start()
        .flex_none()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(Texto::titulo_pagina(titulo, v.tema.texto_fuerte))
                .child(div().h(px(6.0)))
                .child(fecha),
        )
        .child(controles(v, cx))
}

fn controles(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let manual = v.espacio.hay_dia_manual();
    let siguiente = if manual { i::CHECK_ROUNDED } else { i::SKIP_NEXT_ROUNDED };
    div()
        .flex()
        .flex_wrap()
        .gap(px(10.0))
        .child(pastilla("nueva-tarea", i::ADD_ROUNDED, "Nueva tarea", true, &v.tema).on_click(cx.listener(|p, _, _, cx| p.nueva_tarea(cx))))
        .child(
            circulo("dia-anterior", i::SKIP_PREVIOUS_ROUNDED, manual, &v.tema)
                .on_click(cx.listener(|p, _, _, cx| p.mover_dia(false, cx))),
        )
        .child(circulo("dia-siguiente", siguiente, manual, &v.tema).on_click(cx.listener(|p, _, _, cx| p.mover_dia(true, cx))))
        .child(menus::boton(pastilla("filtrar", i::FILTER_ALT_OUTLINED, "Filtrar", false, &v.tema), MenuHoy::Filtrar, cx))
        .child(menus::boton(pastilla("ordenar", i::SWAP_VERT_ROUNDED, "Ordenar", false, &v.tema), MenuHoy::Ordenar, cx))
}

/// Botón con forma de píldora (`_TodayHeaderButton`): 48 de alto, 154 mínimo.
fn pastilla(id: &'static str, icono: char, texto: &'static str, principal: bool, tema: &Tema) -> gpui_kit::Stateful<gpui_kit::Div> {
    let (fondo, tinta, borde) = if principal {
        (argb(0xFF26_3625), argb(0xFFFF_FCF8), argb(0xFF26_3625))
    } else {
        (tema.panel, tema.texto_fuerte, tema.borde_panel)
    };
    div()
        .id(id)
        .h(px(48.0))
        .min_w(px(154.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(fondo)
        .border_1()
        .border_color(borde)
        .rounded_full()
        .cursor_pointer()
        .hover(move |s| s.bg(velo(fondo, tinta)))
        .child(Icono::new(icono, tinta).tam(18.0))
        .child(div().w(px(8.0)))
        .child(Texto::new(SharedString::from(texto), tinta).tam(15.0).peso(if principal { 700 } else { 500 }).una_linea())
}

/// Botón redondo de 48 para mover el día (`_TodayShiftDayButton`).
fn circulo(id: &'static str, icono: char, activo: bool, tema: &Tema) -> gpui_kit::Stateful<gpui_kit::Div> {
    let fondo = if activo { con_alfa(tema.acento, 0.16) } else { tema.panel };
    let tinta = if activo { tema.acento } else { tema.texto_suave };
    div()
        .id(id)
        .size(px(48.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(fondo)
        .border_1()
        .border_color(if activo { tema.acento } else { tema.borde_panel })
        .rounded_full()
        .cursor_pointer()
        .hover(move |s| s.bg(velo(fondo, tinta)))
        .child(Icono::new(icono, tinta).tam(20.0))
}

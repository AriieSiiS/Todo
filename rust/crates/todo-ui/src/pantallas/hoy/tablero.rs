//! Tablero de tareas del día y tarjeta de completadas (`_ReferenceTodayBoard`).

use gpui_kit::{div, prelude::*, px, AnyElement, Context};
use todo_ui_kit::boton;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::{argb, velo};
use todo_ui_kit::texto::Texto;

use super::{fila, PantallaHoy, Vista};

pub fn columna(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    div()
        .flex_1()
        .h_full()
        .flex()
        .flex_col()
        .child(tablero(v, cx))
        .child(div().h(px(18.0)).flex_none())
        .child(completadas(v, cx))
}

fn tablero(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let tareas = v.tareas();
    let total = tareas.len();
    let mut lista = div().id("tareas-del-dia").flex_1().min_h_0().overflow_y_scroll().flex().flex_col();
    if tareas.is_empty() {
        lista = lista.items_center().justify_center().child(Texto::cuerpo(vacio(v), v.tema.texto_suave));
    }
    for (indice, tarea) in tareas.into_iter().enumerate() {
        lista = lista.child(fila::tarea(v, tarea, cx));
        if indice + 1 != total {
            lista = lista.child(divisor(&v.tema));
        }
    }
    superficie(&v.tema)
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(cabecera(v, total, cx))
        .child(divisor(&v.tema))
        .children(v.pantalla.seleccionando.then(|| barra_seleccion(v)))
        .child(lista)
}

fn vacio(v: &Vista) -> &'static str {
    if v.pantalla.filtro.is_some() { "No hay tareas para este filtro." } else { "No hay tareas para este día." }
}

fn cabecera(v: &Vista, total: usize, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let titulo = if v.es_hoy() { "Tareas de hoy" } else { "Tareas del día" };
    let cuenta = div()
        .flex_none()
        .px(px(10.0))
        .py(px(4.0))
        .bg(v.tema.panel_alt)
        .rounded(px(12.0))
        .child(Texto::cuerpo(total.to_string(), v.tema.texto_suave));
    let (icono_sel, texto_sel) = if v.pantalla.seleccionando { (i::CLOSE_ROUNDED, "Cancelar") } else { (i::CHECKLIST_ROUNDED, "Seleccionar") };
    let icono_exp = if v.pantalla.subtareas_abiertas { i::EXPAND_LESS_ROUNDED } else { i::EXPAND_MORE_ROUNDED };
    let izquierda = div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .child(div().min_w_0().child(Texto::titular(titulo, v.tema.texto_fuerte).tam(21.0).una_linea()))
        .child(div().w(px(10.0)).flex_none())
        .child(cuenta)
        .children(v.pantalla.filtro.is_some().then(|| filtro_activo(v)));
    div()
        .flex()
        .items_center()
        .pt(px(12.0))
        .pb(px(12.0))
        .px(px(18.0))
        .child(izquierda)
        .child(
            boton::texto_con_icono("seleccionar", icono_sel, texto_sel, &v.tema)
                .on_click(cx.listener(|p, _, _, cx| p.alternar_modo_seleccion(cx))),
        )
        .child(boton::texto_con_icono("expandir", icono_exp, "Expandir todo", &v.tema).on_click(cx.listener(|p, _, _, cx| {
            p.subtareas_abiertas = !p.subtareas_abiertas;
            cx.notify();
        })))
}

/// `_SoftChip('Filtro activo')`.
fn filtro_activo(v: &Vista) -> impl IntoElement {
    div()
        .ml(px(10.0))
        .flex()
        .items_center()
        .px(px(10.0))
        .py(px(6.0))
        .rounded_full()
        .bg(v.tema.panel_alt)
        .child(Icono::new(i::TUNE_ROUNDED, v.tema.texto_suave).tam(16.0))
        .child(div().w(px(6.0)))
        .child(Texto::new("Filtro activo", v.tema.texto_suave).tam(13.0).peso(600))
}

fn barra_seleccion(v: &Vista) -> AnyElement {
    let elegidas = v.pantalla.elegidas.len();
    div()
        .w_full()
        .px(px(18.0))
        .py(px(14.0))
        .bg(v.tema.panel_alt)
        .border_b_1()
        .border_color(v.tema.borde_panel)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(Texto::titulo_medio(format!("{elegidas} seleccionadas"), v.tema.texto_fuerte))
        .child(boton::contorno("seleccionar-visibles", &v.tema).child(boton::etiqueta("Seleccionar visibles", v.tema.texto_fuerte)))
        .into_any_element()
}

fn completadas(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let lista = v.espacio.completadas_del_dia(v.pantalla.dia);
    let abierta = v.pantalla.ver_completadas;
    let chevron = if abierta { i::EXPAND_LESS_ROUNDED } else { i::EXPAND_MORE_ROUNDED };
    let fondo = v.tema.panel;
    let tinta = v.tema.texto_fuerte;
    let cabecera = div()
        .id("ver-completadas")
        .flex()
        .items_center()
        .pt(px(16.0))
        .pb(px(16.0))
        .px(px(18.0))
        .rounded(px(26.0))
        .cursor_pointer()
        .hover(move |s| s.bg(velo(fondo, tinta)))
        .on_click(cx.listener(|p, _, _, cx| {
            p.ver_completadas = !p.ver_completadas;
            cx.notify();
        }))
        .child(Icono::new(i::CHECK_CIRCLE_ROUNDED, argb(0xFF70_835D)))
        .child(div().w(px(10.0)))
        .child(div().flex_1().child(Texto::titulo_medio(format!("{} completadas hoy", lista.len()), v.tema.texto_fuerte)))
        .child(Icono::new(chevron, v.tema.m3_icono));
    let mut tarjeta = superficie(&v.tema).flex_none().flex().flex_col().child(cabecera);
    if abierta {
        tarjeta = tarjeta.child(divisor(&v.tema));
        if lista.is_empty() {
            tarjeta = tarjeta.child(div().p(px(18.0)).child(Texto::cuerpo("Todavía no hay tareas completadas.", v.tema.texto_suave)));
        }
        let total = lista.len();
        for (indice, completada) in lista.iter().enumerate() {
            tarjeta = tarjeta.child(fila::completada(v, completada, cx));
            if indice + 1 != total {
                tarjeta = tarjeta.child(divisor(&v.tema));
            }
        }
    }
    tarjeta
}

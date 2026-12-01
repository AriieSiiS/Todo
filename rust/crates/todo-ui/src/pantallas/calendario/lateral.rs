//! Lateral del día elegido (`_CalendarMonthSidePanel`), en Mes y Semana.

use chrono::{Datelike, NaiveDate};
use gpui_kit::{div, prelude::*, px, Context, Div, SharedString};
use todo_aplicacion::calendario::{fin_del_dia, titulo_dia, Entrada};
use todo_aplicacion::formato;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::piezas::{self, NARANJA};
use super::{primero, Modo, PantallaCalendario};

/// «Ver agenda completa»: abre la agenda, no hace nada (en la semana, como
/// en Flutter) o queda apagado si la pestaña Agenda está oculta.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BotonAgenda {
    Abre,
    Nada,
    Apagado,
}

/// Lo del día elegido, separado como en Flutter, y las tres siguientes.
struct DelDia<'a> {
    activas: Vec<&'a Entrada>,
    hechas: Vec<&'a Entrada>,
    eventos: Vec<&'a Entrada>,
    solapes: Vec<&'a str>,
    proximas: Vec<&'a Entrada>,
}

fn del_dia(entradas: &[Entrada], dia: NaiveDate) -> DelDia<'_> {
    let del_dia: Vec<&Entrada> = entradas.iter().filter(|e| e.inicio.date() == dia).collect();
    let fin = fin_del_dia(dia);
    DelDia {
        activas: del_dia.iter().copied().filter(|e| e.es_tarea && !e.completada).collect(),
        hechas: del_dia.iter().copied().filter(|e| e.es_tarea && e.completada).collect(),
        eventos: del_dia.iter().copied().filter(|e| !e.es_tarea).collect(),
        solapes: del_dia.iter().filter(|e| !e.solapes.is_empty()).map(|e| e.titulo.as_str()).collect(),
        proximas: entradas.iter().filter(|e| e.inicio > fin && !e.completada).take(3).collect(),
    }
}

pub(super) fn panel(
    p: &PantallaCalendario,
    (entradas, dia): (&[Entrada], NaiveDate),
    agenda: BotonAgenda,
    tema: &Tema,
    cx: &Context<PantallaCalendario>,
) -> Div {
    let d = del_dia(entradas, dia);
    let titulo = div()
        .pt(px(16.0))
        .px(px(18.0))
        .pb(px(14.0))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(piezas::titular(titulo_dia(dia), tema)))
        .child(Icono::new(i::CALENDAR_TODAY_OUTLINED, tema.texto_suave).tam(18.0));
    let n_eventos = if d.eventos.len() == 1 { "evento" } else { "eventos" };
    let cifras = div()
        .px(px(18.0))
        .pb(px(14.0))
        .flex()
        .child(cifra(d.activas.len(), "tareas", tema))
        .child(div().w(px(10.0)).flex_none())
        .child(cifra(d.eventos.len(), n_eventos, tema))
        .child(div().w(px(10.0)).flex_none())
        .child(cifra(d.hechas.len(), "hechas", tema));
    let cuerpo = cuerpo(p, &d, agenda, tema, cx);
    superficie(tema).size_full().flex().flex_col().child(titulo).child(cifras).child(divisor(tema)).child(cuerpo)
}

/// Tareas, eventos, solapes, próximos y «Ver agenda completa».
fn cuerpo(p: &PantallaCalendario, d: &DelDia, agenda: BotonAgenda, tema: &Tema, cx: &Context<PantallaCalendario>) -> gpui_kit::Stateful<Div> {
    let tareas = if d.activas.is_empty() && d.hechas.is_empty() {
        piezas::vacia("No hay tareas este día.", tema).into_any_element()
    } else {
        let filas = d.activas.iter().chain(d.hechas.iter()).map(|e| fila_tarea(p, e, tema, cx));
        div().flex().flex_col().children(filas).into_any_element()
    };
    let lista_eventos = if d.eventos.is_empty() {
        piezas::vacia("No hay eventos este día.", tema).into_any_element()
    } else {
        div().flex().flex_col().children(d.eventos.iter().map(|e| fila_evento(p, e, tema, cx))).into_any_element()
    };
    let lista_proximas = if d.proximas.is_empty() {
        piezas::vacia("No hay próximos elementos.", tema).into_any_element()
    } else {
        div().flex().flex_col().children(d.proximas.iter().map(|e| fila_proxima(e, tema))).into_any_element()
    };
    let aviso =
        (!d.solapes.is_empty()).then(|| div().pt(px(12.0)).child(Texto::cuerpo(format!("Hay solapamientos: {}.", d.solapes.join(", ")), argb(NARANJA))));
    div()
        .id("lateral-dia")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .pt(px(16.0))
        .px(px(18.0))
        .pb(px(18.0))
        .flex()
        .flex_col()
        .child(piezas::seccion("Tareas", tareas, tema))
        .child(div().h(px(18.0)).flex_none())
        .child(piezas::seccion("Eventos", lista_eventos, tema))
        .children(aviso)
        .child(div().h(px(18.0)).flex_none())
        .child(piezas::seccion("Próximos", lista_proximas, tema))
        .child(div().h(px(4.0)).flex_none())
        .child(boton_agenda(agenda, tema, cx))
}

/// «Ver agenda completa»: abre la agenda en el mes del día elegido.
fn boton_agenda(agenda: BotonAgenda, tema: &Tema, cx: &Context<PantallaCalendario>) -> gpui_kit::Stateful<Div> {
    let apagado = agenda == BotonAgenda::Apagado;
    let tinta = if apagado { con_alfa(tema.texto_fuerte, 0.38) } else { tema.texto_fuerte };
    boton::contorno("ver-agenda", tema)
        .w_full()
        .when(apagado, |b| b.border_color(con_alfa(tema.texto_fuerte, 0.12)).cursor_default())
        .child(boton::etiqueta("Ver agenda completa", tinta))
        .when(agenda == BotonAgenda::Abre, |b| {
            b.on_click(cx.listener(|p, _, _, cx| {
                p.modo = Modo::Agenda;
                p.mes = primero(p.elegido);
                cx.notify();
            }))
        })
}

/// `_CalendarStatCard`: 78 de alto con el número y su etiqueta.
fn cifra(valor: usize, etiqueta: &'static str, tema: &Tema) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .h(px(78.0))
        .px(px(8.0))
        .py(px(10.0))
        .bg(tema.panel)
        .rounded(px(16.0))
        .border_1()
        .border_color(tema.borde_panel)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(Texto::new(valor.to_string(), tema.texto_fuerte).tam(18.0).peso(700))
        .child(div().h(px(4.0)))
        .child(Texto::cuerpo(etiqueta, tema.texto_suave).una_linea())
}

/// `_CalendarTaskRow`.
fn fila_tarea(p: &PantallaCalendario, e: &Entrada, tema: &Tema, cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let (icono, color) = if e.completada { (i::CHECK_CIRCLE_ROUNDED, 0xFFA4_AE95) } else { (i::RADIO_BUTTON_UNCHECKED_ROUNDED, 0xFF7E_786E) };
    let tinta = if e.completada { tema.texto_suave } else { tema.texto_fuerte };
    let fila = div()
        .id(SharedString::from(format!("lateral-tarea-{}", e.id)))
        .pb(px(14.0))
        .flex()
        .items_start()
        .child(Icono::new(icono, argb(color)).tam(22.0))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(e.titulo.clone(), tinta).tam(16.0).tachado(e.completada)))
        .children(piezas::insignia_categoria(e, tema).map(|b| div().max_w(px(94.0)).flex().child(b)));
    piezas::arrastrable(e, fila, p, cx)
}

/// `_CalendarEventSideRow`.
fn fila_evento(p: &PantallaCalendario, e: &Entrada, tema: &Tema, cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let mut cabeza = div().flex().items_center().child(div().flex_1().min_w_0().child(Texto::cuerpo(e.titulo.clone(), tema.texto_fuerte)));
    if !e.todo_el_dia {
        cabeza = cabeza.child(Texto::new(e.hora(), tema.texto_fuerte).peso(500));
    }
    let textos =
        div().flex_1().min_w_0().flex().flex_col().child(cabeza).children(piezas::insignia_categoria(e, tema).map(|b| div().pt(px(8.0)).flex().child(b)));
    let fila = div()
        .id(SharedString::from(format!("lateral-evento-{}", e.id)))
        .pb(px(16.0))
        .flex()
        .items_start()
        .child(div().mt(px(7.0)).child(piezas::punto(10.0, e.punto)))
        .child(div().w(px(12.0)).flex_none())
        .child(textos);
    piezas::arrastrable(e, fila, p, cx)
}

/// Fila de «Próximos»: fecha, título y la categoría.
fn fila_proxima(e: &Entrada, tema: &Tema) -> Div {
    let dia = e.inicio.date();
    let fecha = format!("{} {} {}", formato::dia_corto(dia), dia.day(), formato::mes_largo(dia));
    div()
        .pb(px(18.0))
        .flex()
        .items_start()
        .child(div().mt(px(7.0)).child(piezas::punto(8.0, e.punto)))
        .child(div().w(px(10.0)).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::cuerpo(fecha, tema.texto_suave))
                .child(div().h(px(6.0)))
                .child(Texto::cuerpo(e.titulo.clone(), tema.texto_fuerte)),
        )
        .children(piezas::insignia_categoria(e, tema))
}

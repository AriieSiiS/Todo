//! Columna derecha de Hoy: semana activa, nota rápida y resumen.

use chrono::Duration;
use gpui_kit::{div, prelude::*, px, Context, SharedString};
use todo_aplicacion::formato;
use todo_dominio::enumerados::Seccion;
use todo_ui_kit::boton;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::superficie::{borde, superficie};
use todo_ui_kit::tema::{con_alfa, velo};
use todo_ui_kit::texto::Texto;

use super::{nota_rapida, PantallaHoy, Vista};

pub fn columna(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    div()
        .id("columna-derecha")
        .w(px(314.0))
        .h_full()
        .flex_none()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .child(semana(v, cx))
                .child(div().h(px(12.0)))
                .child(nota_rapida::panel(v, cx))
                .child(div().h(px(12.0)))
                .child(resumen(v)),
        )
}

/// Título de tarjeta (`headlineMedium` a 21 px) con su icono a la derecha.
fn titulo(texto: &'static str, icono: char, tam_icono: f32, v: &Vista) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .child(div().flex_1().child(Texto::titular(texto, v.tema.texto_fuerte).tam(21.0)))
        .child(Icono::new(icono, v.tema.acento).tam(tam_icono))
}

fn semana(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let dias = (0..7).map(|n| dia(v, v.hoy + Duration::days(n), cx));
    superficie(&v.tema)
        .p(px(18.0))
        .flex()
        .flex_col()
        .child(titulo("Semana activa", i::CALENDAR_MONTH_ROUNDED, 24.0, v))
        .child(div().h(px(8.0)))
        .children(dias)
        .child(div().h(px(2.0)))
        .child(div().flex().child(
            boton::contorno("ver-calendario", &v.tema)
                .child(boton::etiqueta("Ver calendario completo", v.tema.texto_fuerte))
                .on_click(cx.listener(|p, _, _, cx| p.cambiar(cx, |e| e.poner_seccion(Seccion::Calendario)))),
        ))
}

fn dia(v: &Vista, dia: chrono::NaiveDate, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let elegido = dia == v.pantalla.dia;
    let peso = if elegido { 700 } else { 500 };
    let cuenta = v.espacio.programadas_del_dia(dia);
    let fondo_cuenta = if elegido { con_alfa(v.tema.acento, 0.18) } else { v.tema.panel_alt };
    let (panel, tinta) = (v.tema.panel, v.tema.texto_fuerte);
    let fila = div()
        .id(SharedString::from(format!("dia-{dia}")))
        .relative()
        .flex()
        .items_center()
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(14.0))
        .cursor_pointer()
        .when(elegido, |d| d.bg(v.tema.panel_alt).child(borde(&v.tema, 14.0)))
        .when(!elegido, |d| d.hover(move |s| s.bg(velo(panel, tinta))))
        .on_click(cx.listener(move |p, _, _, cx| p.elegir_dia(dia, cx)))
        .child(div().flex_1().child(Texto::cuerpo(formato::etiqueta_dia(dia), v.tema.texto_fuerte).peso(peso)))
        .child(
            div()
                .px(px(10.0))
                .py(px(6.0))
                .rounded_full()
                .bg(fondo_cuenta)
                .child(Texto::cuerpo(cuenta.to_string(), v.tema.texto_fuerte).peso(peso)),
        );
    div().pb(px(6.0)).child(fila)
}

fn resumen(v: &Vista) -> impl IntoElement {
    let total = v.espacio.tareas_del_dia(v.pantalla.dia).len();
    let hechas = v.espacio.completadas_del_dia(v.pantalla.dia).len();
    let progreso = if total + hechas == 0 { 0.0 } else { hechas as f64 / (total + hechas) as f64 };
    let porcentaje = format!("{}%", (progreso * 100.0).round());
    superficie(&v.tema)
        .p(px(18.0))
        .flex()
        .flex_col()
        .child(titulo("Resumen rápido", i::INSIGHTS_OUTLINED, 20.0, v))
        .child(div().h(px(16.0)))
        .child(
            div()
                .flex()
                .gap(px(10.0))
                .child(dato(total.to_string(), "Tareas hoy", v))
                .child(dato(hechas.to_string(), "Completadas", v))
                .child(dato(porcentaje, "Progreso\ndel día", v)),
        )
}

/// Cifra grande con su etiqueta (`_ReferenceSummaryDatum`).
fn dato(valor: String, etiqueta: &'static str, v: &Vista) -> impl IntoElement {
    div()
        .flex_1()
        .h(px(72.0))
        .flex()
        .flex_col()
        .items_center()
        .child(div().h(px(36.0)).flex().items_center().child(Texto::titular(valor, v.tema.texto_fuerte).tam(31.0).alto(1.0)))
        .child(div().h(px(6.0)))
        .child(
            div()
                .h(px(30.0))
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .children(etiqueta.split('\n').map(|l| Texto::new(l, v.tema.texto_suave).tam(13.0).alto(1.12).centrado())),
        )
}

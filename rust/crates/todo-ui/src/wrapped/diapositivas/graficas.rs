//! Piezas dibujadas que comparten varios tipos: calendario del año, reloj
//! de 24 horas y fichas de dato (`_PintorCalendario`, `_PintorReloj`,
//! `_Ficha`).

use chrono::{Datelike, NaiveDate};
use gpui_kit::{canvas, div, fill, point, prelude::*, px, size, Bounds, Div, PathBuilder, Pixels, Point, Rgba, Window};
use todo_aplicacion::wrapped::textos::nombre_mes;
use todo_ui_kit::icono::Icono;

use super::piezas::encoger;
use crate::wrapped::lienzo::{blanco, color, tramo, Curva, Lienzo, BLANCO};

/// Doce meses en 3 × 4 con un cuadro por día; la racha, en dorado.
pub fn calendario(l: &Lienzo, dias: Vec<(NaiveDate, f64)>, anio: i32, racha: Option<(NaiveDate, NaiveDate)>, (ancho, alto): (f32, f32)) -> Div {
    let (ancho_mes, alto_mes) = (ancho / 3.0, alto / 4.0);
    let celda = ((ancho_mes - 10.0) / 7.0).min((alto_mes - 22.0) / 6.0);
    let maximo = dias.iter().map(|d| d.1).fold(1.0_f64, f64::max);
    let dias = std::rc::Rc::new(dias.into_iter().collect::<std::collections::HashMap<_, _>>());
    let meses = (0..12).map(|m| {
        let aparicion = l.tramo(0.2 + m as f32 * 0.035, 0.42 + m as f32 * 0.035);
        let (k, dias) = (l.k, dias.clone());
        let cuadros = canvas(
            |_, _, _| {},
            move |b: Bounds<Pixels>, _, window, _| {
                let Some(primero) = NaiveDate::from_ymd_opt(anio, m + 1, 1) else { return };
                let hueco = primero.weekday().num_days_from_monday();
                let mut dia = primero;
                while dia.month() == m + 1 {
                    let pos = dia.day0() + hueco;
                    let (x, y) = (f32::from(b.origin.x) + (pos % 7) as f32 * celda * k, f32::from(b.origin.y) + (pos / 7) as f32 * celda * k);
                    let s = dias.get(&dia).copied().unwrap_or(0.0);
                    let en_racha = racha.is_some_and(|(i, f)| dia >= i && dia <= f);
                    let c = color_dia(s / maximo, en_racha, aparicion);
                    let lado = (celda - 1.6) * k;
                    window
                        .paint_quad(fill(Bounds::new(point(px(x + 0.8 * k), px(y + 0.8 * k)), size(px(lado), px(lado))), c).corner_radii(px(celda * 0.28 * k)));
                    let Some(siguiente) = dia.succ_opt() else { break };
                    dia = siguiente;
                }
            },
        );
        div()
            .relative()
            .w(l.px(ancho_mes))
            .h(l.px(alto_mes))
            .child(l.etiqueta(&nombre_mes(m as usize)[..3], blanco(0.7 * aparicion)).tam(8.5 * l.k))
            .child(div().absolute().top(l.px(16.0)).left_0().right_0().bottom_0().child(cuadros.size_full()))
    });
    div().w(l.px(ancho)).h(l.px(alto)).flex().flex_wrap().children(meses)
}

/// Color de un día: apagado si no hay nada, dorado en la racha y, si no,
/// más blanco cuanto más cerca del máximo (`parte`).
fn color_dia(parte: f64, en_racha: bool, aparicion: f32) -> Rgba {
    if parte == 0.0 {
        blanco(0.08 * aparicion)
    } else if en_racha {
        Rgba { a: aparicion, ..mezcla(color(0xFFFF_E08A), BLANCO, 0.2) }
    } else {
        blanco((0.35 + 0.65 * parte.sqrt() as f32) * aparicion)
    }
}

fn mezcla(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: 1.0 }
}

/// Reloj de 24 barras radiales con las horas 0, 6, 12 y 18.
pub fn reloj(l: &Lienzo, horas: [f64; 24], lado: f32) -> Div {
    let (k, t) = (l.k, l.t);
    let maximo = horas.iter().copied().fold(1.0_f64, f64::max);
    let radio = lado / 2.0;
    let interior = radio * 0.38;
    let giro = tramo(t, 0.0, 0.5, Curva::SalidaCubica);
    let dibujo = canvas(
        |_, _, _| {},
        move |b: Bounds<Pixels>, _, window, _| {
            let centro = (f32::from(b.center().x), f32::from(b.center().y));
            let r_int = (interior - 6.0) * k;
            window.paint_quad(
                fill(Bounds::new(point(px(centro.0 - r_int), px(centro.1 - r_int)), size(px(2.0 * r_int), px(2.0 * r_int))), blanco(0.07 * giro))
                    .corner_radii(px(r_int)),
            );
            for (h, valor) in horas.iter().enumerate() {
                let angulo = -std::f32::consts::FRAC_PI_2 + h as f32 / 24.0 * std::f32::consts::TAU;
                let valor = (valor / maximo) as f32;
                let crece = tramo(t, 0.12 + h as f32 * 0.012, 0.45 + h as f32 * 0.012, Curva::SalidaAtras);
                let largo = 6.0 + (radio - interior - 18.0) * valor * crece;
                let alfa = (if valor == 0.0 { 0.15 } else { 0.45 + 0.55 * valor }) * giro;
                if let Some(camino) = capsula(centro, angulo, (interior * k, (interior + largo) * k), 4.5 * k) {
                    window.paint_path(camino, blanco(alfa));
                }
            }
        },
    );
    let etiquetas = [0, 6, 12, 18].into_iter().map(|h| {
        let angulo = -std::f32::consts::FRAC_PI_2 + h as f32 / 24.0 * std::f32::consts::TAU;
        let (x, y) = (radio + angulo.cos() * (radio - 6.0), radio + angulo.sin() * (radio - 6.0));
        div()
            .absolute()
            .left(l.px(x - 10.0))
            .top(l.px(y - 7.0))
            .w(l.px(20.0))
            .flex()
            .justify_center()
            .child(l.texto(h.to_string(), 10.0).peso(800).color(blanco(0.6 * giro)))
    });
    div().relative().size(l.px(lado)).child(dibujo.size_full()).children(etiquetas)
}

/// Barra de extremos redondeados de `r0` a `r1` a lo largo de `angulo`.
fn capsula(centro: (f32, f32), angulo: f32, (r0, r1): (f32, f32), medio: f32) -> Option<gpui_kit::Path> {
    let p = |r: f32, a: f32, d: f32| -> Point<Pixels> { point(px(centro.0 + angulo.cos() * r + a.cos() * d), px(centro.1 + angulo.sin() * r + a.sin() * d)) };
    let mut trazo = PathBuilder::fill();
    const PASOS: usize = 8;
    for n in 0..=PASOS {
        let a = angulo + std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * n as f32 / PASOS as f32;
        let punto = p(r0, a, medio);
        if n == 0 {
            trazo.move_to(punto);
        } else {
            trazo.line_to(punto);
        }
    }
    for n in 0..=PASOS {
        let a = angulo - std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * n as f32 / PASOS as f32;
        trazo.line_to(p(r1, a, medio));
    }
    trazo.close();
    trazo.build().ok()
}

/// `_Ficha`: icono, valor grande y explicación en una caja.
pub fn ficha(l: &Lienzo, (valor, texto, icono): (&str, &str, char), (ancho, alto): (f32, f32), window: &mut Window) -> Div {
    div()
        .w(l.px(ancho))
        .h(l.px(alto))
        .p(l.px(14.0))
        .rounded(l.px(18.0))
        .bg(blanco(0.1))
        .border_1()
        .border_color(blanco(0.14))
        .flex()
        .flex_col()
        .justify_between()
        .child(Icono::new(icono, blanco(0.7)).tam(20.0 * l.k))
        .child(encoger(l.titular(valor.to_owned(), 30.0), (ancho - 28.0) * l.k, 30.0 * l.k, window))
        .child(l.texto(texto.to_owned(), 11.5).alto(1.15).color(blanco(0.7)).max_lineas(2))
}

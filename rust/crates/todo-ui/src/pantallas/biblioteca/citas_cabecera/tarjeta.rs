//! La tarjeta de una cita (`_LibraryQuoteCard`) y la lista de tarjetas.

use chrono::{Datelike, Local};
use gpui_kit::{div, prelude::*, px, Context, Div, Stateful};
use todo_aplicacion::biblioteca::citas::Cita;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{fuentes, Tema};

use super::super::ficha_citas;
use super::super::ficha_ui::superficie;
use super::por_libro::autor;
use super::{cuerpo_grande, CitasCabecera};
use crate::pantallas::biblioteca::PantallaBiblioteca;

/// Las tarjetas en una lista desplazable; en «Por libro», por página o por fecha.
pub(super) fn tarjetas(citas: &[(&ElementoBiblioteca, Cita)], c: &CitasCabecera, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let mut citas: Vec<_> = citas.iter().collect();
    if c.por_libro && c.por_fecha {
        citas.sort_by_key(|(_, cita)| std::cmp::Reverse(cita.fecha));
    }
    let tarjetas = citas.into_iter().map(|(e, cita)| tarjeta(e, cita, !c.por_libro, tema, cx));
    div().id("lista-citas").size_full().overflow_y_scroll().track_scroll(&c.desplazamiento).pr(px(6.0)).flex().flex_col().gap(px(12.0)).children(tarjetas)
}

fn tarjeta(e: &ElementoBiblioteca, c: &Cita, mostrar_libro: bool, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let nota = ficha_citas::nota_formateada(c, tema).map(|nota| div().pt(px(12.0)).child(nota));
    let acciones = ficha_citas::acciones(&e.id, c, tema, cx);
    let cita = cuerpo_grande(c.texto.clone(), tema.m3_sobre_menu).tramos(ficha_citas::tramos(&c.formato_texto, 0));
    let contenido = if mostrar_libro {
        let titulo = Texto::new(e.titulo.clone(), tema.m3_primario).familia(fuentes::SANS).tam(14.0).peso(700).alto(20.0 / 14.0).espaciado(0.1);
        let libro = div().flex_1().min_w_0().flex().flex_col().child(titulo).children(autor(e, tema));
        div().flex().flex_col().gap(px(10.0)).child(div().flex().items_start().child(libro).child(acciones)).child(cita)
    } else {
        div().flex().items_start().gap(px(8.0)).child(div().flex_1().min_w_0().child(cita)).child(acciones)
    };
    div()
        .relative()
        .flex_none()
        .w_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .rounded(px(10.0))
        .bg(superficie(tema))
        .child(borde_de_color(con_alfa(tema.m3_divisor, 0.55), 10.0))
        .child(contenido)
        .children(nota)
        .children(pie(c, tema))
}

/// Página y capítulo a la izquierda y, si KOReader la guardó, la fecha a la derecha.
fn pie(c: &Cita, tema: &Tema) -> Option<Div> {
    let mut sitio: Vec<String> = Vec::new();
    if !c.pagina.is_empty() {
        sitio.push(format!("{} {}", c.etiqueta_pagina, c.pagina));
    }
    if !c.capitulo.is_empty() {
        sitio.push(c.capitulo.clone());
    }
    let fecha = c.fecha.map(|fecha| {
        let local = fecha.with_timezone(&Local);
        let mes = super::super::graficas::MESES[local.month0() as usize].to_lowercase();
        Texto::pequeno(format!("{} {} {}", local.day(), mes, local.year()), tema.m3_variante)
    });
    (!sitio.is_empty() || fecha.is_some()).then(|| {
        div()
            .pt(px(10.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(div().flex_1().min_w_0().children((!sitio.is_empty()).then(|| Texto::pequeno(sitio.join(" · "), tema.m3_variante))))
            .children(fecha)
    })
}

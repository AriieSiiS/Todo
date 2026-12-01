//! Piezas de las pestañas Montaje y Pintura: la lista de pasos
//! (`_MiniStepList`), la navegación (`_MiniStepNav`) y el número
//! (`_MiniNumero`).

use gpui_kit::{div, prelude::*, px, relative, AnyElement, Context, Div, SharedString};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::superficie;
use todo_ui_kit::tema::{con_alfa, velo};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::Ficha;
use crate::pantallas::miniaturas::comun::{BLANCO, ORO, TINTA_ORO, VERDE};

/// De qué lista son los pasos.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tipo {
    Montaje,
    Pintura,
}

impl Ficha {
    pub(super) fn elegir_paso(&mut self, tipo: Tipo, indice: usize, cx: &mut Context<Self>) {
        match tipo {
            Tipo::Montaje => self.paso_montaje = indice,
            Tipo::Pintura => self.paso_pintura = indice,
        }
        cx.notify();
    }

    pub(super) fn alternar_hecho(&mut self, tipo: Tipo, indice: usize, cx: &mut Context<Self>) {
        let caja = self.caja.clone();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match tipo {
                Tipo::Montaje => e.alternar_montaje(&caja, indice),
                Tipo::Pintura => e.alternar_paso(&caja, indice),
            })
        });
    }

    /// «Hecho y siguiente»: marca el paso si no lo estaba y pasa al siguiente.
    fn hecho_y_siguiente(&mut self, Posicion { tipo, indice, total, hecho }: Posicion, cx: &mut Context<Self>) {
        if !hecho {
            self.alternar_hecho(tipo, indice, cx);
        }
        if indice + 1 < total {
            self.elegir_paso(tipo, indice + 1, cx);
        }
    }
}

/// El paso que se ve en su lista: de qué tipo es, cuál, cuántos hay y si está hecho.
#[derive(Clone, Copy)]
pub(super) struct Posicion {
    pub tipo: Tipo,
    pub indice: usize,
    pub total: usize,
    pub hecho: bool,
}

/// Un paso de la lista.
pub(super) struct Paso {
    pub titulo: String,
    pub subtitulo: String,
    pub hecho: bool,
    pub inicio: Option<AnyElement>,
}

/// `_MiniStepList`: cuántos hay hechos con su barra y la lista.
pub(super) fn lista(tipo: Tipo, pasos: Vec<Paso>, elegido: usize, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let total = pasos.len();
    let hechos = pasos.iter().filter(|p| p.hecho).count();
    let parte = if total == 0 { 0.0 } else { hechos as f32 / total as f32 };
    let barra = div().h(px(6.0)).w_full().rounded_full().bg(tema.panel_alt).child(div().h_full().w(relative(parte)).rounded_full().bg(VERDE));
    let resumen = div()
        .px(px(8.0))
        .flex()
        .flex_col()
        .child(Texto::new(format!("{hechos} de {total} hechos"), tema.texto_fuerte).peso(700).una_linea())
        .child(div().h(px(8.0)))
        .child(barra);
    let filas = pasos.into_iter().enumerate().map(|(n, paso)| fila((tipo, n), paso, n == elegido, tema, cx));
    let id = if tipo == Tipo::Montaje { "lista-montaje" } else { "lista-pintura" };
    superficie(tema)
        .size_full()
        .pt(px(14.0))
        .px(px(10.0))
        .pb(px(10.0))
        .flex()
        .flex_col()
        .child(resumen)
        .child(div().h(px(10.0)).flex_none())
        .child(div().id(id).flex_1().min_h_0().overflow_y_scroll().children(filas))
}

fn fila((tipo, n): (Tipo, usize), paso: Paso, activo: bool, tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let fondo = if activo { con_alfa(tema.acento, 0.14) } else { con_alfa(tema.acento, 0.0) };
    let tinta = tema.texto_fuerte;
    let titulo_color = if paso.hecho { tema.texto_suave } else { tema.texto_fuerte };
    let mut textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(format!("{}. {}", n + 1, paso.titulo), titulo_color).peso(if activo { 800 } else { 600 }).max_lineas(2).tachado(paso.hecho));
    if !paso.subtitulo.is_empty() {
        textos = textos.child(Texto::new(paso.subtitulo, tema.texto_suave).tam(12.0));
    }
    let marcar = marcar((tipo, n), paso.hecho, tema, cx);
    let contenido = div()
        .px(px(8.0))
        .py(px(7.0))
        .flex()
        .items_center()
        .when_some(paso.inicio, |d, inicio| d.child(inicio).child(div().w(px(10.0)).flex_none()))
        .child(textos)
        .child(marcar);
    div().pb(px(4.0)).child(
        div()
            .id(SharedString::from(format!("paso-{}-{n}", tipo as u8)))
            .rounded(px(14.0))
            .bg(fondo)
            .cursor_pointer()
            .hover(move |s| s.bg(velo(fondo, tinta)))
            .child(contenido)
            .on_click(cx.listener(move |f, _, _, cx| f.elegir_paso(tipo, n, cx))),
    )
}

/// Círculo para marcar el paso como hecho o pendiente.
fn marcar((tipo, n): (Tipo, usize), hecho: bool, tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let (icono, color) = if hecho { (i::CHECK_CIRCLE_ROUNDED, VERDE) } else { (i::RADIO_BUTTON_UNCHECKED_ROUNDED, tema.texto_suave) };
    div()
        .id(SharedString::from(format!("marcar-{}-{n}", tipo as u8)))
        .size(px(32.0))
        .flex_none()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(con_alfa(color, 0.08)))
        .child(Icono::new(icono, color))
        .on_click(cx.listener(move |f, _, _, cx| {
            cx.stop_propagation();
            f.alternar_hecho(tipo, n, cx);
        }))
}

/// `_MiniStepNav`: «Anterior», «Desmarcar» y «Hecho y siguiente». En un
/// hueco estrecho (menos de 470) los dos primeros son solo iconos.
pub(super) fn navegacion(pos: Posicion, estrecho: bool, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let Posicion { tipo, indice, total, hecho } = pos;
    let base = tipo as u8;
    let anterior = anterior(pos, estrecho, tema, cx);
    let mut fila = div().flex().items_center().child(anterior).child(div().flex_1());
    if hecho {
        fila = fila.child(desmarcar(pos, estrecho, tema, cx));
    }
    let ultimo = indice + 1 == total;
    let (icono, texto) = if hecho {
        (i::ARROW_FORWARD_ROUNDED, "Siguiente")
    } else if ultimo {
        (i::CHECK_ROUNDED, "Hecho")
    } else {
        (i::CHECK_ROUNDED, "Hecho y siguiente")
    };
    let apagado = hecho && ultimo;
    let principal = boton::relleno_con_icono(format!("hecho-{base}"), icono, texto, tema)
        .when(apagado, |d| d.opacity(0.38))
        .when(!apagado, |d| d.on_click(cx.listener(move |f, _, _, cx| f.hecho_y_siguiente(pos, cx))));
    fila.child(div().w(px(8.0))).child(principal)
}

/// «Anterior» (solo el icono si es estrecho), apagado en el primer paso.
fn anterior(Posicion { tipo, indice, .. }: Posicion, estrecho: bool, tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let hay_anterior = indice > 0;
    let base = tipo as u8;
    let anterior = if estrecho {
        div()
            .id(SharedString::from(format!("anterior-{base}")))
            .relative()
            .size(px(40.0))
            .flex_none()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .child(todo_ui_kit::superficie::borde_de_color(tema.borde_panel, 20.0))
            .child(Icono::new(i::ARROW_BACK_ROUNDED, tema.texto_fuerte).tam(18.0))
    } else {
        boton::contorno(format!("anterior-{base}"), tema)
            .child(Icono::new(i::ARROW_BACK_ROUNDED, tema.texto_fuerte).tam(18.0))
            .child(div().w(px(8.0)))
            .child(boton::etiqueta("Anterior", tema.texto_fuerte))
    };
    anterior
        .when(!hay_anterior, |d| d.opacity(0.38))
        .when(hay_anterior, |d| d.cursor_pointer().on_click(cx.listener(move |f, _, _, cx| f.elegir_paso(tipo, indice - 1, cx))))
}

/// «Desmarcar» (solo el icono si es estrecho).
fn desmarcar(Posicion { tipo, indice, .. }: Posicion, estrecho: bool, tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let base = tipo as u8;
    let desmarcar = if estrecho {
        let color = tema.m3_variante;
        div()
            .id(SharedString::from(format!("desmarcar-{base}")))
            .size(px(40.0))
            .flex_none()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(con_alfa(color, 0.08)))
            .child(Icono::new(i::UNDO_ROUNDED, color).tam(18.0))
    } else {
        boton::texto_con_icono(format!("desmarcar-{base}"), i::UNDO_ROUNDED, "Desmarcar", tema)
    };
    desmarcar.on_click(cx.listener(move |f, _, _, cx| f.alternar_hecho(tipo, indice, cx)))
}

/// `_MiniNumero`: círculo de 44, verde con una marca si está hecho y, si no,
/// de oro con el número.
pub(super) fn numero(n: usize, hecho: bool) -> Div {
    let circulo = div().size(px(44.0)).flex_none().rounded_full().flex().items_center().justify_center();
    if hecho {
        circulo.bg(VERDE).child(Icono::new(i::CHECK_ROUNDED, BLANCO).tam(22.0))
    } else {
        circulo.bg(ORO).child(Texto::new(n.to_string(), TINTA_ORO).tam(44.0 * 0.38).peso(900).una_linea())
    }
}

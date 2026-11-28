//! Diálogo «Secciones y pestañas» (`_showVisibilityPreferences`): qué
//! secciones se ven y, desplegando cada sección, qué pestañas.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Window};
use todo_aplicacion::ajustes::PESTANAS;
use todo_dominio::enumerados::Seccion;
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::PantallaAjustes;

/// `Icons.expand_less` (la flecha girada de `ExpansionTile` abierto).
const EXPAND_LESS: char = '\u{e245}';
use crate::shell::barra_lateral::destino;

/// `CheckboxListTile`: título de 16 y la casilla al final (48 de alto).
fn fila(id: String, titulo: String, marcada: bool, activa: bool, tema: &Tema) -> (Div, gpui_kit::Stateful<Div>) {
    let color = if activa { tema.texto_fuerte } else { tema.texto_suave };
    let fila = div().h(px(48.0)).px(px(16.0)).flex().items_center().child(div().flex_1().min_w_0().child(Texto::new(titulo, color).tam(16.0).una_linea()));
    let casilla = casilla(id, marcada, None, tema);
    (fila, if activa { casilla } else { casilla.opacity(0.38).cursor_default() })
}

fn secciones(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> Vec<Div> {
    let espacio = &p.datos.read(cx).espacio;
    let lista: Vec<(Seccion, bool)> = espacio.secciones_ocultables().into_iter().map(|s| (s, espacio.seccion_visible(s))).collect();
    lista
        .into_iter()
        .map(|(seccion, visible)| {
            let (f, c) = fila(format!("visible-{}", seccion.texto()), destino(seccion).1.to_owned(), visible, true, tema);
            f.child(c.on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.poner_seccion_visible(seccion, !visible)))))
        })
        .collect()
}

/// `ExpansionTile` con las pestañas de una sección.
fn pestanas(p: &PantallaAjustes, seccion: Seccion, lista: &'static [(&'static str, &'static str)], tema: &Tema, cx: &mut Context<PantallaAjustes>) -> Div {
    let abierta = p.pestanas_abiertas.contains(&seccion);
    let titulo = format!("Pestañas de {}", destino(seccion).1);
    let flecha = Icono::new(if abierta { EXPAND_LESS } else { i::EXPAND_MORE }, if abierta { tema.m3_primario } else { tema.m3_variante });
    let velo = tema.velo_raton();
    let cabecera = div()
        .id(format!("pestanas-{}", seccion.texto()))
        .h(px(48.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |s| s.bg(velo))
        .on_click(cx.listener(move |p, _, _, cx| {
            if !p.pestanas_abiertas.remove(&seccion) {
                p.pestanas_abiertas.insert(seccion);
            }
            cx.notify();
        }))
        .child(div().flex_1().min_w_0().child(Texto::new(titulo, if abierta { tema.m3_primario } else { tema.texto_fuerte }).tam(16.0).una_linea()))
        .child(flecha);
    let mut bloque = div().flex().flex_col().child(cabecera);
    if abierta {
        let visibles = p.datos.read(cx).espacio.pestanas_visibles(seccion);
        for (id, nombre) in lista {
            let marcada = visibles.contains(id);
            let activa = !(marcada && visibles.len() == 1);
            let (f, c) = fila(format!("pestana-{}-{id}", seccion.texto()), (*nombre).to_owned(), marcada, activa, tema);
            let c = if activa { c.on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.poner_pestana_visible(seccion, id, !marcada)))) } else { c };
            bloque = bloque.child(f.child(c));
        }
    }
    bloque
}

pub fn dialogo(p: &PantallaAjustes, tema: &Tema, _: &mut Window, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let intro = dialogo::texto("Las secciones de tareas y Ajustes están siempre disponibles. Cada sección conservará al menos una pestaña.", tema);
    let mut lista =
        div().id("lista-secciones").w(px(700.0)).h(px(600.0)).overflow_y_scroll().flex().flex_col().child(intro).child(div().h(px(12.0)).flex_none());
    lista = lista.children(secciones(p, tema, cx));
    lista = lista.child(div().h(px(24.0)).flex_none().flex().items_center().child(div().w_full().h(px(1.0)).bg(tema.m3_divisor)));
    for (seccion, lista_pestanas) in PESTANAS {
        lista = lista.child(pestanas(p, seccion, lista_pestanas, tema, cx));
    }
    let cerrar = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
        let _ = cerrar.update(cx, |p, cx| {
            p.secciones = false;
            cx.notify();
        });
    };
    let boton_cerrar = boton::texto("cerrar-secciones", "Cerrar", tema).on_click(cx.listener(|p, _, _, cx| {
        p.secciones = false;
        cx.notify();
    }));
    Dialogo::new("Secciones y pestañas", lista, cerrar).sin_ancho_maximo().accion(boton_cerrar).into_any_element()
}

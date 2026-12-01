//! Piezas de los formularios de Gastos: listas desplegables
//! (`DropdownButtonFormField`), filas con interruptor (`SwitchListTile`) y
//! el texto de error bajo un campo.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Stateful, Window};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{marco, Tema};

/// Prioridad de los editores; sus menús van encima.
pub(super) const PRIORIDAD_EDITOR: usize = 14;

/// Campo de la lista con su valor; el que llama le pone el clic.
pub(super) fn campo_lista(id: impl Into<gpui_kit::SharedString>, valor: String, medida: &Medida, tema: &Tema) -> Stateful<Div> {
    desplegable::campo(id, &Opcion::texto(valor), None, medida, tema)
}

/// La lista con su etiqueta flotante encima.
pub(super) fn con_etiqueta(campo: Stateful<Div>, etiqueta: &'static str, tema: &Tema) -> Div {
    div().relative().w_full().child(campo).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}

/// Menú de una lista (sus opciones y la elegida): al elegir llama a
/// `elegir` con la posición.
pub(super) fn menu_lista<E: 'static>(
    (opciones, elegida): (Vec<String>, usize),
    medida: &Medida,
    cx: &Context<E>,
    elegir: impl Fn(&mut E, usize) + 'static,
    cerrar: impl Fn(&mut E) + 'static,
) -> AnyElement {
    let yo = cx.weak_entity();
    let cerrar = Rc::new(cerrar);
    let al_elegir = {
        let (yo, cerrar) = (yo.clone(), cerrar.clone());
        Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                elegir(e, n);
                cerrar(e);
                cx.notify();
            });
        })
    };
    let al_cerrar = Rc::new(move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| {
            cerrar(e);
            cx.notify();
        });
    });
    let opciones = opciones.into_iter().map(Opcion::texto).collect();
    desplegable::Menu::new(opciones, elegida, medida.limites(), al_elegir, al_cerrar).prioridad(PRIORIDAD_EDITOR + 2).into_any_element()
}

/// `SwitchListTile` sin márgenes: el texto y el interruptor a la derecha.
pub(super) fn fila_interruptor(id: &'static str, texto: &'static str, encendido: bool, tema: &Tema) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(56.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(div().flex_1().child(Texto::new(texto, tema.texto_fuerte).tam(16.0)))
        .child(interruptor(format!("{id}-interruptor"), encendido, tema))
}

/// Texto de error bajo el campo (`errorText`): 12 px a 16 del borde.
pub(super) fn con_error(campo: impl IntoElement, error: Option<&'static str>, tema: &Tema) -> Div {
    let texto = error.map(|t| div().pt(px(4.0)).px(px(16.0)).child(Texto::new(t, tema.peligro).tam(12.0)));
    div().flex().flex_col().child(campo).children(texto)
}

pub(super) fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

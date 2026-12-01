//! Imágenes de Recetas y de los menús (`_RecipeImage`, `_WeeklyMenuImage`
//! y `_MissingRecipeImage`), y la insignia negra de encima.
//!
//! Las imágenes de Flutter se leen de `Documents\Todo\recipes` sin tocarlas;
//! las nuevas van a `Documents\Todo-rust\recipes`.

use gpui_kit::{div, prelude::*, px, AnyElement, Div, ObjectFit, SharedString};
use todo_almacen::recetas::SECCION;
use todo_almacen::rutas::archivo_de;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use crate::pantallas::ropa::imagen::en_hueco;

/// Recortada para llenar el hueco sobre `panelAlt`, o «Imagen pendiente».
pub fn cubierta(relativa: &str, tema: &Tema) -> Div {
    div().size_full().bg(tema.panel_alt).child(dibujo(relativa, ObjectFit::Cover, pendiente, *tema))
}

/// Entera (`BoxFit.contain`), para la vista previa del editor.
pub fn contenida(relativa: &str, tema: &Tema) -> AnyElement {
    dibujo(relativa, ObjectFit::Contain, pendiente, *tema)
}

/// Miniatura de las filas de un menú: la reserva es el plato de 25.
pub fn miniatura(relativa: &str, tema: &Tema) -> Div {
    div().size_full().bg(tema.panel_alt).child(dibujo(relativa, ObjectFit::Cover, plato, *tema))
}

fn dibujo(relativa: &str, ajuste: ObjectFit, reserva: fn(&Tema) -> Div, tema: Tema) -> AnyElement {
    let Some(ruta) = archivo_de(SECCION, relativa) else { return reserva(&tema).into_any_element() };
    en_hueco(nitida(ruta).object_fit(ajuste).with_fallback(move || reserva(&tema).into_any_element()).into_element()).into_any_element()
}

fn plato(tema: &Tema) -> Div {
    div().size_full().flex().items_center().justify_center().child(Icono::new(i::RESTAURANT_MENU_ROUNDED, tema.texto_suave).tam(25.0))
}

/// `_MissingRecipeImage`: el plato de 52 y «Imagen pendiente».
pub fn pendiente(tema: &Tema) -> Div {
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::RESTAURANT_MENU_ROUNDED, tema.texto_suave).tam(52.0))
        .child(div().h(px(8.0)))
        .child(Texto::new("Imagen pendiente", tema.texto_suave).tam(12.0));
    div().size_full().flex().items_center().justify_center().child(columna)
}

/// `_RecipeImageBadge`: negro al 64 %, texto blanco de 11 en negrita.
pub fn insignia(texto: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .px(px(9.0))
        .py(px(5.0))
        .rounded_full()
        .bg(con_alfa(argb(0xFF00_0000), 0.64))
        .child(Texto::new(texto, argb(0xFFFF_FFFF)).tam(11.0).peso(700).una_linea())
}

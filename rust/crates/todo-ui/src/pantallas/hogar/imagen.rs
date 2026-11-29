//! Imágenes de Hogar: la ruta en disco y el dibujo con su reserva
//! (`_MissingHouseholdImage`).

use gpui_kit::{div, prelude::*, px, AnyElement, Div, ObjectFit};
use todo_almacen::rutas::archivo_de;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use crate::pantallas::ropa::imagen::en_hueco;

pub const SECCION: &str = "household";

/// Imagen entera (`BoxFit.contain`) o «Imagen pendiente».
pub fn contenida(relativa: &str, tema: &Tema) -> AnyElement {
    let Some(ruta) = archivo_de(SECCION, relativa) else {
        return pendiente(tema).into_any_element();
    };
    let reserva = *tema;
    en_hueco(nitida(ruta).object_fit(ObjectFit::Contain).with_fallback(move || pendiente(&reserva).into_any_element()).into_element()).into_any_element()
}

/// Si la imagen está en disco.
pub fn existe(relativa: &str) -> bool {
    archivo_de(SECCION, relativa).is_some()
}

/// La silla de 48 y «Imagen pendiente» centrados.
pub fn pendiente(tema: &Tema) -> Div {
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::CHAIR_OUTLINED, tema.texto_suave).tam(48.0))
        .child(div().h(px(8.0)))
        .child(Texto::new("Imagen pendiente", tema.texto_suave).tam(12.0));
    div().size_full().flex().items_center().justify_center().child(columna)
}

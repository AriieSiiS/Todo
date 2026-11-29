//! Imágenes de Ropa: la ruta en disco, el dibujo con su reserva y las
//! imágenes nuevas (elegidas o pegadas).

use gpui_kit::{div, prelude::*, px, AnyElement, Div, ObjectFit};
use todo_almacen::rutas::imagen_ropa;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

/// Imagen entera (`BoxFit.contain`) o el aviso de que no está.
pub fn contenida(relativa: &str, tema: &Tema) -> AnyElement {
    let Some(ruta) = imagen_ropa(relativa) else {
        return no_disponible(tema).into_any_element();
    };
    let reserva = *tema;
    en_hueco(nitida(ruta).object_fit(ObjectFit::Contain).with_fallback(move || no_disponible(&reserva).into_any_element()).into_element()).into_any_element()
}

/// Una `img` con `size_full` en un hueco cuyo alto sale del flex se mide con
/// su proporción y se sale del hueco; colocada en absoluto ocupa justo el
/// hueco y `object_fit` funciona como en Flutter.
pub fn en_hueco<E: Styled + IntoElement>(imagen: E) -> Div {
    div().relative().size_full().child(imagen.absolute().top_0().left_0().size_full())
}

/// `_MissingWardrobeImage`: icono de 38 y el texto de 11 centrados.
pub fn no_disponible(tema: &Tema) -> impl IntoElement {
    let columna = div()
        .p(px(12.0))
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(todo_ui_kit::iconos::IMAGE_NOT_SUPPORTED_OUTLINED, tema.m3_icono).tam(38.0))
        .child(div().h(px(8.0)))
        .child(Texto::new("Imagen no disponible en este dispositivo", tema.texto_fuerte).tam(11.0).centrado());
    div().size_full().flex().items_center().justify_center().child(columna)
}

pub use crate::componentes::imagen_nueva::{del_portapapeles, elegir, Nueva};

//! Imágenes de Plantas: la ruta en disco y el dibujo con su reserva
//! (`_MissingPlantImage`).

use gpui_kit::{div, prelude::*, AnyElement, Div, ObjectFit};
use todo_almacen::rutas::archivo_de;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::iconos as i;

use super::SECCION;
use crate::pantallas::ropa::imagen::en_hueco;

/// Recortada para llenar el hueco (`BoxFit.cover`) o la reserva.
pub fn cubierta(relativa: &str) -> AnyElement {
    dibujo(relativa, ObjectFit::Cover)
}

/// Entera (`BoxFit.contain`) o la reserva.
pub fn contenida(relativa: &str) -> AnyElement {
    dibujo(relativa, ObjectFit::Contain)
}

fn dibujo(relativa: &str, ajuste: ObjectFit) -> AnyElement {
    let Some(ruta) = archivo_de(SECCION, relativa) else {
        return pendiente().into_any_element();
    };
    en_hueco(nitida(ruta).object_fit(ajuste).with_fallback(|| pendiente().into_any_element()).into_element()).into_any_element()
}

/// Fondo verde claro con la flor de 64 en el centro.
pub fn pendiente() -> Div {
    div()
        .size_full()
        .bg(argb(0xFFE8_EFE3))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(i::LOCAL_FLORIST_OUTLINED, argb(0xFF75_9071)).tam(64.0))
}

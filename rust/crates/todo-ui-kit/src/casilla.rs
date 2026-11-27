//! Casilla de verificación de Material 3 (`Checkbox`).

use gpui_kit::{div, prelude::*, px, Div, ElementId, Rgba, SharedString, Stateful};

use crate::icono::Icono;
use crate::iconos;
use crate::tema::{argb, con_alfa};
use crate::Tema;

/// Zona pulsable de 40 px con el cuadro de 18 px centrado.
pub fn casilla(id: impl Into<SharedString>, marcada: bool, activo: Option<Rgba>, tema: &Tema) -> Stateful<Div> {
    let relleno = activo.unwrap_or(tema.m3_primario);
    let cuadro = div().size(px(18.0)).rounded(px(2.0)).flex().items_center().justify_center();
    let cuadro = if marcada {
        // Material pinta la marca con `onPrimary` aunque cambie el relleno.
        let marca = if tema.oscuro { argb(0xFF1C_3703) } else { argb(0xFFFF_FFFF) };
        cuadro.bg(relleno).child(Icono::new(iconos::CHECK, marca).tam(16.0))
    } else {
        cuadro.border_2().border_color(tema.m3_variante)
    };
    div()
        .id(ElementId::Name(id.into()))
        .size(px(40.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|s| s.bg(con_alfa(tema.texto_fuerte, 0.08)))
        .child(cuadro)
}

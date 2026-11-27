//! Bordes de grosor fraccionario (1,4 px) como los pinta Flutter.
//!
//! GPUI deja el borde en píxeles enteros; Flutter pinta 1,4 como un píxel
//! lleno y otro, por dentro, al 40 %. Esto lo imita con dos anillos que no
//! ocupan sitio: se ponen encima de la caja, que debe reservar el grosor.

use gpui_kit::{div, prelude::*, px, Div, Rgba};

/// Anillo de `ancho` px con radio `radio`, colocado sobre toda la caja padre.
pub fn anillo(color: Rgba, ancho: f32, radio: f32) -> Div {
    let lleno = ancho.floor().max(1.0);
    let resto = (ancho - lleno).max(0.0);
    let base = div().absolute().top_0().left_0().size_full().rounded(px(radio)).border(px(lleno)).border_color(color);
    if resto < 0.05 {
        return base;
    }
    let tenue = Rgba { a: color.a * resto, ..color };
    // Los hijos absolutos se colocan desde dentro del borde del padre.
    let interior = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(px(radio - lleno))
        .border(px(1.0))
        .border_color(tenue);
    base.child(interior)
}

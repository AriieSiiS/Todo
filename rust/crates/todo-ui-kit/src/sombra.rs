//! Sombras de Material (`kElevationToShadow`), las mismas en todos los componentes.

use gpui_kit::{point, px, BoxShadow};

use crate::tema::{argb, hsla};

fn capa(alfa: u32, y: f32, difuminado: f32, extension: f32) -> BoxShadow {
    BoxShadow { color: hsla(argb(alfa << 24)), offset: point(px(0.0), px(y)), blur_radius: px(difuminado), spread_radius: px(extension), inset: false }
}

/// Elevación 6 (aviso, fila que se arrastra).
pub fn elevacion_6() -> Vec<BoxShadow> {
    vec![capa(0x33, 3.0, 5.0, -1.0), capa(0x24, 6.0, 10.0, 0.0), capa(0x1F, 1.0, 18.0, 0.0)]
}

/// Elevación 8 (menús).
pub fn elevacion_8() -> Vec<BoxShadow> {
    vec![capa(0x33, 5.0, 5.0, -3.0), capa(0x24, 8.0, 10.0, 1.0), capa(0x1F, 3.0, 14.0, 2.0)]
}

/// Elevación 1 (bolita de los deslizadores).
pub fn elevacion_1() -> Vec<BoxShadow> {
    vec![capa(0x33, 2.0, 1.0, -1.0), capa(0x24, 1.0, 1.0, 0.0), capa(0x1F, 1.0, 3.0, 0.0)]
}

/// Elevación 10 (apartado que se arrastra).
pub fn elevacion_10() -> Vec<BoxShadow> {
    vec![capa(0x33, 6.0, 6.0, -3.0), capa(0x24, 10.0, 14.0, 1.0), capa(0x1F, 4.0, 18.0, 3.0)]
}

/// Elevación 14 (portada que se arrastra).
pub fn elevacion_14() -> Vec<BoxShadow> {
    vec![capa(0x33, 7.0, 9.0, -4.0), capa(0x24, 14.0, 21.0, 2.0), capa(0x1F, 5.0, 26.0, 4.0)]
}

/// Sombras propias `(color ARGB, difuminado, desplazamiento vertical)`.
pub fn sombras(capas: &[(u32, f32, f32)]) -> Vec<BoxShadow> {
    capas
        .iter()
        .map(|&(color, difuminado, y)| BoxShadow {
            color: hsla(argb(color)),
            offset: point(px(0.0), px(y)),
            blur_radius: px(difuminado),
            spread_radius: px(0.0),
            inset: false,
        })
        .collect()
}

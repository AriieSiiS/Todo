//! Colores del tema (`TodoVisuals` y `buildTodoTheme` en Dart).

use gpui_kit::{App, Global, Hsla, Rgba};

/// Convierte un color de Flutter (`0xAARRGGBB`) al de GPUI.
pub const fn argb(valor: u32) -> Rgba {
    Rgba {
        r: ((valor >> 16) & 0xFF) as f32 / 255.0,
        g: ((valor >> 8) & 0xFF) as f32 / 255.0,
        b: (valor & 0xFF) as f32 / 255.0,
        a: ((valor >> 24) & 0xFF) as f32 / 255.0,
    }
}

/// Mismo color con otra opacidad (`withValues(alpha:)` en Flutter).
pub fn con_alfa(color: Rgba, alfa: f32) -> Rgba {
    Rgba { a: alfa, ..color }
}

/// Fondo con el velo de «ratón encima» de Flutter (la tinta al 8 %).
pub fn velo(fondo: Rgba, tinta: Rgba) -> Rgba {
    let a = 0.08;
    Rgba { r: fondo.r * (1.0 - a) + tinta.r * a, g: fondo.g * (1.0 - a) + tinta.g * a, b: fondo.b * (1.0 - a) + tinta.b * a, a: fondo.a }
}

/// Luminancia relativa (`Color.computeLuminance`).
fn luminancia(c: Rgba) -> f32 {
    let lineal = |v: f32| {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lineal(c.r) + 0.7152 * lineal(c.g) + 0.0722 * lineal(c.b)
}

/// `Color.lerp`: de `a` a `b` canal a canal (también la opacidad).
pub fn mezclar_lineal(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let paso = |x: f32, y: f32| x + (y - x) * t;
    Rgba { r: paso(a.r, b.r), g: paso(a.g, b.g), b: paso(a.b, b.b), a: paso(a.a, b.a) }
}

/// `Color.alphaBlend`: `arriba` sobre un fondo opaco.
pub fn mezclar(arriba: Rgba, fondo: Rgba) -> Rgba {
    let a = arriba.a;
    Rgba { r: arriba.r * a + fondo.r * (1.0 - a), g: arriba.g * a + fondo.g * (1.0 - a), b: arriba.b * a + fondo.b * (1.0 - a), a: 1.0 }
}

/// `foregroundFor`: la tinta preferida si contrasta 4,5:1 con el fondo
/// (puesto sobre el panel); si no, negro o blanco, el que más contraste.
pub fn tinta_legible(tema: &Tema, fondo: Rgba, preferida: Rgba) -> Rgba {
    let superficie = mezclar(fondo, tema.panel);
    let contraste = |texto: Rgba| {
        let a = luminancia(mezclar(texto, superficie)) + 0.05;
        let b = luminancia(superficie) + 0.05;
        if a > b {
            a / b
        } else {
            b / a
        }
    };
    if contraste(preferida) >= 4.5 {
        return preferida;
    }
    let (negro, blanco) = (argb(0xFF00_0000), argb(0xFFFF_FFFF));
    if contraste(negro) >= contraste(blanco) {
        negro
    } else {
        blanco
    }
}

pub fn hsla(color: Rgba) -> Hsla {
    color.into()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tema {
    pub oscuro: bool,
    /// Fondo del andamio (`bone`).
    pub hueso: Rgba,
    pub fondo_inicio: Rgba,
    pub fondo_fin: Rgba,
    pub superficie_pagina: Rgba,
    pub borde_pagina: Rgba,
    pub barra_lateral: Rgba,
    pub acento_barra: Rgba,
    /// Superficie de tarjetas y campos (`paper`).
    pub panel: Rgba,
    pub panel_alt: Rgba,
    pub borde_panel: Rgba,
    /// Texto principal (`ink`).
    pub texto_fuerte: Rgba,
    pub texto_suave: Rgba,
    /// Verde musgo (`moss`).
    pub acento: Rgba,
    /// Arcilla (`clay`).
    pub acento_alt: Rgba,
    pub exito: Rgba,
    pub peligro: Rgba,
    /// Colores que Material 3 genera a partir del musgo (`ColorScheme.fromSeed`):
    /// botones de texto, divisores, casillas e iconos por defecto.
    pub m3_primario: Rgba,
    /// `tertiary`: el tono +60° del musgo (gráficas del año anterior).
    pub m3_terciario: Rgba,
    pub m3_divisor: Rgba,
    pub m3_variante: Rgba,
    pub m3_icono: Rgba,
    /// Botones tonales (`secondaryContainer` y `onSecondaryContainer`).
    pub m3_tonal: Rgba,
    pub m3_sobre_tonal: Rgba,
    /// Fondo de menús emergentes (`surfaceContainer`) y su texto (`onSurface`).
    pub m3_menu: Rgba,
    pub m3_sobre_menu: Rgba,
    /// Fondo de diálogos (`surfaceContainerHigh`).
    pub m3_dialogo: Rgba,
    /// Texto de botones rellenos (`onPrimary`).
    pub m3_sobre_primario: Rgba,
    /// `inverseSurface`, `onInverseSurface` e `inversePrimary` (avisos).
    pub m3_inverso: Rgba,
    pub m3_sobre_inverso: Rgba,
    pub m3_primario_inverso: Rgba,
    /// `primaryContainer` y `onPrimaryContainer` (opción elegida de la prioridad).
    pub m3_contenedor_primario: Rgba,
    pub m3_sobre_contenedor_primario: Rgba,
    /// `surfaceContainerHighest` (fondo de interruptores y segmentos).
    pub m3_contenedor_maximo: Rgba,
    /// `outline` (borde y bolita del interruptor apagado).
    pub m3_contorno: Rgba,
}

impl Tema {
    /// `hoverColor` de `ThemeData`: blanco o negro al 4 %.
    pub fn velo_raton(&self) -> Rgba {
        con_alfa(if self.oscuro { argb(0xFFFF_FFFF) } else { argb(0xFF00_0000) }, 0.04)
    }

    pub fn oscuro() -> Self {
        Self {
            oscuro: true,
            hueso: argb(0xFF14_1916),
            fondo_inicio: argb(0xFF17_1E19),
            fondo_fin: argb(0xFF11_1613),
            superficie_pagina: argb(0xFF1B_221D),
            borde_pagina: argb(0xFF3A_4338),
            barra_lateral: argb(0xFF10_1612),
            acento_barra: argb(0xFF70_835D),
            panel: argb(0xFF20_2720),
            panel_alt: argb(0xFF2A_332B),
            borde_panel: argb(0xFF3A_4338),
            texto_fuerte: argb(0xFFF1_EDE4),
            texto_suave: argb(0xFFB4_B8AC),
            acento: argb(0xFFA2_BA89),
            acento_alt: argb(0xFFD4_9477),
            exito: argb(0xFF9B_C69A),
            peligro: argb(0xFFFF_B4A6),
            m3_primario: argb(0xFFAE_D18C),
            m3_terciario: argb(0xFFA0_CFCD),
            m3_divisor: argb(0xFF44_483E),
            m3_variante: argb(0xFFC4_C8BA),
            m3_icono: argb(0xFFFF_FFFF),
            m3_tonal: argb(0xFF3F_4A34),
            m3_sobre_tonal: argb(0xFFDA_E7C9),
            m3_menu: argb(0xFF1E_211A),
            m3_sobre_menu: argb(0xFFE2_E3D9),
            m3_dialogo: argb(0xFF28_2B24),
            m3_sobre_primario: argb(0xFF1C_3703),
            m3_inverso: argb(0xFFE2_E3D9),
            m3_sobre_inverso: argb(0xFF2F_312A),
            m3_primario_inverso: argb(0xFF48_672E),
            m3_contenedor_primario: argb(0xFF32_4E18),
            m3_sobre_contenedor_primario: argb(0xFFCA_EEA6),
            m3_contenedor_maximo: argb(0xFF33_362E),
            m3_contorno: argb(0xFF8E_9286),
        }
    }

    pub fn claro() -> Self {
        Self {
            oscuro: false,
            hueso: argb(0xFFF5_EEE3),
            fondo_inicio: argb(0xFFF6_F1E8),
            fondo_fin: argb(0xFFEC_E3D7),
            superficie_pagina: argb(0xC2FF_FFFF),
            borde_pagina: argb(0xFFE0_D3C2),
            barra_lateral: argb(0xFF1E_241F),
            acento_barra: argb(0xFF70_835D),
            panel: argb(0xFFFF_FCF8),
            panel_alt: argb(0xFFF0_E7DA),
            borde_panel: argb(0xFFE0_D3C2),
            texto_fuerte: argb(0xFF23_201B),
            texto_suave: argb(0xFF6E_6A63),
            acento: argb(0xFF6D_815A),
            acento_alt: argb(0xFFB4_6E54),
            exito: argb(0xFF5D_8A64),
            peligro: argb(0xFF9D_4436),
            m3_primario: argb(0xFF48_672E),
            m3_terciario: argb(0xFF38_6665),
            m3_divisor: argb(0xFFC4_C8BA),
            m3_variante: argb(0xFF44_483E),
            m3_icono: argb(0xDD00_0000),
            m3_tonal: argb(0xFFDA_E7C9),
            m3_sobre_tonal: argb(0xFF14_1E0C),
            m3_menu: argb(0xFFED_EFE4),
            m3_sobre_menu: argb(0xFF1A_1D16),
            m3_dialogo: argb(0xFFE7_E9DE),
            m3_sobre_primario: argb(0xFFFF_FFFF),
            m3_inverso: argb(0xFF2F_312A),
            m3_sobre_inverso: argb(0xFFF1_F1E7),
            m3_primario_inverso: argb(0xFFAE_D18C),
            m3_contenedor_primario: argb(0xFFC9_EEA7),
            m3_sobre_contenedor_primario: argb(0xFF31_4E19),
            m3_contenedor_maximo: argb(0xFFE2_E3D9),
            m3_contorno: argb(0xFF74_796D),
        }
    }

    pub fn segun(oscuro: bool) -> Self {
        if oscuro {
            Self::oscuro()
        } else {
            Self::claro()
        }
    }

    /// Texto secundario de `bodySmall`: tinta al 66 %.
    pub fn texto_pequeno(&self) -> Rgba {
        con_alfa(self.texto_fuerte, 0.66)
    }

    pub fn actual(cx: &App) -> Self {
        cx.try_global::<Tema>().copied().unwrap_or_else(Tema::oscuro)
    }
}

impl Global for Tema {}

/// Colores fijos de la barra lateral (iguales en ambos temas).
pub mod barra {
    use super::argb;
    use gpui_kit::Rgba;

    pub const TITULO: Rgba = argb(0xFFF5_E9D8);
    pub const LEMA: Rgba = argb(0xFFB9_C1B6);
    pub const ICONO: Rgba = argb(0xFFC6_CEBD);
    pub const ETIQUETA: Rgba = argb(0xFFF1_EADC);
    pub const BLANCO: Rgba = argb(0xFFFF_FFFF);
}

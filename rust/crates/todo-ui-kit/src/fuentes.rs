//! Fuentes incluidas en el ejecutable (las mismas que descarga la app Flutter).

use std::borrow::Cow;

use std::sync::Arc;

use gpui_kit::{font, App, Font, FontFeatures, TextRenderingMode};

pub const SANS: &str = "Plus Jakarta Sans";
/// Familia «de base» (no es un archivo). Flutter pinta los `TextStyle`
/// sueltos con la familia regular del tema; si piden 600 o más, no carga la
/// negrita: engorda el trazo del regular y deja sus avances. `texto` la
/// resuelve así: mide con el regular y, si hace falta, engorda al pintar.
pub const SANS_BASE: &str = "Plus Jakarta Sans Base";
pub const SERIF_TITULAR: &str = "Cormorant Garamond";
pub const FRAUNCES: &str = "Fraunces";
pub const BRICOLAGE: &str = "Bricolage Grotesque";
pub const ICONOS: &str = "Material Icons";
pub const ICONOS_MDI: &str = "Material Design Icons";

macro_rules! fuente {
    ($archivo:literal) => {
        Cow::Borrowed(include_bytes!(concat!("../assets/fuentes/", $archivo)).as_slice())
    };
}

/// Fuente de `familia` con el interletraje activado: DirectWrite lo pierde
/// en cuanto se le pasan rasgos propios, y Flutter siempre lo aplica.
pub fn fuente(familia: &'static str) -> Font {
    let mut f = font(familia);
    f.features = FontFeatures(Arc::new(vec![("kern".into(), 1)]));
    f
}

/// Nombre con que DirectWrite agrupa las familias con eje óptico o de
/// estilo en su tabla STAT («Bricolage Grotesque 14pt», «Fraunces
/// NonWonky»): con el nombre tipográfico no las encuentra y pinta Segoe UI.
pub fn familia_real(familia: &'static str) -> &'static str {
    match familia {
        BRICOLAGE => "Bricolage Grotesque 14pt",
        FRAUNCES => "Fraunces NonWonky",
        otra => otra,
    }
}

/// Registra todas las fuentes y pinta el texto en escala de grises, como
/// Flutter. Devuelve el error como texto si alguna falla.
pub fn cargar(cx: &mut App) -> Result<(), String> {
    cx.set_text_rendering_mode(TextRenderingMode::Grayscale);
    let fuentes = vec![
        fuente!("PlusJakartaSans_regular.ttf"),
        fuente!("PlusJakartaSans_500.ttf"),
        fuente!("PlusJakartaSans_600.ttf"),
        fuente!("PlusJakartaSans_700.ttf"),
        fuente!("PlusJakartaSans_800.ttf"),
        fuente!("CormorantGaramond_700.ttf"),
        fuente!("Fraunces_500.ttf"),
        fuente!("Fraunces_500italic.ttf"),
        fuente!("Fraunces_600.ttf"),
        fuente!("BricolageGrotesque_600.ttf"),
        fuente!("BricolageGrotesque_800.ttf"),
        fuente!("BarlowCondensed_regular.ttf"),
        fuente!("BarlowCondensed_700.ttf"),
        fuente!("BebasNeue_regular.ttf"),
        fuente!("MaterialIcons-Regular.otf"),
        fuente!("MaterialDesignIcons.ttf"),
    ];
    cx.text_system().add_fonts(fuentes).map_err(|e| e.to_string())
}

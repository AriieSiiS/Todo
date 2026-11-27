//! Fuentes incluidas en el ejecutable (las mismas que descarga la app Flutter).

use std::borrow::Cow;

use gpui_kit::App;

pub const SANS: &str = "Plus Jakarta Sans";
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

/// Registra todas las fuentes. Devuelve el error como texto si alguna falla.
pub fn cargar(cx: &App) -> Result<(), String> {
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

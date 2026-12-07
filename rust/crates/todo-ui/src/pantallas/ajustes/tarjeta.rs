//! Tarjetas plegables de Ajustes (`_SettingsSectionCard`,
//! `_SettingsAsideCard` y `_SettingsPanelCard`) y las filas que llevan.

use gpui_kit::{div, point, prelude::*, px, AnyElement, BoxShadow, Context, Div, SharedString, Stateful};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde;
use todo_ui_kit::tema::{argb, hsla};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::PantallaAjustes;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tarjeta {
    Dia,
    Avisos,
    Kindle,
    Google,
    Steam,
    Copias,
    Ropa,
    MarcosBiblioteca,
    Secciones,
    Categorias,
    Completadas,
    Estado,
    Consejos,
}

impl Tarjeta {
    pub const IZQUIERDA: [Tarjeta; 6] = [Self::Dia, Self::Avisos, Self::Kindle, Self::Google, Self::Steam, Self::Copias];
    pub const DERECHA: [Tarjeta; 7] = [Self::Ropa, Self::MarcosBiblioteca, Self::Secciones, Self::Categorias, Self::Completadas, Self::Estado, Self::Consejos];
    pub const UNA_COLUMNA: [Tarjeta; 13] = [
        Self::Dia,
        Self::Avisos,
        Self::Kindle,
        Self::Google,
        Self::Steam,
        Self::Ropa,
        Self::MarcosBiblioteca,
        Self::Secciones,
        Self::Categorias,
        Self::Completadas,
        Self::Copias,
        Self::Estado,
        Self::Consejos,
    ];

    fn icono(self) -> char {
        match self {
            Self::Dia => i::SCHEDULE_ROUNDED,
            Self::Avisos => i::NOTIFICATIONS_ACTIVE_OUTLINED,
            Self::Kindle => i::MENU_BOOK_ROUNDED,
            Self::Google => i::EVENT_REPEAT_ROUNDED,
            Self::Steam => i::SPORTS_ESPORTS_OUTLINED,
            Self::Copias => i::BACKUP_OUTLINED,
            Self::Ropa => i::CHECKROOM_OUTLINED,
            Self::MarcosBiblioteca => i::LOCAL_LIBRARY_ROUNDED,
            Self::Secciones => i::VISIBILITY_OUTLINED,
            Self::Categorias => i::CATEGORY_OUTLINED,
            Self::Completadas => i::DONE_ALL_ROUNDED,
            Self::Estado => i::SHIELD_OUTLINED,
            Self::Consejos => i::TIPS_AND_UPDATES_OUTLINED,
        }
    }

    fn titulo(self) -> &'static str {
        match self {
            Self::Dia => "Regla del día",
            Self::Avisos => "Notificaciones",
            Self::Kindle => "Conexión Kindle",
            Self::Google => "Google Calendar",
            Self::Steam => "Steam",
            Self::Copias => "Copias de seguridad",
            Self::Ropa => "Ropa",
            Self::MarcosBiblioteca => "Marcos de Biblioteca",
            Self::Secciones => "Secciones y pestañas",
            Self::Categorias => "Categorías",
            Self::Completadas => "Completadas",
            Self::Estado => "Estado del sistema",
            Self::Consejos => "Consejos y atajos",
        }
    }

    /// Las de la columna de la derecha que llevan una línea bajo el título.
    fn con_linea(self) -> bool {
        matches!(self, Self::Estado | Self::Consejos)
    }

    fn id(self) -> SharedString {
        format!("ajustes-{self:?}").into()
    }
}

/// `_SettingsPanelCard`: panel, radio 26, borde que no ocupa sitio y sombra suave.
fn panel(tema: &Tema) -> Div {
    div()
        .relative()
        .w_full()
        .flex_none()
        .bg(tema.panel)
        .rounded(px(26.0))
        .shadow(vec![BoxShadow {
            color: hsla(argb(0x0A00_0000)),
            offset: point(px(0.0), px(4.0)),
            blur_radius: px(12.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .child(borde(tema, 26.0))
}

/// Cabecera pulsable: icono en su cuadro, título de 18 y la flecha.
fn cabecera(t: Tarjeta, abierta: bool, tema: &Tema, cx: &Context<PantallaAjustes>) -> Stateful<Div> {
    let cuadro = div()
        .size(px(38.0))
        .flex_none()
        .rounded(px(12.0))
        .bg(tema.panel_alt)
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(t.icono(), tema.acento).tam(20.0));
    let flecha = Icono::new(if abierta { i::EXPAND_MORE_ROUNDED } else { i::CHEVRON_RIGHT_ROUNDED }, argb(0xFF8D_8377));
    let velo = tema.velo_raton();
    div()
        .id(t.id())
        .h(px(44.0))
        .flex()
        .items_center()
        .rounded(px(14.0))
        .cursor_pointer()
        .hover(move |s| s.bg(velo))
        .on_click(cx.listener(move |p, _, _, cx| p.alternar(t, cx)))
        .child(cuadro)
        .child(div().w(px(12.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(t.titulo(), tema.texto_fuerte).tam(18.0).peso(700).una_linea()))
        .child(flecha)
}

pub fn tarjeta(t: Tarjeta, contenido: Option<AnyElement>, tema: &Tema, cx: &Context<PantallaAjustes>) -> Div {
    let abierta = contenido.is_some();
    let abajo = match (abierta, t.con_linea()) {
        (false, _) => 14.0,
        (true, true) => 18.0,
        (true, false) => 20.0,
    };
    let mut columna = div().flex().flex_col().pt(px(14.0)).px(px(20.0)).pb(px(abajo)).child(cabecera(t, abierta, tema, cx));
    if let Some(contenido) = contenido {
        columna = if t.con_linea() {
            columna.child(div().h(px(12.0))).child(div().h(px(1.0)).bg(argb(0xFFE7_D9C8))).child(div().h(px(14.0)))
        } else {
            columna.child(div().h(px(18.0)))
        };
        columna = columna.child(contenido);
    }
    panel(tema).child(columna)
}

/// Título de fila: 15 px, peso 600.
pub fn titulo_fila(texto: impl Into<SharedString>, tema: &Tema) -> Texto {
    Texto::new(texto, tema.texto_fuerte).tam(15.0).peso(600)
}

/// `_settingsToggleRow` y `_settingsActionRow`: título a la izquierda y lo
/// que se pida (el interruptor o los botones) a la derecha.
pub fn fila(titulo: impl Into<SharedString>, derecha: impl IntoElement, tema: &Tema) -> Div {
    div().flex().items_center().child(div().flex_1().min_w_0().child(titulo_fila(titulo, tema))).child(div().w(px(18.0))).child(derecha)
}

/// `Divider(height: 30)` (o el alto que se pida).
pub fn divisor(alto: f32, tema: &Tema) -> Div {
    div().h(px(alto)).flex_none().flex().items_center().child(div().w_full().h(px(1.0)).bg(tema.m3_divisor))
}

/// `_SettingsStatusItem`: icono, título, subtítulo y el punto de estado.
pub fn estado(icono: char, titulo: &'static str, subtitulo: String, activo: bool, tema: &Tema) -> Div {
    let punto = div().size(px(10.0)).flex_none().rounded_full().bg(if activo { argb(0xFF79_A14C) } else { argb(0xFFD2_C8B9) });
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(titulo, tema.texto_fuerte).peso(600))
        .child(div().h(px(2.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    recuadro(tema).items_center().child(Icono::new(icono, argb(0xFF5E_6B50))).child(div().w(px(12.0))).child(textos).child(punto)
}

/// `_SettingsHintRow`: icono y texto en un recuadro.
pub fn consejo(icono: char, texto: &'static str, tema: &Tema) -> Div {
    let texto = div().flex_1().min_w_0().child(Texto::new(texto, tema.texto_fuerte).alto(1.35));
    recuadro(tema).items_start().child(Icono::new(icono, argb(0xFF6E_7F5D))).child(div().w(px(12.0))).child(texto)
}

/// El borde de Flutter ocupa 1 px dentro del relleno de 12.
fn recuadro(tema: &Tema) -> Div {
    div().relative().mb(px(12.0)).p(px(13.0)).flex().bg(tema.panel).rounded(px(16.0)).child(borde(tema, 16.0))
}

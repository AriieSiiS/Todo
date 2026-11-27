//! Iconos de Material dibujados con la misma fuente que usa Flutter.

use gpui_kit::{div, prelude::*, px, App, Rgba, Window};

use crate::fuentes;
use crate::iconos as i;

/// Iconos que se leen de los datos (`iconCatalog` de `json_helpers.dart`).
const CATALOGO: [char; 33] = [
    i::LABEL_ROUNDED,
    i::FOLDER_OPEN_ROUNDED,
    i::BATHTUB_ROUNDED,
    i::HANDYMAN_ROUNDED,
    i::SELF_IMPROVEMENT_ROUNDED,
    i::REFRESH_ROUNDED,
    i::CALENDAR_MONTH_ROUNDED,
    i::KITCHEN_ROUNDED,
    i::SHOPPING_CART_ROUNDED,
    i::FITNESS_CENTER_ROUNDED,
    i::RESTAURANT_ROUNDED,
    i::CHECKROOM_ROUNDED,
    i::FAVORITE_ROUNDED,
    i::MENU_BOOK_ROUNDED,
    i::SPORTS_ESPORTS_ROUNDED,
    i::HOME_ROUNDED,
    i::REDEEM_ROUNDED,
    i::INVENTORY_2_ROUNDED,
    i::CREDIT_CARD_ROUNDED,
    i::PAYMENTS_ROUNDED,
    i::ACCOUNT_BALANCE_ROUNDED,
    i::ACCOUNT_BALANCE_WALLET_ROUNDED,
    i::PHONE_IPHONE_ROUNDED,
    i::RECEIPT_LONG_ROUNDED,
    i::WALLET_ROUNDED,
    i::NOTIFICATIONS_ACTIVE_ROUNDED,
    i::SPA_OUTLINED,
    i::FAVORITE_BORDER_ROUNDED,
    i::AUTO_AWESOME_OUTLINED,
    i::LOCAL_FLORIST_OUTLINED,
    i::WATER_DROP_OUTLINED,
    i::DARK_MODE_OUTLINED,
    i::SENTIMENT_SATISFIED_ALT_OUTLINED,
];

/// Icono que se elige en un editor (`IconData`): su código y su fuente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Simbolo {
    pub codigo: char,
    pub mdi: bool,
}

impl Simbolo {
    pub const fn material(codigo: char) -> Self {
        Self { codigo, mdi: false }
    }

    pub const fn mdi(codigo: char) -> Self {
        Self { codigo, mdi: true }
    }

    /// El icono que tiene un dato guardado, como lo lee `iconFromCodePoint`.
    pub fn guardado(codigo: u32, reserva: char) -> Self {
        Self::material(char::from_u32(codigo).filter(|c| CATALOGO.contains(c)).unwrap_or(reserva))
    }

    pub fn icono(self, color: Rgba) -> Icono {
        if self.mdi {
            Icono::mdi(self.codigo, color)
        } else {
            Icono::new(self.codigo, color)
        }
    }
}

#[derive(IntoElement, Clone, Copy)]
pub struct Icono {
    codigo: char,
    tam: f32,
    color: Rgba,
    familia: &'static str,
}

impl Icono {
    /// Icono de 24 px (tamaño por defecto de Flutter).
    pub fn new(codigo: char, color: Rgba) -> Self {
        Self { codigo, tam: 24.0, color, familia: fuentes::ICONOS }
    }

    /// Icono guardado como número (`iconCodePoint` de categorías y
    /// proyectos). Como `iconFromCodePoint` de Flutter, solo se reconocen los
    /// del catálogo; el resto se ve con el de reserva.
    pub fn guardado(codigo: u32, reserva: char, color: Rgba) -> Self {
        Simbolo::guardado(codigo, reserva).icono(color)
    }

    /// Icono de la fuente MaterialDesignIcons (`MdiIcons` en Flutter).
    pub fn mdi(codigo: char, color: Rgba) -> Self {
        Self { codigo, tam: 24.0, color, familia: fuentes::ICONOS_MDI }
    }

    pub fn tam(mut self, tam: f32) -> Self {
        self.tam = tam;
        self
    }
}

impl RenderOnce for Icono {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex_none()
            .size(px(self.tam))
            .flex()
            .items_center()
            .justify_center()
            .font_family(self.familia)
            .text_size(px(self.tam))
            .line_height(px(self.tam))
            .text_color(self.color)
            .child(self.codigo.to_string())
    }
}

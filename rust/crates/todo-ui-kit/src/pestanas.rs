//! Pestañas de sección (`_SectionTabBar`): texto de 15 a la izquierda,
//! 26 de separación y una raya musgo de 2 bajo la elegida.
//!
//! La barra mide 38: 36 de pestaña con el texto centrado y 2 de raya.

use gpui_kit::{div, prelude::*, px, Div, SharedString, Stateful};

use crate::tema::argb;
use crate::texto::Texto;
use crate::Tema;

const RAYA: u32 = 0xFF70_835D;

/// Una pestaña; quien la usa le pone el `on_click`.
pub fn pestana(id: impl Into<SharedString>, texto: impl Into<SharedString>, elegida: bool, tema: &Tema) -> Stateful<Div> {
    let (color, peso) = if elegida { (tema.acento, 700) } else { (tema.texto_suave, 500) };
    let raya = div().absolute().left_0().right_0().bottom_0().h(px(2.0)).when(elegida, |d| d.bg(argb(RAYA)));
    let etiqueta = div().relative().h(px(38.0)).pb(px(2.0)).flex().items_center().child(Texto::new(texto, color).peso(peso).una_linea()).child(raya);
    div().id(id.into()).flex_none().pr(px(26.0)).cursor_pointer().child(etiqueta)
}

/// Fila con las pestañas ya hechas.
pub fn barra(pestanas: impl IntoIterator<Item = Stateful<Div>>) -> Div {
    div().flex().flex_none().h(px(38.0)).children(pestanas)
}

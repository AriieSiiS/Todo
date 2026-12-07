//! Globo de ayuda al pasar el ratón (`Tooltip` de Flutter en escritorio):
//! gris oscuro al 90 % en el tema claro y blanco al 90 % en el oscuro, 8 × 4
//! de relleno, 24 de alto mínimo y texto de 12. El ancho se fija al del texto:
//! si no, el globo se maqueta al mínimo y pone una palabra por línea.

use gpui_kit::{div, prelude::*, px, AnyView, App, AppContext, Context, IntoElement, SharedString, Window};

use crate::tema::{argb, con_alfa};
use crate::texto::Texto;
use crate::Tema;

/// Más ancho que esto, el texto pasa a la línea siguiente.
const ANCHO_MAXIMO: f32 = 360.0;

pub struct Globo {
    texto: SharedString,
}

impl Render for Globo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let oscuro = Tema::actual(cx).oscuro;
        let (fondo, tinta) = if oscuro { (0xFFFF_FFFF, 0xFF00_0000) } else { (0xFF61_6161, 0xFFFF_FFFF) };
        let texto = Texto::new(self.texto.clone(), argb(tinta)).tam(12.0).alto(20.0 / 14.0);
        let ancho = texto.ancho(Some(ANCHO_MAXIMO), window).ceil();
        div()
            .flex_none()
            .w(px(ancho + 16.0))
            .min_h(px(24.0))
            .px(px(8.0))
            .py(px(4.0))
            .flex()
            .items_center()
            .rounded(px(4.0))
            .bg(con_alfa(argb(fondo), 0.9))
            .child(texto)
    }
}

/// Para `.tooltip(globo::de(texto))` en un elemento con id.
pub fn de(texto: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let texto = texto.into();
    move |_, cx| cx.new(|_| Globo { texto: texto.clone() }).into()
}

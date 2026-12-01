//! Enfoque (`focus_page.dart`): de momento solo la cabecera, como marcador
//! (decisión de Ale: el temporizador no se migra por ahora).

use gpui_kit::{div, prelude::*, px, App, Window};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{pagina, Tema};

#[derive(IntoElement)]
pub struct Enfoque;

impl RenderOnce for Enfoque {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let tema = Tema::actual(cx);
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(pagina::cabecera("Enfoque", div(), &tema))
            .child(div().h(px(14.0)).flex_none())
            .child(Texto::cuerpo("Esta sección está vacía por ahora.", tema.texto_suave))
    }
}

//! Imagen del editor (`_imagePreview`): la foto, «Añadir/Cambiar imagen»,
//! «Pegar imagen», «Quitar imagen» y Ctrl+V tras pulsar en la zona.

use gpui_kit::{div, prelude::*, px, Context, Div, KeyDownEvent, MouseButton, Stateful};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{EditorPrenda, Foto};
use crate::pantallas::ropa::imagen;
use crate::pantallas::ropa::rejilla::contorno_con_icono;

const ANCHO: f32 = 380.0;

pub(super) fn panel(e: &EditorPrenda, tema: &Tema, cx: &Context<EditorPrenda>) -> Stateful<Div> {
    let vista = match &e.foto {
        Foto::Nueva(nueva) => nueva.dibujar(tema),
        Foto::Guardada(ruta) if !e.quitar_imagen && !ruta.is_empty() => imagen::contenida(ruta, tema),
        Foto::Guardada(_) => imagen::no_disponible(tema).into_any_element(),
    };
    let texto_anadir = if matches!(e.foto, Foto::Nueva(_)) || !e.original.is_empty() { "Cambiar imagen" } else { "Añadir imagen" };
    let anadir =
        boton::relleno_con_icono("anadir-imagen", i::ADD_PHOTO_ALTERNATE_OUTLINED, texto_anadir, tema).on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx)));
    let pegar = contorno_con_icono("pegar-imagen", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema).on_click(cx.listener(|e, _, _, cx| e.pegar_imagen(cx)));
    let quitar = e
        .tiene_imagen()
        .then(|| contorno_con_icono("quitar-imagen", i::HIDE_IMAGE_OUTLINED, "Quitar imagen", tema).on_click(cx.listener(|e, _, _, cx| e.quitar_imagen(cx))));
    let botones = div().flex().flex_wrap().justify_center().gap_x(px(10.0)).gap_y(px(8.0)).child(anadir).child(pegar).children(quitar);
    let pista = Texto::pequeno("También puedes hacer clic aquí y pulsar Ctrl+V.", tema.texto_suave).centrado();
    div()
        .id("foto-prenda")
        .track_focus(&e.foco_foto)
        .w(px(ANCHO))
        .flex_none()
        .h_full()
        .bg(tema.panel_alt)
        .p(px(22.0))
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, cx.listener(|e, _, window, cx| window.focus(&e.foco_foto, cx)))
        .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key == "v" && ev.keystroke.modifiers.control {
                cx.stop_propagation();
                e.pegar_imagen(cx);
            }
        }))
        .child(div().flex_1().min_h_0().child(vista))
        .child(div().h(px(14.0)).flex_none())
        .child(botones)
        .child(div().h(px(9.0)).flex_none())
        .child(pista)
}

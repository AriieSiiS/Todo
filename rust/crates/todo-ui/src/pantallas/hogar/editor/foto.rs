//! Imagen del editor (`_imagePanel`): la vista previa, «Elegir imagen»,
//! «Pegar imagen» y Ctrl+V tras pulsar en la zona.

use gpui_kit::{div, prelude::*, px, Context, Div, KeyDownEvent, MouseButton, Stateful};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::EditorObjeto;
use crate::pantallas::hogar::imagen;

const ANCHO: f32 = 390.0;

pub(super) fn panel(e: &EditorObjeto, tema: &Tema, cx: &Context<EditorObjeto>) -> Stateful<Div> {
    let vista = match &e.nueva {
        Some(nueva) => nueva.dibujar(tema),
        None if e.editando() => imagen::contenida(&e.imagen, tema),
        None => imagen::pendiente(tema).into_any_element(),
    };
    let texto = match (&e.nombre_nueva, &e.nueva) {
        (Some(nombre), _) => nombre.clone(),
        (None, Some(_)) => "Cambiar imagen".to_owned(),
        (None, None) if !e.imagen.is_empty() => "Cambiar imagen".to_owned(),
        _ => "Elegir imagen".to_owned(),
    };
    let elegir = boton::contorno_con_icono("elegir-imagen-hogar", i::IMAGE_OUTLINED, texto, tema)
        .max_w(px(ANCHO - 44.0))
        .on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx)));
    let pegar =
        boton::contorno_con_icono("pegar-imagen-hogar", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema).on_click(cx.listener(|e, _, _, cx| e.pegar_imagen(cx)));
    let botones = div().flex().flex_wrap().justify_center().gap_x(px(10.0)).gap_y(px(8.0)).child(elegir).child(pegar);
    let pista = Texto::pequeno("También puedes hacer clic aquí y pulsar Ctrl+V.", tema.texto_suave).peso(400).centrado();
    div()
        .id("foto-hogar")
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
        .child(div().h(px(16.0)).flex_none())
        .child(botones)
        .child(div().h(px(9.0)).flex_none())
        .child(pista)
}

//! Lo que dibuja el editor: cabecera, imagen, formulario y pie.

use super::*;

impl Render for EditorPlanta {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let cuerpo = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(panel_imagen(self, &tema, cx))
            .child(div().w(px(1.0)).h_full().flex_none().bg(tema.borde_pagina))
            .child(formulario::formulario(self, &tema, window, cx));
        let contenido = div()
            .size_full()
            .bg(tema.panel)
            .flex()
            .flex_col()
            .child(cabecera(self, &tema, cx))
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(cuerpo)
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(pie(self, &tema, cx));
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        let hueco = Hueco::con_margen(ANCHO, ALTO, 28.0, (28.0, 22.0));
        div()
            .child(dialogo::libre("editor-planta", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(formulario::menu(self, cx))
            .children(self.selector.clone())
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// Título, subtítulo y la cruz de cerrar.
pub(super) fn cabecera(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> Div {
    let titulo = if e.editando { "Editar planta" } else { "Añadir planta" };
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titular(titulo, tema.texto_fuerte))
        .child(Texto::cuerpo("La ficha genera y mantiene sus tareas de cuidado automáticamente.", tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-editor-planta", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    div().flex_none().flex().items_center().pt(px(20.0)).pl(px(26.0)).pr(px(16.0)).pb(px(16.0)).child(textos).child(cerrar)
}

/// `_imagePanel`: la vista previa y «Elegir imagen» y «Pegar imagen»; Ctrl+V
/// pega tras pulsar en la zona.
pub(super) fn panel_imagen(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> Stateful<Div> {
    let vista = match &e.nueva {
        Some(nueva) => nueva.dibujar(tema),
        None if !e.imagen.is_empty() => imagen::contenida(&e.imagen),
        None => imagen::pendiente().into_any_element(),
    };
    let elegir =
        boton::contorno_icono_tinta("elegir-imagen-planta", i::IMAGE_OUTLINED, "Elegir imagen", tema).on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx)));
    let pegar = boton::contorno_icono_tinta("pegar-imagen-planta", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema)
        .on_click(cx.listener(|e, _, _, cx| e.pegar_imagen(cx)));
    let botones = div().flex().flex_wrap().justify_center().gap(px(8.0)).child(elegir).child(pegar);
    div()
        .id("imagen-planta")
        .track_focus(&e.foco_foto)
        .w(px(ANCHO_IMAGEN))
        .flex_none()
        .h_full()
        .bg(argb(0xFFE8_EFE3))
        .p(px(20.0))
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
}

/// «Cancelar» y «Guardar cambios» o «Añadir planta», a la derecha.
pub(super) fn pie(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> Div {
    let apagado = if e.guardando { 0.38 } else { 1.0 };
    let cancelar = boton::contorno("cancelar-planta", tema)
        .opacity(apagado)
        .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
        .on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let texto = if e.editando { "Guardar cambios" } else { "Añadir planta" };
    let guardar = boton::relleno_con_icono("guardar-planta", i::CHECK_ROUNDED, texto, tema).opacity(apagado).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
    div().flex_none().flex().items_center().justify_end().pt(px(12.0)).px(px(20.0)).pb(px(16.0)).child(cancelar).child(div().w(px(10.0))).child(guardar)
}

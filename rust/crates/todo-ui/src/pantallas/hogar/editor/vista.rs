//! El marco del editor: cabecera, cuerpo y pie.

use super::*;

impl Render for EditorObjeto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let cuerpo = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(foto::panel(self, &tema, cx))
            .child(div().w(px(1.0)).h_full().flex_none().bg(tema.borde_pagina))
            .child(formulario::formulario(self, &tema, window, cx));
        let contenido = div()
            .size_full()
            .bg(tema.panel)
            .rounded(px(28.0))
            .flex()
            .flex_col()
            .child(cabecera(self.editando(), &tema, cx))
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(cuerpo)
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(pie(self, &tema, cx));
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        div()
            .child(dialogo::libre("editor-hogar", (ANCHO, ALTO), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(formulario::menu(self, cx))
            .children(self.selector.as_ref().map(|(_, s)| s.clone()))
            .children(self.aviso.as_ref().map(|(t, _)| AvisoKit::new(t.clone())))
    }
}

/// Título, subtítulo y la cruz de cerrar.
pub(super) fn cabecera(editando: bool, tema: &Tema, cx: &Context<EditorObjeto>) -> impl IntoElement {
    let (titulo, subtitulo) = if editando {
        ("Editar artículo", "Actualiza la ficha, sus documentos y la información de compra.")
    } else {
        ("Añadir compra", "Crea una ficha completa para guardar todo lo importante.")
    };
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titular(titulo, tema.texto_fuerte))
        .child(div().h(px(5.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-editor-hogar", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    div().flex_none().flex().items_start().pt(px(22.0)).pl(px(26.0)).pr(px(18.0)).pb(px(18.0)).child(textos).child(cerrar)
}

/// Aviso de los documentos (al editar), «Cancelar» y guardar.
pub(super) fn pie(e: &EditorObjeto, tema: &Tema, cx: &Context<EditorObjeto>) -> impl IntoElement {
    let izquierda = if e.editando() {
        div().flex_1().min_w_0().child(Texto::new("Los documentos solo se sustituyen si eliges otro archivo.", tema.texto_suave).tam(12.0).max_lineas(2))
    } else {
        div().flex_1()
    };
    let apagado = if e.guardando { 0.38 } else { 1.0 };
    let cancelar = boton::contorno("cancelar-hogar", tema)
        .opacity(apagado)
        .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
        .on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let texto = if e.editando() { "Guardar cambios" } else { "Añadir" };
    let guardar = boton::relleno_con_icono("guardar-hogar", i::CHECK_ROUNDED, texto, tema).opacity(apagado).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
    div()
        .flex_none()
        .flex()
        .items_center()
        .pt(px(15.0))
        .px(px(22.0))
        .pb(px(17.0))
        .child(izquierda)
        .child(div().w(px(16.0)))
        .child(cancelar)
        .child(div().w(px(10.0)))
        .child(guardar)
}

//! Lo que dibuja el editor de recetas: cabecera, imagen, formulario y pie.

use super::*;

/// Título, subtítulo y la cruz.
pub(super) fn cabecera(e: &EditorReceta, tema: &Tema, cx: &Context<EditorReceta>) -> Div {
    let (titulo, subtitulo) = if e.receta.is_some() {
        ("Editar receta", "Actualiza la receta, sus tiempos y todos los pasos.")
    } else {
        ("Nueva receta", "Guarda ingredientes, preparación e imagen en una sola ficha.")
    };
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titular(titulo, tema.texto_fuerte))
        .child(div().h(px(5.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-editor-receta", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    div().flex_none().flex().items_start().pt(px(22.0)).pl(px(26.0)).pr(px(18.0)).pb(px(18.0)).child(textos).child(cerrar)
}

/// `_imagePanel`: la vista previa, «Elegir imagen» (o «Cambiar imagen») y
/// «Pegar imagen»; Ctrl+V pega tras pulsar en la zona.
pub(super) fn panel_imagen(e: &EditorReceta, tema: &Tema, cx: &Context<EditorReceta>) -> Stateful<Div> {
    let guardada = e.receta.as_ref().map(|r| r.imagen.clone()).unwrap_or_default();
    let vista: AnyElement = match &e.nueva {
        Some(nueva) => nueva.dibujar(tema),
        None if e.receta.is_some() => imagen::contenida(&guardada, tema),
        None => imagen::pendiente(tema).into_any_element(),
    };
    let texto = if e.nueva.is_some() || !guardada.is_empty() { "Cambiar imagen" } else { "Elegir imagen" };
    let elegir = boton::contorno_icono_tinta("elegir-imagen-receta", i::IMAGE_OUTLINED, texto, tema).on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx)));
    let pegar = boton::contorno_icono_tinta("pegar-imagen-receta", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema)
        .on_click(cx.listener(|e, _, _, cx| e.pegar_imagen(cx)));
    let botones = div().flex().flex_wrap().justify_center().gap(px(10.0)).child(elegir).child(pegar);
    let pista = Texto::pequeno("También puedes hacer clic aquí y pulsar Ctrl+V.", tema.texto_suave).peso(400).centrado();
    div()
        .id("imagen-receta")
        .track_focus(&e.foco_foto)
        .w(px(ANCHO_IMAGEN))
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
        .child(div().flex_1().min_h_0().flex().items_center().justify_center().child(vista))
        .child(div().h(px(16.0)).flex_none())
        .child(botones)
        .child(div().h(px(9.0)).flex_none())
        .child(pista)
}

/// `_form`: cuatro bloques con su título.
pub(super) fn formulario(e: &EditorReceta, tema: &Tema, window: &Window, cx: &Context<EditorReceta>) -> Stateful<Div> {
    let entrada = |c: C| marco::con_etiqueta(tema, &e.campos[c as usize], None, window, cx);
    let titulo = |t: &'static str| Texto::titulo_medio(t, tema.texto_fuerte);
    let hueco = |h: f32| div().h(px(h)).flex_none();
    let etiquetas = div()
        .child(entrada(C::Etiquetas))
        .child(div().pt(px(4.0)).px(px(16.0)).child(Texto::new("Separa varias etiquetas con comas", tema.m3_variante).tam(12.0)));
    div()
        .id("formulario-receta")
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(titulo("Información básica"))
        .child(hueco(14.0))
        .child(entrada(C::Titulo))
        .child(hueco(12.0))
        .child(pareja(categoria(e, tema, window, cx), entrada(C::Cocina)))
        .child(hueco(12.0))
        .child(entrada(C::Descripcion))
        .child(hueco(24.0))
        .child(titulo("Tiempo y raciones"))
        .child(hueco(14.0))
        .child(pareja(entrada(C::Raciones), entrada(C::Preparacion)))
        .child(hueco(12.0))
        .child(entrada(C::Coccion))
        .child(hueco(24.0))
        .child(titulo("Ingredientes y preparación"))
        .child(hueco(14.0))
        .child(entrada(C::Ingredientes))
        .child(hueco(12.0))
        .child(entrada(C::Pasos))
        .child(hueco(24.0))
        .child(titulo("Organización y origen"))
        .child(hueco(14.0))
        .child(etiquetas)
        .child(hueco(12.0))
        .child(entrada(C::Fuente))
}

/// `_pairedFields`: dos campos con 12 entre ellos.
pub(super) fn pareja(primero: impl IntoElement, segundo: impl IntoElement) -> Div {
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(primero))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(segundo))
}

/// Desplegable si se edita una receta de una categoría conocida; si no,
/// un campo de texto.
pub(super) fn categoria(e: &EditorReceta, tema: &Tema, window: &Window, cx: &Context<EditorReceta>) -> AnyElement {
    let Some(actual) = &e.categoria else {
        return marco::con_etiqueta(tema, &e.campos[C::Categoria as usize], None, window, cx).into_any_element();
    };
    let lista = desplegable::campo("categoria-receta", &Opcion::texto(actual.clone()), None, &e.medida_categoria, tema).on_click(cx.listener(|e, _, _, cx| {
        e.menu_categoria = true;
        cx.notify();
    }));
    div().relative().w_full().child(lista).child(marco::etiqueta_flotante("Categoría", tema.m3_variante, tema.panel, 17.0)).into_any_element()
}

pub(super) fn menu_categoria(e: &EditorReceta, cx: &Context<EditorReceta>) -> Option<AnyElement> {
    if !e.menu_categoria {
        return None;
    }
    let opciones = e.categorias.iter().map(|c| Opcion::texto(c.clone())).collect();
    let elegida = e.categoria.as_ref().and_then(|c| e.categorias.iter().position(|x| x == c)).unwrap_or(0);
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu_categoria = false;
                cx.notify();
            });
        })
    };
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| {
            if let Some(c) = e.categorias.get(n) {
                e.categoria = Some(c.clone());
            }
            e.menu_categoria = false;
            cx.notify();
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, e.medida_categoria.limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2).into_any_element())
}

/// «Cancelar» y «Guardar cambios» o «Crear receta» (apagado sin título).
pub(super) fn pie(e: &EditorReceta, tema: &Tema, cx: &Context<EditorReceta>) -> Div {
    let apagado = if e.guardando { 0.38 } else { 1.0 };
    let cancelar = boton::contorno("cancelar-receta", tema)
        .opacity(apagado)
        .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
        .on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let texto = if e.receta.is_some() { "Guardar cambios" } else { "Crear receta" };
    let sin_titulo = e.campos[C::Titulo as usize].read(cx).texto().trim().is_empty();
    let guardar = boton::relleno_con_icono("guardar-receta", i::CHECK_ROUNDED, texto, tema)
        .opacity(if sin_titulo { 0.38 } else { apagado })
        .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
    div().flex_none().flex().items_center().justify_end().pt(px(15.0)).px(px(22.0)).pb(px(17.0)).child(cancelar).child(div().w(px(10.0))).child(guardar)
}

//! Diálogo de un conjunto (`_showWardrobeOutfit`): el dibujo a la izquierda
//! y, a la derecha, sus prendas, «Registrar uso hoy», el render y borrar.

use std::rc::Rc;
use todo_ui_kit::imagen::nitida;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, ObjectFit, Window};
use todo_almacen::rutas::imagen_ropa;
use todo_dominio::ropa::{Conjunto, Prenda};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, iconos as i, Tema};

use super::dibujo;
use crate::pantallas::ropa::imagen::en_hueco;
use crate::pantallas::ropa::rejilla::contorno_con_icono;
use crate::pantallas::ropa::{Confirmar, PantallaRopa};

const ANCHO: f32 = 940.0;
const ALTO: f32 = 600.0;

pub(in crate::pantallas::ropa) fn dialogo(p: &PantallaRopa, id: &str, tema: &Tema, window: &Window, cx: &Context<PantallaRopa>) -> Option<AnyElement> {
    let espacio = &p.datos.read(cx).espacio;
    let c = espacio.estado.conjuntos.iter().find(|c| c.id == id)?;
    let ancho_dibujo = ANCHO * 3.0 / 5.0;
    let izquierda = div().w(px(ancho_dibujo)).h_full().flex_none().rounded_l(px(26.0)).overflow_hidden().child(dibujo(espacio, c, (ancho_dibujo, ALTO), tema));
    let prendas: Vec<&Prenda> = espacio.prendas_de(&c.prendas);
    let fila = div().size_full().flex().child(izquierda).child(lado(c, &prendas, tema, cx));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_conjunto(cx));
    });
    Some(dialogo::libre("ver-conjunto", (ANCHO, ALTO), fila, (cerrar, 10)).dibujar(window, cx))
}

fn lado(c: &Conjunto, prendas: &[&Prenda], tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let id = c.id.clone();
    let editar = boton::de_icono("editar-conjunto", i::EDIT_OUTLINED, tema.m3_variante).on_click(cx.listener(move |p, _, window, cx| {
        p.cerrar_conjunto(cx);
        p.abrir_editar_conjunto(&id, window, cx);
    }));
    let cerrar = boton::de_icono("cerrar-conjunto", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_conjunto(cx)));
    let titulo =
        div().flex().items_center().child(div().flex_1().child(Texto::titular_pequeno(c.nombre.clone(), tema.m3_sobre_menu))).child(editar).child(cerrar);
    let detalle = if c.ocasion.is_empty() { format!("{} prendas", prendas.len()) } else { format!("{} prendas · {}", prendas.len(), c.ocasion) };
    let lista =
        div().id("prendas-conjunto").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(px(8.0)).children(prendas.iter().map(|p| fila(p, tema)));
    div()
        .flex_1()
        .h_full()
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(titulo)
        .child(Texto::cuerpo(detalle, tema.texto_suave))
        .child(div().h(px(20.0)))
        .child(Texto::titulo_medio("Prendas del conjunto", tema.texto_fuerte))
        .child(div().h(px(10.0)))
        .child(lista)
        .child(div().h(px(14.0)))
        .child(acciones(c, tema, cx))
}

/// `_OutfitItemRow`: miniatura de 58, nombre y categoría.
fn fila(p: &Prenda, tema: &Tema) -> Div {
    let foto = match imagen_ropa(p.ruta_miniatura()) {
        Some(ruta) => en_hueco(nitida(ruta).object_fit(ObjectFit::Contain).into_element()).into_any_element(),
        None => div().size_full().flex().items_center().justify_center().child(Icono::new(i::CHECKROOM_OUTLINED, tema.m3_icono)).into_any_element(),
    };
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(p.nombre.clone(), tema.texto_fuerte).peso(700).una_linea())
        .child(Texto::new(p.categoria.clone(), tema.texto_suave).tam(12.0));
    div()
        .flex()
        .items_center()
        .p(px(8.0))
        .rounded(px(12.0))
        .bg(tema.panel)
        .child(div().size(px(58.0)).flex_none().child(foto))
        .child(div().w(px(10.0)))
        .child(textos)
}

/// Botón redondo para quitar el render.
fn quitar_render(c: &Conjunto, tema: &Tema, cx: &Context<PantallaRopa>) -> impl IntoElement {
    let id = c.id.clone();
    div()
        .id("quitar-render")
        .relative()
        .size(px(40.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(Icono::new(i::HIDE_IMAGE_OUTLINED, tema.m3_variante))
        .child(borde_de_color(tema.m3_contorno, 20.0))
        .on_click(cx.listener(move |p, _, _, cx| p.quitar_render(&id, cx)))
}

/// «Registrar uso hoy», los botones del render y «Eliminar conjunto».
fn acciones(c: &Conjunto, tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let id = c.id.clone();
    let usar =
        boton::relleno_con_icono("registrar-uso", i::EVENT_AVAILABLE_ROUNDED, "Registrar uso hoy", tema).w_full().on_click(cx.listener(move |p, _, _, cx| {
            let id = id.clone();
            p.cambiar(cx, |e| e.registrar_uso(&id));
            p.avisar("Uso registrado.", cx);
        }));
    let texto_render = if c.render.is_empty() { "Añadir render" } else { "Cambiar render" };
    let id = c.id.clone();
    let elegir = contorno_con_icono("elegir-render", i::ADD_PHOTO_ALTERNATE_OUTLINED, texto_render, tema)
        .on_click(cx.listener(move |p, _, _, cx| p.elegir_render(&id, cx)));
    let id = c.id.clone();
    let pegar =
        contorno_con_icono("pegar-render", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema).on_click(cx.listener(move |p, _, _, cx| p.pegar_render(&id, cx)));
    let quitar = (!c.render.is_empty()).then(|| quitar_render(c, tema, cx));
    let id = c.id.clone();
    let borrar = boton::texto_con_icono("eliminar-conjunto", i::DELETE_OUTLINE_ROUNDED, "Eliminar conjunto", tema).on_click(cx.listener(move |p, _, _, cx| {
        p.confirmar = Some(Confirmar::Conjunto(id.clone()));
        cx.notify();
    }));
    div()
        .flex()
        .flex_col()
        .items_start()
        .child(usar)
        .child(div().h(px(8.0)))
        .child(div().flex().flex_wrap().items_center().gap(px(8.0)).child(elegir).child(pegar).children(quitar))
        .child(div().h(px(8.0)))
        .child(borrar)
}

//! Tarjeta de una categoría en la rejilla (`_ReferenceCategoryGrid._buildCard`).
//!
//! Relleno 18/16/18/14 más el borde, que en un `Container` sí ocupa sitio
//! (1 px, o 1,4 de color musgo si está elegida). Radio 20.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, SharedString};
use todo_aplicacion::categorias::{descripcion_por_nombre, Cifras};
use todo_aplicacion::Espacio;
use todo_dominio::organizacion::Categoria;
use todo_ui_kit::borde::anillo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::PantallaCategorias;
use crate::componentes::rejilla;

pub fn tarjeta(espacio: &Espacio, c: &Categoria, elegida: bool, tema: &Tema, cx: &Context<PantallaCategorias>) -> AnyElement {
    let cifras = espacio.cifras_de_categoria(&c.id);
    let (borde, grosor) = if elegida { (tema.acento, 1.4) } else { (tema.borde_panel, 1.0) };
    let id = c.id.clone();
    let cabecera = cabecera(c, elegida, tema, cx);
    div()
        .id(SharedString::from(format!("categoria-{}", c.id)))
        .size_full()
        .relative()
        .pt(px(16.0 + grosor))
        .pb(px(14.0 + grosor))
        .px(px(18.0 + grosor))
        .bg(tema.panel)
        .rounded(px(20.0))
        .cursor_pointer()
        .flex()
        .flex_col()
        .on_click(cx.listener(move |p, _, _, cx| p.elegir(&id, cx)))
        .child(cabecera)
        .child(div().h(px(14.0)).flex_none())
        .child(divisor(tema))
        .child(div().h(px(10.0)).flex_none())
        .child(cifras_fila(cifras, tema))
        .child(anillo(borde, grosor, 20.0))
        .into_any_element()
}

/// Icono, nombre, descripción, marca de elegida y asa para arrastrar.
fn cabecera(c: &Categoria, elegida: bool, tema: &Tema, cx: &Context<PantallaCategorias>) -> gpui_kit::Div {
    let descripcion = if c.descripcion.is_empty() { descripcion_por_nombre(&c.nombre).to_owned() } else { c.descripcion.clone() };
    let asa = rejilla::asa(&c.id, div().p(px(4.0)).child(Icono::new(i::DRAG_INDICATOR_ROUNDED, tema.texto_suave).tam(18.0)), cx);
    div()
        .flex()
        .items_start()
        .child(icono(c, 42.0))
        .child(div().w(px(14.0)).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::new(SharedString::from(c.nombre.clone()), tema.texto_fuerte).tam(17.0).peso(700).max_lineas(2))
                .child(div().h(px(4.0)))
                .child(Texto::new(SharedString::from(descripcion), tema.texto_suave).alto(1.3).max_lineas(2)),
        )
        .when(elegida, |d| d.child(Icono::new(i::CHECK_CIRCLE_ROUNDED, argb(0xFF70_835D)).tam(22.0)))
        .child(div().w(px(6.0)).flex_none())
        .child(div().cursor(gpui_kit::CursorStyle::OpenHand).child(asa))
}

/// Caja del icono: color de la categoría al 18 % y radio 12.
pub fn icono(c: &Categoria, lado: f32) -> impl IntoElement {
    let color = argb(c.color);
    div().size(px(lado)).flex_none().rounded(px(12.0)).bg(con_alfa(color, 0.18)).flex().items_center().justify_center().child(Icono::guardado(
        c.icono,
        i::LABEL_ROUNDED,
        color,
    ))
}

fn cifras_fila(cifras: Cifras, tema: &Tema) -> impl IntoElement {
    let cifra = |valor: usize, texto: &'static str| {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .child(Texto::new(valor.to_string(), tema.texto_fuerte).tam(20.0).peso(600))
            .child(div().h(px(4.0)))
            .child(Texto::new(texto, tema.texto_suave).alto(1.15).una_linea())
    };
    div().flex().child(cifra(cifras.activas, "Tareas activas")).child(cifra(cifras.rutinas, "Rutinas")).child(cifra(cifras.completadas, "Completadas"))
}

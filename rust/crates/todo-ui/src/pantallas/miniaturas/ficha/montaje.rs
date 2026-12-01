//! Pestaña Montaje (`_MiniMontajeTab`): la lista de pasos con su imagen y,
//! a la derecha, el paso elegido con la imagen en grande.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, ObjectFit};
use todo_dominio::miniaturas::CajaMiniaturas;
use todo_ui_kit::superficie::superficie;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use super::pasos::{lista, navegacion, numero, Paso, Posicion, Tipo};
use super::Ficha;
use crate::pantallas::miniaturas::comun::{imagen, imagen_cubre, BLANCO};

/// Los pasos de montaje con su imagen pequeña.
fn pasos(caja: &CajaMiniaturas) -> Vec<Paso> {
    caja.montaje
        .iter()
        .map(|p| Paso {
            titulo: p.titulo.clone(),
            subtitulo: String::new(),
            hecho: p.hecho,
            inicio: Some(
                div()
                    .size(px(46.0))
                    .flex_none()
                    .rounded(px(10.0))
                    .overflow_hidden()
                    .bg(BLANCO)
                    .child(imagen_cubre(&p.imagen, (46.0, 46.0), (0.0, -1.0), 10.0))
                    .into_any_element(),
            ),
        })
        .collect()
}

/// Número, «Paso n de m», título y la ayuda de la imagen.
fn cabecera(caja: &CajaMiniaturas, indice: usize, tema: &Tema) -> Div {
    let paso = &caja.montaje[indice];
    div()
        .flex()
        .items_center()
        .child(numero(indice + 1, paso.hecho))
        .child(div().w(px(12.0)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::new(format!("Paso {} de {}", indice + 1, caja.montaje.len()), tema.texto_suave).tam(12.5))
                .child(Texto::titulo_grande(paso.titulo.clone(), tema.texto_fuerte).peso(800)),
        )
        .child(Texto::new("Pulsa la imagen para verla en grande", tema.texto_suave).tam(12.0).una_linea())
}

pub(super) fn vista(f: &Ficha, caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> AnyElement {
    if caja.montaje.is_empty() {
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Texto::new("Esta caja no tiene instrucciones de montaje.", tema.texto_suave))
            .into_any_element();
    }
    let indice = f.paso_montaje;
    let paso = &caja.montaje[indice];
    let pasos = pasos(caja);
    let cabecera = cabecera(caja, indice, tema);
    let foto = div()
        .id("imagen-montaje")
        .flex_1()
        .min_h_0()
        .rounded(px(18.0))
        .overflow_hidden()
        .bg(BLANCO)
        .child(imagen(&paso.imagen, ObjectFit::Contain))
        .on_click(cx.listener(move |f, _, window, cx| f.ver_montaje(indice, window, cx)));
    let mut tarjeta = superficie(tema).flex_1().min_w_0().p(px(18.0)).flex().flex_col().child(cabecera);
    if !paso.descripcion.is_empty() {
        tarjeta = tarjeta.child(div().h(px(10.0))).child(Texto::new(paso.descripcion.clone(), tema.texto_fuerte).alto(1.45));
    }
    let tarjeta = tarjeta.child(div().h(px(14.0))).child(foto).child(div().h(px(14.0))).child(navegacion(
        Posicion { tipo: Tipo::Montaje, indice, total: caja.montaje.len(), hecho: paso.hecho },
        false,
        tema,
        cx,
    ));
    div()
        .size_full()
        .flex()
        .child(div().w(px(300.0)).flex_none().child(lista(Tipo::Montaje, pasos, indice, tema, cx)))
        .child(div().w(px(18.0)).flex_none())
        .child(tarjeta)
        .into_any_element()
}

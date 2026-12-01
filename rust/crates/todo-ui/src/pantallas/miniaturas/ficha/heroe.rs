//! Cabecera de la ficha (`_MiniHero`): la foto con un velo oscuro a la
//! izquierda, los botones de cristal, el nombre y el avance de las figuras.

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, px, relative, Context, Div};
use todo_dominio::miniaturas::CajaMiniaturas;
use todo_ui_kit::fuentes;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::{EventoFicha, Ficha, Pestana};
use crate::pantallas::miniaturas::comun::{barra_figuras, boton_cristal, imagen_cubre, BLANCO, ESCENARIO_OSCURO};

const ALTO: f32 = 226.0;
const RADIO: f32 = 28.0;

pub(super) fn vista(f: &Ficha, caja: &CajaMiniaturas, cx: &mut Context<Ficha>) -> Div {
    let tema = Tema::actual(cx);
    let fondo = if caja.cabecera.is_empty() { caja.imagen_portada() } else { &caja.cabecera };
    let ancho = f32::from(f.heroe.limites().size.width);
    let foto = div().absolute().top_0().left_0().size_full().rounded(px(RADIO)).overflow_hidden().child(imagen_cubre(fondo, (ancho, ALTO), (0.2, -0.5), RADIO));
    div()
        .relative()
        .flex_none()
        .h(px(ALTO))
        .rounded(px(RADIO))
        .bg(ESCENARIO_OSCURO)
        .child(f.heroe.capa())
        .child(foto)
        .child(velo())
        .child(contenido(caja, &tema, cx))
}

/// Degradado de izquierda a derecha: F2 → CC (38 %) → 33 (72 %) → 00.
fn velo() -> Div {
    let tramo = |desde: u32, hasta: u32, parte: f32| {
        div().h_full().w(relative(parte)).flex_none().bg(linear_gradient(90.0, linear_color_stop(argb(desde), 0.0), linear_color_stop(argb(hasta), 1.0)))
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .child(tramo(0xF20E_0B09, 0xCC0E_0B09, 0.38).rounded_l(px(RADIO)))
        .child(tramo(0xCC0E_0B09, 0x330E_0B09, 0.34))
        .child(tramo(0x330E_0B09, 0x000E_0B09, 0.28).rounded_r(px(RADIO)))
}

/// Volver, Editar y Eliminar.
fn arriba(cx: &mut Context<Ficha>) -> Div {
    div()
        .flex()
        .items_center()
        .child(boton_cristal("mini-volver", i::ARROW_BACK_ROUNDED, "Miniaturas", false).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoFicha::Volver))))
        .child(div().flex_1())
        .child(boton_cristal("mini-editar", i::EDIT_ROUNDED, "Editar", false).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoFicha::Editar))))
        .child(div().w(px(8.0)))
        .child(boton_cristal("mini-eliminar", i::DELETE_OUTLINE_ROUNDED, "Eliminar", false).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoFicha::Eliminar))))
}

/// Figuras terminadas y los botones de Montaje y Pintura.
fn abajo(caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let avance = div()
        .w(px(320.0))
        .flex_none()
        .flex()
        .flex_col()
        .child(Texto::new(format!("{} de {} figuras terminadas", caja.terminadas(), caja.figuras.len()), BLANCO).peso(700).una_linea())
        .child(div().h(px(8.0)))
        .child(barra_figuras(caja, 8.0, tema));
    let mut abajo = div().flex().items_center().child(avance).child(div().w(px(22.0)));
    if !caja.montaje.is_empty() {
        let texto = format!("Montaje {}/{}", caja.montaje_hecho(), caja.montaje.len());
        abajo =
            abajo.child(boton_cristal("mini-ir-montaje", i::HANDYMAN_ROUNDED, texto, false).on_click(cx.listener(|f, _, _, cx| f.ir(Pestana::Montaje, cx))));
    }
    abajo = abajo.child(div().w(px(8.0)));
    if !caja.guia.is_empty() {
        let texto = if caja.guia_hecha() == 0 { "Empezar a pintar".to_owned() } else { format!("Pintura {}/{}", caja.guia_hecha(), caja.guia.len()) };
        abajo = abajo.child(boton_cristal("mini-ir-pintura", i::BRUSH_ROUNDED, texto, true).on_click(cx.listener(|f, _, _, cx| f.ir(Pestana::Pintura, cx))));
    }
    abajo
}

fn contenido(caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let arriba = arriba(cx);
    let subtitulo = [caja.faccion.as_str(), caja.juego.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    let nombre = Texto::new(caja.nombre.clone(), BLANCO).familia(fuentes::SERIF_TITULAR).tam(38.0).peso(700).alto(1.0).espaciado(0.0).una_linea();
    let abajo = abajo(caja, tema, cx);
    let mut columna = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .pt(px(16.0))
        .pl(px(18.0))
        .pr(px(22.0))
        .pb(px(18.0))
        .flex()
        .flex_col()
        .child(arriba)
        .child(div().flex_1())
        .child(nombre);
    if !subtitulo.is_empty() {
        columna = columna.child(div().h(px(6.0))).child(Texto::new(subtitulo, con_alfa(BLANCO, 0.75)).una_linea());
    }
    columna.child(div().h(px(14.0))).child(abajo)
}

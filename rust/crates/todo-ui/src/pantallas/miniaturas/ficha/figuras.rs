//! Pestaña Figuras (`_MiniFigurasTab` y `_MiniFiguraCard`): una tarjeta por
//! figura con las cinco etapas del proceso.

use gpui_kit::{canvas, div, point, prelude::*, px, AnyElement, Bounds, Context, Div, PathBuilder, Pixels, SharedString};
use todo_dominio::miniaturas::{CajaMiniaturas, EstadoMiniatura, Figura};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::acciones::MenuAbierto;
use super::Ficha;
use crate::pantallas::miniaturas::comun::{color_estado, icono_estado, BLANCO};

const ANCHO_MAXIMO: f32 = 520.0;
const ALTO: f32 = 168.0;
const HUECO: f32 = 14.0;

pub(super) fn vista(f: &Ficha, caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> AnyElement {
    let arriba = arriba(f, tema, cx);
    let ancho = f32::from(f.heroe.limites().size.width);
    let columnas = (((ancho + HUECO) / (ANCHO_MAXIMO + HUECO)).ceil() as usize).max(1);
    let filas = caja.figuras.chunks(columnas).enumerate().map(|(nf, fila)| {
        let tarjetas = fila
            .iter()
            .enumerate()
            .map(|(nc, figura)| div().flex_1().min_w_0().when(nc > 0, |d| d.ml(px(HUECO))).child(tarjeta(f, figura, nf * columnas + nc + 1, tema, cx)));
        let huecos = (fila.len()..columnas).map(|_| div().flex_1().ml(px(HUECO)));
        div().flex().flex_none().h(px(ALTO)).children(tarjetas).children(huecos)
    });
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(arriba)
        .child(div().h(px(12.0)).flex_none())
        .child(div().id("figuras").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(px(HUECO)).children(filas))
        .into_any_element()
}

/// Texto de ayuda, «Marcar todas» y «Añadir figura».
fn arriba(f: &Ficha, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let todas = div()
        .id("marcar-todas")
        .relative()
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(4.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(f.boton_todas.capa())
        .child(Icono::new(i::DONE_ALL_ROUNDED, tema.acento).tam(18.0))
        .child(div().w(px(6.0)))
        .child(Texto::new("Marcar todas", tema.texto_fuerte).una_linea())
        .on_click(cx.listener(|f, _, _, cx| f.abrir_menu(MenuAbierto::Todas, cx)));
    let anadir = boton::texto_con_icono("anadir-figura", i::ADD_ROUNDED, "Añadir figura", tema).on_click(cx.listener(|f, _, _, cx| f.anadir_figura(cx)));
    div()
        .flex()
        .items_center()
        .flex_none()
        .child(div().flex_1().min_w_0().child(Texto::new("Pulsa una etapa para mover cada figura por el proceso.", tema.texto_suave)))
        .child(todas)
        .child(div().w(px(6.0)))
        .child(anadir)
}

/// Escudo de 40 × 46 con las esquinas cortadas (4 arriba y 18 abajo).
fn escudo(color: gpui_kit::Rgba, numero: usize) -> Div {
    let forma = canvas(
        |_, _, _| {},
        move |b: Bounds<Pixels>, _, window, _| {
            let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
            let puntos = [(4.0, 0.0), (36.0, 0.0), (40.0, 4.0), (40.0, 28.0), (22.0, 46.0), (18.0, 46.0), (0.0, 28.0), (0.0, 4.0)];
            let mut camino = PathBuilder::fill();
            camino.add_polygon(&puntos.map(|(px_, py_)| point(px(x + px_), px(y + py_))), true);
            if let Ok(camino) = camino.build() {
                window.paint_path(camino, con_alfa(color, 0.16));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div()
        .relative()
        .w(px(40.0))
        .h(px(46.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(forma)
        .child(Texto::new(numero.to_string(), color).tam(17.0).peso(900).una_linea())
}

fn tarjeta(f: &Ficha, figura: &Figura, numero: usize, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let color = color_estado(figura.estado, tema);
    let medida = f.botones_figura.borrow_mut().entry(figura.id.clone()).or_default().clone();
    let id = figura.id.clone();
    let mas = div().relative().child(medida.capa()).child(
        boton::de_icono(SharedString::from(format!("mas-figura-{}", figura.id)), i::MORE_VERT_ROUNDED, tema.m3_variante)
            .on_click(cx.listener(move |f, _, _, cx| f.abrir_menu(MenuAbierto::Figura(id.clone()), cx))),
    );
    let arriba = div()
        .flex()
        .items_center()
        .child(escudo(color, numero))
        .child(div().w(px(12.0)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::new(figura.nombre.clone(), tema.texto_fuerte).tam(16.0).peso(800).una_linea())
                .child(Texto::new(figura.estado.etiqueta(), color).peso(600).una_linea()),
        )
        .child(mas);
    let etapas = EstadoMiniatura::TODOS.iter().copied().map(|estado| etapa(figura, estado, color, tema, cx));
    div()
        .relative()
        .size_full()
        .pt(px(15.0))
        .pl(px(17.0))
        .pr(px(9.0))
        .pb(px(15.0))
        .rounded(px(22.0))
        .bg(tema.panel)
        .flex()
        .flex_col()
        .child(borde(tema, 22.0))
        .child(arriba)
        .child(div().flex_1())
        .child(div().flex().items_center().children(etapas))
}

/// Una etapa: rayas a los lados, el círculo con su icono y la etiqueta.
fn etapa(figura: &Figura, estado: EstadoMiniatura, color: gpui_kit::Rgba, tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let actual = figura.estado.indice();
    let n = estado.indice();
    let ultima = EstadoMiniatura::TODOS.len() - 1;
    let es_actual = n == actual;
    let raya = |visible: bool, llena: bool| div().flex_1().h(px(3.0)).when(visible, |d| d.bg(if llena { color } else { tema.borde_panel }));
    let lado = if es_actual { 34.0 } else { 26.0 };
    let alcanzada = n <= actual;
    let circulo = div()
        .relative()
        .size(px(lado))
        .flex_none()
        .rounded_full()
        .bg(if alcanzada { color } else { tema.panel_alt })
        .flex()
        .items_center()
        .justify_center()
        .child(div().absolute().top_0().left_0().size_full().rounded_full().border_2().border_color(if alcanzada { color } else { tema.borde_panel }))
        .child(Icono::new(icono_estado(estado), if alcanzada { BLANCO } else { tema.texto_suave }).tam(if es_actual { 17.0 } else { 13.0 }));
    let fila = div().w_full().h(px(lado)).flex().items_center().child(raya(n > 0, n <= actual)).child(circulo).child(raya(n < ultima, n < actual));
    let etiqueta = if es_actual {
        Texto::new(estado.etiqueta(), tema.texto_fuerte).tam(11.5).peso(800)
    } else {
        Texto::new(estado.etiqueta(), tema.texto_suave).tam(11.5).peso(500)
    };
    let figura_id = figura.id.clone();
    let tinta = tema.texto_fuerte;
    div()
        .id(SharedString::from(format!("etapa-{}-{}", figura.id, estado.texto())))
        .flex_1()
        .min_w_0()
        .rounded(px(12.0))
        .flex()
        .flex_col()
        .items_center()
        .cursor_pointer()
        .hover(move |s| s.bg(con_alfa(tinta, 0.04)))
        .child(fila)
        .child(div().h(px(6.0)))
        .child(etiqueta.una_linea())
        .on_click(cx.listener(move |f, _, _, cx| f.poner_estado(&figura_id, estado, cx)))
}

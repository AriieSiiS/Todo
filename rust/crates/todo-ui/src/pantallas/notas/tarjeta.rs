//! Tarjetas de nota: la de la lista (`_buildListCard`), la de la
//! cuadrícula (`_InboxNoteGridCard`) y el chip de categoría
//! (`_InboxCategoryChip`).

use gpui_kit::{div, prelude::*, px, AnyElement, ClickEvent, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful};
use todo_aplicacion::notas::{self, partes};
use todo_dominio::organizacion::{Categoria, Nota};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Medida};
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{MenuNotas, PantallaNotas};

const MUSGO: u32 = 0xFF60_7A5A;

/// Lo que dibuja una tarjeta.
pub struct Pieza<'a> {
    pub nota: &'a Nota,
    pub categorias: Vec<&'a Categoria>,
    pub elegida: bool,
    /// «Hoy, 10:30», «Dom 25 oct»…
    pub fecha: String,
}

/// Asa de arrastre (`_InboxDragHandle`): icono de 18 con 6 alrededor.
pub fn asa(tema: &Tema) -> Div {
    div().p(px(6.0)).child(Icono::new(i::DRAG_INDICATOR_ROUNDED, tema.texto_suave).tam(18.0))
}

/// Botón «…» que abre el menú de la nota colgado de él.
pub fn boton_menu(id: &str, tam: f32, tema: &Tema, cx: &Context<PantallaNotas>) -> impl IntoElement {
    let medida = Medida::default();
    let capa = medida.capa();
    let nota = id.to_owned();
    let abrir = cx.listener(move |p, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        p.abrir_menu(MenuNotas::Nota(nota.clone()), medida.ancla(), cx);
    });
    let boton = boton::de_icono_tam(SharedString::from(format!("menu-nota-{id}")), i::MORE_HORIZ_ROUNDED, tema.texto_fuerte, tam);
    div().relative().flex_none().child(boton.on_click(abrir)).child(capa)
}

/// Marco de una tarjeta: fondo, borde (musgo de 1,4 si es la elegida),
/// radio 18, clic para elegir, doble clic para abrir y botón derecho.
fn marco(id: &str, elegida: bool, tema: &Tema, cx: &Context<PantallaNotas>) -> Stateful<Div> {
    let (fondo, borde, ancho) = if elegida { (tema.panel_alt, tema.acento, 1.4) } else { (tema.panel, tema.borde_panel, 1.0) };
    let (pulsada, derecha) = (id.to_owned(), id.to_owned());
    div()
        .id(SharedString::from(format!("nota-{id}")))
        .relative()
        .bg(fondo)
        .rounded(px(18.0))
        .overflow_hidden()
        .cursor_pointer()
        .child(div().absolute().inset_0().rounded(px(18.0)).border(px(ancho)).border_color(borde))
        .on_click(cx.listener(move |p, ev: &ClickEvent, window, cx| {
            if ev.click_count() >= 2 {
                p.abrir(&pulsada, window, cx);
            } else {
                p.pulsar(&pulsada, window, cx);
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |p, ev: &MouseDownEvent, _, cx| p.abrir_menu(MenuNotas::Nota(derecha.clone()), Ancla::Raton(ev.position), cx)),
        )
}

/// Emoji o, si no hay, el icono de documento.
fn simbolo(nota: &Nota, tam: f32, color: gpui_kit::Rgba, tema: &Tema) -> AnyElement {
    match nota.emoji.as_deref().filter(|e| !e.is_empty()) {
        Some(emoji) => Texto::new(emoji.to_owned(), tema.texto_fuerte).tam(tam).alto(1.2).una_linea().into_any_element(),
        None => Icono::new(i::DESCRIPTION_OUTLINED, color).tam(tam).into_any_element(),
    }
}

fn chips(categorias: &[&Categoria], compacto: bool) -> Div {
    div().flex().flex_wrap().gap(px(if compacto { 5.0 } else { 6.0 })).children(categorias.iter().map(|c| chip(c, compacto)))
}

/// Píldora con el color de la categoría al 15 % y el texto oscurecido.
pub fn chip(c: &Categoria, compacto: bool) -> impl IntoElement {
    let color = argb(c.color);
    let (h, v, tam) = if compacto { (8.0, 4.0, 10.5) } else { (10.0, 5.0, 12.0) };
    div()
        .relative()
        .flex_none()
        .px(px(h))
        .py(px(v))
        .rounded_full()
        .bg(con_alfa(color, 0.15))
        .child(borde_de_color(con_alfa(color, 0.16), 999.0))
        .child(Texto::new(c.nombre.clone(), oscurecer(color)).tam(tam).peso(700).una_linea())
}

/// `Color.lerp(color, Colors.black, 0.30)`.
fn oscurecer(c: gpui_kit::Rgba) -> gpui_kit::Rgba {
    gpui_kit::Rgba { r: c.r * 0.7, g: c.g * 0.7, b: c.b * 0.7, a: c.a }
}

pub fn de_lista(pz: &Pieza, asa: AnyElement, tema: &Tema, cx: &Context<PantallaNotas>) -> AnyElement {
    let (titulo, cuerpo) = partes(&pz.nota.contenido);
    let (fondo, color) = if pz.elegida { (argb(0xFFDD_E9D2), argb(0xFF50_6A49)) } else { (tema.panel_alt, tema.texto_suave) };
    let icono = div().size(px(42.0)).flex_none().rounded(px(12.0)).bg(fondo).flex().items_center().justify_center().child(simbolo(pz.nota, 21.0, color, tema));
    let fila_titulo = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::new(titulo, tema.texto_fuerte).tam(17.0).peso(700).una_linea()))
        .when(pz.nota.fijada, |d| d.child(div().w(px(6.0))).child(Icono::new(i::PUSH_PIN_ROUNDED, argb(MUSGO)).tam(16.0)));
    let resumen = cuerpo.map(|c| div().pt(px(5.0)).child(Texto::new(notas::resumen_cuerpo(&c), tema.texto_suave).tam(14.0).alto(1.35).max_lineas(2)));
    let categorias = (!pz.categorias.is_empty()).then(|| div().pt(px(10.0)).child(chips(&pz.categorias, false)));
    let textos = div().flex_1().min_w_0().flex().flex_col().child(fila_titulo).children(resumen).children(categorias);
    let derecha = div()
        .flex()
        .flex_col()
        .items_end()
        .child(Texto::new(pz.fecha.clone(), tema.texto_suave).tam(13.0))
        .child(div().h(px(4.0)))
        .child(div().flex().items_center().child(asa).child(boton_menu(&pz.nota.id, 20.0, tema, cx)));
    let fila = div()
        .pt(px(16.0))
        .pb(px(16.0))
        .pl(px(16.0))
        .pr(px(10.0))
        .flex()
        .items_start()
        .child(icono)
        .child(div().w(px(14.0)).flex_none())
        .child(textos)
        .child(div().w(px(10.0)).flex_none())
        .child(derecha);
    marco(&pz.nota.id, pz.elegida, tema, cx).child(fila).into_any_element()
}

pub fn de_cuadricula(pz: &Pieza, asa: AnyElement, tema: &Tema, cx: &Context<PantallaNotas>) -> AnyElement {
    let (titulo, cuerpo) = partes(&pz.nota.contenido);
    let icono = div().size(px(36.0)).flex_none().rounded(px(11.0)).bg(tema.panel_alt).flex().items_center().justify_center().child(simbolo(
        pz.nota,
        19.0,
        tema.texto_fuerte,
        tema,
    ));
    let arriba = div()
        .flex()
        .items_center()
        .child(icono)
        .child(div().flex_1())
        .when(pz.nota.fijada, |d| d.child(Icono::new(i::PUSH_PIN_ROUNDED, argb(MUSGO)).tam(16.0)))
        .child(asa)
        .child(boton_menu(&pz.nota.id, 20.0, tema, cx));
    let resumen = cuerpo.map_or_else(|| "Sin contenido adicional.".to_owned(), |c| notas::resumen_cuerpo(&c));
    let pie = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(chips(&pz.categorias, true)))
        .child(div().w(px(6.0)))
        .child(Texto::new(pz.fecha.clone(), tema.texto_suave).tam(11.0));
    let columna = div()
        .size_full()
        .pt(px(14.0))
        .pb(px(13.0))
        .pl(px(15.0))
        .pr(px(10.0))
        .flex()
        .flex_col()
        .child(arriba)
        .child(div().h(px(9.0)))
        .child(Texto::new(titulo, tema.texto_fuerte).tam(16.0).peso(800).una_linea())
        .child(div().h(px(5.0)))
        .child(div().flex_1().min_h_0().child(Texto::new(resumen, tema.texto_suave).tam(12.5).alto(1.35).max_lineas(2)))
        .child(pie);
    marco(&pz.nota.id, pz.elegida, tema, cx).size_full().child(columna).into_any_element()
}

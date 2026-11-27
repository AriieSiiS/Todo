//! Piezas comunes del calendario: la entrada que se arrastra, su chip, las
//! insignias, las flechas y las secciones del lateral.

use gpui_kit::{div, prelude::*, px, Context, CursorStyle, Div, SharedString, Stateful, Window};
use todo_aplicacion::calendario::Entrada;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::superficie;
use todo_ui_kit::tema::{argb, tinta_legible};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, sombra, Tema};

use super::PantallaCalendario;

/// Verde de la selección (pestaña, día elegido, hoy en la semana).
pub(super) const VERDE: u32 = 0xFF70_835D;
/// Naranja de los solapamientos.
pub(super) const NARANJA: u32 = 0xFFB0_5A2C;

/// Lo que viaja al arrastrar una entrada (`_CalendarDraggableEntry`).
#[derive(Clone)]
pub(super) struct Arrastrada {
    pub id: String,
    pub es_tarea: bool,
    titulo: SharedString,
    fondo: u32,
}

/// Lo que se ve bajo el puntero: 240 de ancho, padding 12, radio 12 y
/// elevación 6.
impl Render for Arrastrada {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        div()
            .w(px(240.0))
            .p(px(12.0))
            .rounded(px(12.0))
            .bg(argb(self.fondo))
            .shadow(sombra::elevacion_6())
            .child(Texto::cuerpo(self.titulo.clone(), tema.texto_fuerte).max_lineas(2))
    }
}

/// Hace arrastrable un elemento de una entrada; los eventos además se abren
/// con un clic. Mientras se arrastra, el original queda al 35 %.
pub(super) fn arrastrable(e: &Entrada, hijo: Stateful<Div>, p: &PantallaCalendario, cx: &Context<PantallaCalendario>) -> Stateful<Div> {
    let carga = Arrastrada { id: e.id.clone(), es_tarea: e.es_tarea, titulo: e.titulo.clone().into(), fondo: e.fondo };
    let pantalla = cx.weak_entity();
    let mut hijo = hijo.cursor(CursorStyle::OpenHand).on_drag(carga, move |carga, _, _, cx| {
        let id = carga.id.clone();
        let _ = pantalla.update(cx, |p, cx| {
            p.arrastrando = Some(id);
            cx.notify();
        });
        cx.new(|_| carga.clone())
    });
    if e.abrible {
        let id = e.id.clone();
        hijo = hijo.on_click(cx.listener(move |p, _, window, cx| p.editar_evento(Some(id.clone()), None, window, cx)));
    }
    if p.arrastrando.as_deref() == Some(e.id.as_str()) {
        hijo = hijo.opacity(0.35);
    }
    hijo
}

/// Chip de una entrada en el mes y en la semana (`_CalendarMonthEntryChip`).
pub(super) fn chip(e: &Entrada, id: SharedString, p: &PantallaCalendario, tema: &Tema, cx: &Context<PantallaCalendario>) -> Stateful<Div> {
    let fondo = argb(e.fondo);
    let mut fila = div()
        .id(id)
        .h(px(32.0))
        .flex_none()
        .px(px(10.0))
        .rounded(px(9.0))
        .bg(fondo)
        .flex()
        .items_center()
        .child(punto(8.0, e.punto))
        .child(div().w(px(8.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(e.titulo.clone(), tinta_legible(tema, fondo, argb(e.tinta))).tam(13.0).peso(500).una_linea()));
    if !e.solapes.is_empty() {
        fila = fila.child(Icono::new(i::WARNING_AMBER_ROUNDED, argb(NARANJA)).tam(16.0));
    }
    arrastrable(e, fila, p, cx)
}

/// Círculo de color.
pub(super) fn punto(tam: f32, color: u32) -> Div {
    div().size(px(tam)).flex_none().rounded_full().bg(argb(color))
}

/// `_miniBadge`: pastilla de 12 px con la tinta legible sobre su fondo.
pub(super) fn insignia(texto: impl Into<SharedString>, fondo: gpui_kit::Rgba, tinta: gpui_kit::Rgba, tema: &Tema) -> Div {
    div()
        .flex_none()
        .min_w_0()
        .px(px(8.0))
        .py(px(4.0))
        .rounded_full()
        .bg(fondo)
        .child(Texto::new(texto, tinta_legible(tema, fondo, tinta)).tam(12.0).una_linea())
}

/// Insignia de la categoría de una entrada, si tiene.
pub(super) fn insignia_categoria(e: &Entrada, tema: &Tema) -> Option<Div> {
    e.categoria.clone().map(|c| insignia(c, argb(e.fondo), argb(e.tinta), tema))
}

/// Dos flechas en una caja con borde (`_CalendarMonthArrows`).
pub(super) fn flechas(
    id: &'static str,
    tema: &Tema,
    anterior: impl Fn(&mut PantallaCalendario, &mut Context<PantallaCalendario>) + 'static,
    siguiente: impl Fn(&mut PantallaCalendario, &mut Context<PantallaCalendario>) + 'static,
    cx: &Context<PantallaCalendario>,
) -> Div {
    let flecha = |n: usize, icono: char| boton::de_icono(format!("{id}-{n}"), icono, tema.m3_variante);
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .bg(tema.panel)
        .rounded(px(14.0))
        .child(todo_ui_kit::superficie::borde(tema, 14.0))
        .child(flecha(0, i::CHEVRON_LEFT_ROUNDED).on_click(cx.listener(move |p, _, _, cx| anterior(p, cx))))
        .child(div().w(px(1.0)).h(px(28.0)).bg(tema.borde_panel))
        .child(flecha(1, i::CHEVRON_RIGHT_ROUNDED).on_click(cx.listener(move |p, _, _, cx| siguiente(p, cx))))
}

/// `_SurfaceCard` con su padding.
pub(super) fn tarjeta(tema: &Tema, padding: f32) -> Div {
    superficie(tema).p(px(padding))
}

/// `_CalendarSideSection`: título de 18 en seminegrita y el contenido.
pub(super) fn seccion(titulo: &'static str, contenido: impl IntoElement, tema: &Tema) -> Div {
    div().flex().flex_col().child(Texto::new(titulo, tema.texto_fuerte).tam(18.0).peso(600)).child(div().h(px(14.0))).child(contenido)
}

/// `_CalendarEmptyLine`: texto suave con altura 1,4.
pub(super) fn vacia(texto: &'static str, tema: &Tema) -> Texto {
    Texto::cuerpo(texto, tema.texto_suave).alto(1.4)
}

/// Título de tarjeta lateral (`headlineMedium` a 21).
pub(super) fn titular(texto: impl Into<SharedString>, tema: &Tema) -> Texto {
    Texto::titular(texto, tema.texto_fuerte).tam(21.0)
}

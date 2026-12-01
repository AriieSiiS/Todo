//! Visor de fotos a pantalla completa (`_MiniVisorFotos` y `_MiniZoomable`):
//! flechas para cambiar, clic en la imagen para acercar (2,6 veces), rueda
//! de 1 a 6 y arrastre; clic fuera cierra. Las fotos propias se pueden
//! titular y borrar; las de montaje llevan su texto a la derecha.

use gpui_kit::{anchored, deferred, div, point, prelude::*, px, relative, AnyElement, ClickEvent, Context, Div, KeyDownEvent, MouseButton, Window};
use todo_dominio::miniaturas::{CajaMiniaturas, Foto};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::visor::Visor;
use todo_ui_kit::{iconos as i, Tema};

use super::acciones::Confirmar;
use super::{Ficha, Pestana};
use crate::pantallas::miniaturas::comun::{boton_cristal, medidas, ruta, BLANCO, ORO};

const PANEL: f32 = 380.0;
const AUMENTO: f32 = 2.6;

/// De dónde son las fotos que se ven.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Origen {
    Propias,
    Oficiales,
    Montaje,
}

pub(super) struct VisorFotos {
    origen: Origen,
    actual: usize,
    zoom: Visor,
}

fn rutas(caja: &CajaMiniaturas, origen: Origen) -> Vec<String> {
    match origen {
        Origen::Propias => caja.fotos.iter().map(|f| f.imagen.clone()).collect(),
        Origen::Oficiales => caja.galeria.iter().cloned().chain((!caja.imagen.is_empty()).then(|| caja.imagen.clone())).collect(),
        Origen::Montaje => caja.montaje.iter().map(|p| p.imagen.clone()).collect(),
    }
}

impl Ficha {
    pub(super) fn ver_fotos(&mut self, origen: Origen, inicial: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.visor = Some(VisorFotos { origen, actual: inicial, zoom: Visor::new(6.0, true) });
        window.focus(&self.foco, cx);
        cx.notify();
    }

    pub(super) fn ver_montaje(&mut self, indice: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.ver_fotos(Origen::Montaje, indice, window, cx);
    }

    pub(super) fn cerrar_visor(&mut self, cx: &mut Context<Self>) {
        self.visor = None;
        cx.notify();
    }

    /// Cambia de foto; en el montaje también cambia el paso elegido.
    fn ir_a_foto(&mut self, indice: isize, cx: &mut Context<Self>) {
        let total = self.datos_caja(cx).map_or(0, |c| self.visor.as_ref().map_or(0, |v| rutas(&c, v.origen).len()));
        let Some(v) = self.visor.as_mut() else { return };
        if indice < 0 || indice as usize >= total {
            return;
        }
        v.actual = indice as usize;
        v.zoom = Visor::new(6.0, true);
        if v.origen == Origen::Montaje {
            self.paso_montaje = v.actual;
            self.pestana = Pestana::Montaje;
        }
        cx.notify();
    }

    /// Foto propia que se ve ahora (para su pie o borrarla).
    pub(super) fn foto_actual(&self, cx: &Context<Self>) -> Option<String> {
        let v = self.visor.as_ref().filter(|v| v.origen == Origen::Propias)?;
        self.datos_caja(cx)?.fotos.get(v.actual).map(|f| f.id.clone())
    }

    pub(super) fn dibujar_visor(&self, caja: &CajaMiniaturas, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let v = self.visor.as_ref()?;
        let rutas = rutas(caja, v.origen);
        if rutas.is_empty() {
            return None;
        }
        let actual = v.actual.min(rutas.len() - 1);
        let total = rutas.len();
        let textos = (v.origen == Origen::Montaje).then(|| caja.montaje.get(actual).map(|p| (p.titulo.clone(), p.descripcion.clone()))).flatten();
        let propia = (v.origen == Origen::Propias).then(|| caja.fotos.get(actual)).flatten();
        let ventana = window.viewport_size();
        let (ancho, alto) = (f32::from(ventana.width), f32::from(ventana.height));
        let derecha = if textos.is_some() { PANEL + 24.0 } else { 0.0 };
        let zona = zona(v, &rutas[actual], (ancho, alto), derecha, cx);
        let arriba = barra(actual, total, propia, cx);
        let [anterior, siguiente] = flechas(actual, total, textos.is_some(), cx);
        let panel = textos.map(|(titulo, texto)| panel_texto(actual, total, titulo, texto));
        let capa = div()
            .id("visor-fotos")
            .w(ventana.width)
            .h(ventana.height)
            .bg(argb(0xDD00_0000))
            .occlude()
            .track_focus(&self.foco)
            .on_key_down(cx.listener(move |f, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
                "left" => f.ir_a_foto(actual as isize - 1, cx),
                "right" => f.ir_a_foto(actual as isize + 1, cx),
                "escape" => f.cerrar_visor(cx),
                _ => {}
            }))
            .child(zona)
            .child(arriba)
            .children(panel)
            .children(anterior)
            .children(siguiente);
        Some(deferred(anchored().position(point(px(0.0), px(0.0))).child(capa)).with_priority(15).into_any_element())
    }
}

/// La foto con zoom; un clic fuera de ella cierra el visor.
fn zona(v: &VisorFotos, ruta: &str, (ancho, alto): (f32, f32), derecha: f32, cx: &mut Context<Ficha>) -> impl IntoElement {
    div()
        .id("zona-foto")
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .right(px(derecha))
        .child(v.zoom.dibujar("zoom-foto", imagen_ajustada(ruta, (ancho - derecha, alto), &v.zoom, cx)))
        .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .on_click(cx.listener(|f, ev: &ClickEvent, _, cx| {
            if ev.standard_click() {
                f.cerrar_visor(cx);
            }
        }))
}

/// Arriba del visor: «n / total», el pie y los botones (pie, eliminar, cerrar).
fn barra(actual: usize, total: usize, propia: Option<&Foto>, cx: &mut Context<Ficha>) -> Div {
    let mut arriba = div()
        .absolute()
        .top(px(18.0))
        .left(px(24.0))
        .right(px(24.0))
        .flex()
        .items_center()
        .child(Texto::new(format!("{} / {total}", actual + 1), con_alfa(BLANCO, 0.7)).una_linea());
    if let Some(pie) = propia.map(|f| f.pie.clone()).filter(|p| !p.is_empty()) {
        arriba = arriba.child(div().w(px(16.0))).child(Texto::new(pie, BLANCO).una_linea());
    }
    arriba = arriba.child(div().flex_1());
    if propia.is_some() {
        arriba = arriba
            .child(boton_cristal("pie-foto", i::SHORT_TEXT_ROUNDED, "Pie de foto", false).on_click(cx.listener(|f, _, window, cx| f.editar_pie(window, cx))))
            .child(div().w(px(8.0)))
            .child(boton_cristal("borrar-foto", i::DELETE_OUTLINE_ROUNDED, "Eliminar", false).on_click(cx.listener(|f, _, _, cx| {
                if let Some(id) = f.foto_actual(cx) {
                    f.confirmar(Confirmar::EliminarFoto(id), cx);
                }
            })))
            .child(div().w(px(8.0)));
    }
    arriba.child(boton_cristal("cerrar-visor", i::CLOSE_ROUNDED, "Cerrar", false).on_click(cx.listener(|f, _, _, cx| f.cerrar_visor(cx))))
}

/// Flechas «anterior» y «siguiente» (la de la derecha deja sitio al panel de texto).
fn flechas(actual: usize, total: usize, con_texto: bool, cx: &mut Context<Ficha>) -> [Option<Div>; 2] {
    let anterior = (actual > 0).then(|| {
        div().absolute().left(px(20.0)).top_0().bottom_0().flex().items_center().child(flecha(
            "foto-anterior",
            i::CHEVRON_LEFT_ROUNDED,
            actual as isize - 1,
            cx,
        ))
    });
    let siguiente = (actual + 1 < total).then(|| {
        let derecha = if con_texto { PANEL + 44.0 } else { 20.0 };
        div().absolute().right(px(derecha)).top_0().bottom_0().flex().items_center().child(flecha(
            "foto-siguiente",
            i::CHEVRON_RIGHT_ROUNDED,
            actual as isize + 1,
            cx,
        ))
    });
    [anterior, siguiente]
}

/// Botón redondo de 54 que lleva a la foto `destino`.
fn flecha(id: &'static str, icono: char, destino: isize, cx: &mut Context<Ficha>) -> impl IntoElement {
    let tema = Tema::actual(cx);
    div()
        .id(id)
        .size(px(54.0))
        .rounded_full()
        .bg(tema.m3_tonal)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(Icono::new(icono, tema.m3_sobre_tonal).tam(30.0))
        .on_click(cx.listener(move |f, _, _, cx| f.ir_a_foto(destino, cx)))
}

/// La imagen centrada en su hueco (con 90 y 70 de margen) y del tamaño que
/// ocupa de verdad, para saber si se pulsa dentro o fuera de ella.
fn imagen_ajustada(relativa: &str, (ancho, alto): (f32, f32), zoom: &Visor, cx: &mut Context<Ficha>) -> Div {
    let hueco = (ancho - 180.0, alto - 140.0);
    let Some(ruta) = ruta(relativa) else { return div() };
    let (w, h) = medidas(&ruta).map_or((1.0, 1.0), |(w, h)| (w as f32, h as f32));
    let escala = (hueco.0 / w).min(hueco.1 / h);
    let (iw, ih) = (w * escala, h * escala);
    let (x, y) = ((ancho - iw) / 2.0, (alto - ih) / 2.0);
    let zoom = zoom.clone();
    let dibujo = div()
        .id("foto-visor")
        .absolute()
        .left(relative(x / ancho))
        .top(relative(y / alto))
        .w(relative(iw / ancho))
        .h(relative(ih / alto))
        .child(nitida(ruta))
        .on_click(cx.listener(move |_, ev: &ClickEvent, window, cx| {
            cx.stop_propagation();
            zoom.alternar(AUMENTO, ev.position());
            window.refresh();
        }));
    div().relative().size_full().child(dibujo)
}

/// Panel de la derecha con el texto del paso de montaje.
fn panel_texto(actual: usize, total: usize, titulo: String, texto: String) -> Div {
    let mut columna = div()
        .flex()
        .flex_col()
        .child(Texto::new(format!("Paso {} de {total}", actual + 1), ORO).tam(13.0).peso(700))
        .child(div().h(px(6.0)))
        .child(Texto::new(titulo, BLANCO).tam(22.0).alto(1.2).peso(800));
    if !texto.is_empty() {
        columna = columna.child(div().h(px(14.0))).child(Texto::new(texto, con_alfa(BLANCO, 0.85)).tam(15.0).alto(1.55));
    }
    columna =
        columna.child(div().h(px(18.0))).child(Texto::new("Pulsa la imagen para acercar · flechas para cambiar de paso", con_alfa(BLANCO, 0.5)).tam(12.0));
    div()
        .absolute()
        .top(px(76.0))
        .right(px(24.0))
        .bottom(px(24.0))
        .w(px(PANEL))
        .p(px(23.0))
        .rounded(px(22.0))
        .bg(argb(0xE61A_1714))
        .child(div().absolute().top_0().left_0().size_full().rounded(px(22.0)).border_1().border_color(con_alfa(BLANCO, 0.12)))
        .child(div().id("texto-visor").size_full().overflow_y_scroll().child(columna))
}

//! Rejilla de prendas (`_WardrobeItemsGrid` y `_WardrobeItemCard`).
//!
//! La usan el Armario, los selectores de conjuntos y las maletas: cada uno
//! dice qué prendas se ven, qué botón llevan arriba a la derecha y qué pasa
//! al pulsar la tarjeta.

use gpui_kit::{div, prelude::*, px, uniform_list, AnyElement, App, Context, Div, Entity, Render, SharedString, Stateful, UniformListScrollHandle, Window};
use todo_aplicacion::ropa::{subtitulo, texto_usos};
use todo_dominio::ropa::Prenda;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::velo;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, Tema};

use super::imagen;
use crate::datos::Datos;

const ANCHO_MINIMO: f32 = 220.0;
const PROPORCION: f32 = 0.72;
const HUECO: f32 = 14.0;

/// Vista que dibuja una rejilla de prendas.
pub(super) trait ConPrendas: Render + Sized {
    fn datos(&self) -> &Entity<Datos>;
    /// Ids de las prendas que se ven, en orden.
    fn visibles(&self, cx: &App) -> Vec<String>;
    /// Zona de la rejilla (para saber cuántas columnas caben).
    fn medida(&self) -> &Medida;
    /// Botón de arriba a la derecha de la tarjeta.
    fn accion(&self, prenda: &Prenda, tema: &Tema, cx: &Context<Self>) -> AnyElement;
    fn al_pulsar(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>);
}

/// Columnas y tamaño de tarjeta para el ancho medido.
fn medidas(ancho: f32) -> (usize, f32, f32) {
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).max(2);
    let ancho_tarjeta = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    (columnas, ancho_tarjeta, ancho_tarjeta / PROPORCION)
}

/// Rejilla perezosa: solo se dibujan las filas que se ven. Va dentro de un
/// contenedor relativo que ocupa la zona (la medida es su capa).
pub(super) fn rejilla<V: ConPrendas>(v: &V, id: &'static str, desplazamiento: &UniformListScrollHandle, window: &mut Window, cx: &mut Context<V>) -> Div {
    let ancho = f32::from(v.medida().limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _, _) = medidas(ancho);
    let filas = v.visibles(cx).len().div_ceil(columnas);
    let lista = uniform_list(
        id,
        filas,
        cx.processor(move |v: &mut V, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t, alto_t) = medidas(f32::from(v.medida().limites().size.width));
            let ids = v.visibles(cx);
            let usos = v.datos().read(cx).espacio.mostrar_usos();
            rango
                .map(|fila| {
                    // Posición exacta de cada columna, como Flutter: con `gap` los
                    // anchos se redondean uno a uno y la fila se queda corta.
                    let tarjetas: Vec<AnyElement> = ids
                        .iter()
                        .skip(fila * columnas)
                        .take(columnas)
                        .filter_map(|id| v.datos().read(cx).espacio.prenda(id).cloned())
                        .enumerate()
                        .map(|(i, p)| {
                            let x = i as f32 * (ancho_t + HUECO);
                            div().absolute().top_0().left(px(x)).child(tarjeta(v, &p, usos, (ancho_t, alto_t), &tema, cx)).into_any_element()
                        })
                        .collect();
                    div().relative().h(px(alto_t + HUECO)).children(tarjetas)
                })
                .collect()
        }),
    )
    .track_scroll(desplazamiento)
    .size_full();
    div().relative().size_full().child(v.medida().capa()).child(lista)
}

/// Imagen con el botón arriba a la derecha; debajo el nombre,
/// «categoría · lavado» y, si se pide, los usos.
fn tarjeta<V: ConPrendas>(v: &V, prenda: &Prenda, usos: bool, (ancho, alto): (f32, f32), tema: &Tema, cx: &Context<V>) -> Stateful<Div> {
    let id = prenda.id.clone();
    let foto = div()
        .relative()
        .flex_1()
        .min_h_0()
        .bg(tema.panel_alt)
        .rounded_t(px(18.0))
        .overflow_hidden()
        .child(imagen::contenida(prenda.ruta_miniatura(), tema))
        .child(div().absolute().top(px(8.0)).right(px(8.0)).child(v.accion(prenda, tema, cx)));
    let mut textos = div()
        .flex_none()
        .p(px(12.0))
        .flex()
        .flex_col()
        .child(Texto::new(prenda.nombre.clone(), tema.texto_fuerte).peso(700).una_linea())
        .child(div().h(px(4.0)))
        .child(Texto::new(subtitulo(prenda), tema.texto_suave).tam(12.0).una_linea());
    if usos {
        textos = textos.child(div().h(px(6.0))).child(Texto::new(texto_usos(prenda), tema.texto_fuerte).tam(12.0));
    }
    let velo_raton = tema.velo_raton();
    let grupo: SharedString = format!("tarjeta-{}", prenda.id).into();
    div()
        .id(SharedString::from(format!("prenda-{}", prenda.id)))
        .group(grupo.clone())
        .relative()
        .flex_none()
        .w(px(ancho))
        .h(px(alto))
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(18.0))
        .cursor_pointer()
        .child(foto)
        .child(textos)
        .child(div().absolute().top_0().left_0().size_full().rounded(px(18.0)).group_hover(grupo, move |s| s.bg(velo_raton)))
        .child(borde_de_color(tema.borde_panel, 18.0))
        .on_click(cx.listener(move |v, _, window, cx| v.al_pulsar(&id, window, cx)))
}

/// `IconButton.filledTonal` de 40 (el corazón, añadir o quitar).
pub(super) fn boton_tonal(id: impl Into<SharedString>, icono: char, tema: &Tema) -> Stateful<Div> {
    let encima = velo(tema.m3_tonal, tema.m3_sobre_tonal);
    div()
        .id(id.into())
        .size(px(40.0))
        .flex_none()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(tema.m3_tonal)
        .hover(move |s| s.bg(encima))
        .child(Icono::new(icono, tema.m3_sobre_tonal).tam(24.0))
}

/// `OutlinedButton.icon`: icono de 18, 8 de separación y el texto.
pub(super) fn contorno_con_icono(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    boton::contorno(id, tema)
        .pl(px(15.0))
        .child(Icono::new(icono, tema.m3_primario).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta(texto, tema.texto_fuerte))
}

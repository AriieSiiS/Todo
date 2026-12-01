//! Pestaña Conjuntos (`_WardrobeOutfitsTab`).
//!
//! - `mod`: «Nuevo conjunto», la rejilla de tarjetas y su dibujo.
//! - `ver`: el diálogo de un conjunto (prendas, uso, render y borrar).
//! - `nuevo` y `editar`: crear un conjunto o cambiarlo.

pub(super) mod editar;
pub(super) mod nuevo;
pub(super) mod ver;

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, px, AnyElement, Context, Div, ObjectFit, SharedString, Stateful, Window};
use todo_almacen::rutas::imagen_ropa;
use todo_aplicacion::ropa::{es_corta, rol_visual, Rol};
use todo_aplicacion::Espacio;
use todo_dominio::ropa::{Conjunto, Prenda};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::armario::aviso_vacio;
use super::imagen::en_hueco;
use super::PantallaRopa;

const ANCHO_MINIMO: f32 = 300.0;
const PROPORCION: f32 = 0.73;
const HUECO: f32 = 16.0;

pub(super) fn vista(p: &PantallaRopa, tema: &Tema, window: &mut Window, cx: &Context<PantallaRopa>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let sin_prendas = espacio.estado.prendas.is_empty();
    let nuevo = boton::relleno_con_icono("nuevo-conjunto", i::ADD_ROUNDED, "Nuevo conjunto", tema)
        .when(sin_prendas, |b| b.opacity(0.38).cursor_default())
        .when(!sin_prendas, |b| b.on_click(cx.listener(|p, _, window, cx| p.abrir_nuevo_conjunto(window, cx))));
    let cuerpo = if espacio.estado.conjuntos.is_empty() {
        aviso_vacio(i::STYLE_OUTLINED, "Aún no hay conjuntos", "Combina varias prendas y guarda tus looks habituales.", tema).into_any_element()
    } else {
        rejilla(p, espacio, tema, window, cx).into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex().justify_end().child(nuevo))
        .child(div().h(px(12.0)).flex_none())
        .child(div().relative().flex_1().min_h_0().child(p.medida_conjuntos.capa()).child(cuerpo))
        .into_any_element()
}

/// Columnas: una cada 300 (al menos dos), proporción 0,73 y huecos de 16.
fn rejilla(p: &PantallaRopa, espacio: &Espacio, tema: &Tema, window: &mut Window, cx: &Context<PantallaRopa>) -> Stateful<Div> {
    let ancho = f32::from(p.medida_conjuntos.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).max(2);
    let ancho_t = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    let tam = (ancho_t, ancho_t / PROPORCION);
    let tarjetas: Vec<Stateful<Div>> = espacio
        .estado
        .conjuntos
        .iter()
        .map(|c| {
            let id = c.id.clone();
            tarjeta(espacio, c, tam, ("Ver conjunto", i::VISIBILITY_OUTLINED), tema).on_click(cx.listener(move |p, _, _, cx| p.ver_conjunto(&id, cx)))
        })
        .collect();
    div().id("rejilla-conjuntos").size_full().overflow_y_scroll().child(filas(tarjetas, columnas, tam))
}

/// Filas de tarjetas con cada columna en su posición exacta (con `gap` los
/// anchos se redondean uno a uno y la fila se queda corta).
pub(super) fn filas(tarjetas: Vec<Stateful<Div>>, columnas: usize, (ancho, alto): (f32, f32)) -> Div {
    let mut lista = div().flex().flex_col().gap(px(HUECO));
    let mut tarjetas = tarjetas.into_iter().peekable();
    while tarjetas.peek().is_some() {
        let fila = tarjetas.by_ref().take(columnas).enumerate().map(|(i, t)| div().absolute().top_0().left(px(i as f32 * (ancho + HUECO))).child(t));
        lista = lista.child(div().relative().h(px(alto)).children(fila));
    }
    lista
}

/// `_WardrobeOutfitCard`: el dibujo, el degradado con el nombre y, con el
/// ratón encima, un velo con el chip de la acción.
pub(super) fn tarjeta(espacio: &Espacio, c: &Conjunto, (ancho, alto): (f32, f32), (accion, icono): (&'static str, char), tema: &Tema) -> Stateful<Div> {
    let pie = pie(c);
    let grupo: SharedString = format!("conjunto-{}", c.id).into();
    let velo = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .opacity(0.0)
        .bg(con_alfa(argb(0xFF00_0000), 0.16))
        .group_hover(grupo.clone(), |s| s.opacity(1.0))
        .child(chip::accion(format!("{}-{}", accion, c.id), accion, icono, tema).bg(tema.panel));
    div()
        .id(SharedString::from(format!("tarjeta-conjunto-{}", c.id)))
        .group(grupo)
        .relative()
        .flex_none()
        .w(px(ancho))
        .h(px(alto))
        .rounded(px(18.0))
        .overflow_hidden()
        .bg(tema.panel)
        .cursor_pointer()
        .child(dibujo(espacio, c, (ancho, alto), tema))
        .child(pie)
        .child(velo)
        .child(borde_de_color(tema.borde_panel, 18.0))
}

/// Degradado de abajo con el nombre, cuántas prendas y la ocasión.
fn pie(c: &Conjunto) -> Div {
    let detalle = if c.ocasion.is_empty() { format!("{} prendas", c.prendas.len()) } else { format!("{} prendas · {}", c.prendas.len(), c.ocasion) };
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .pt(px(44.0))
        .px(px(14.0))
        .pb(px(14.0))
        .bg(linear_gradient(180.0, linear_color_stop(con_alfa(argb(0xFF14_1714), 0.0), 0.0), linear_color_stop(argb(0xD914_1714), 1.0)))
        .flex()
        .flex_col()
        .child(Texto::new(c.nombre.clone(), argb(0xFFFF_FFFF)).tam(17.0).peso(700).una_linea())
        .child(div().h(px(3.0)))
        .child(Texto::cuerpo(detalle, argb(0xFFD9_DDD8)))
}

/// `_WardrobeOutfitArtwork`: el render si lo hay; si no, la composición.
pub(super) fn dibujo(espacio: &Espacio, c: &Conjunto, tam: (f32, f32), tema: &Tema) -> AnyElement {
    let prendas: Vec<Prenda> = espacio.prendas_de(&c.prendas).into_iter().cloned().collect();
    match imagen_ropa(&c.render) {
        Some(ruta) => {
            let tema = *tema;
            en_hueco(nitida(ruta).object_fit(ObjectFit::Cover).with_fallback(move || composicion(&prendas, tam, &tema)).into_element()).into_any_element()
        }
        None => composicion(&prendas, tam, tema),
    }
}

/// `_WardrobeOutfitComposition`: arriba, abajo, calzado y complementos en
/// franjas de 7, 7 (4 si es corto), 2 y 2 partes, hasta tres por franja.
fn composicion(prendas: &[Prenda], (ancho, alto): (f32, f32), tema: &Tema) -> AnyElement {
    let de = |rol: Rol| prendas.iter().filter(|p| rol_visual(p) == rol).collect::<Vec<&Prenda>>();
    let (arriba, abajo, calzado, complementos) = (de(Rol::Arriba), de(Rol::Abajo), de(Rol::Calzado), de(Rol::Accesorio));
    let corto = !abajo.is_empty() && abajo.iter().all(|p| es_corta(p));
    let (peso_abajo, factor_abajo) = if corto { (4.0, 0.58) } else { (7.0, 0.7) };
    let franjas: Vec<(Vec<&Prenda>, f32, f32)> = [(arriba, 7.0, 1.0), (abajo, peso_abajo, factor_abajo), (calzado, 2.0, 0.5), (complementos, 2.0, 0.42)]
        .into_iter()
        .filter(|(lista, _, _)| !lista.is_empty())
        .collect();
    let (ancho_util, alto_util) = ((ancho - 36.0).max(0.0), (alto - 18.0 - 82.0).max(0.0));
    let partes: f32 = franjas.iter().map(|(_, peso, _)| peso).sum();
    let mut columna = div().size_full().bg(tema.panel_alt).pt(px(18.0)).px(px(18.0)).pb(px(82.0)).flex().flex_col();
    if prendas.is_empty() {
        columna = columna.child(div().flex_1().flex().items_center().justify_center().child(Icono::new(i::STYLE_OUTLINED, tema.m3_icono).tam(58.0)));
    }
    for (lista, peso, factor) in franjas {
        columna = columna.child(franja(&lista, (ancho_util, alto_util * peso / partes), factor, tema));
    }
    columna.into_any_element()
}

/// `_WardrobeOutfitSlot`: hasta tres prendas en columnas iguales.
fn franja(prendas: &[&Prenda], (ancho, alto): (f32, f32), factor: f32, tema: &Tema) -> Div {
    let n = prendas.len().min(3);
    let ancho_columna = ancho / n as f32;
    let columnas = prendas.iter().take(3).map(|p| {
        let contenido = match imagen_ropa(p.ruta_miniatura()) {
            Some(ruta) => en_hueco(nitida(ruta).object_fit(ObjectFit::Contain).into_element()).into_any_element(),
            None => {
                div().size_full().flex().items_center().justify_center().child(Icono::new(i::CHECKROOM_OUTLINED, tema.m3_icono).tam(42.0)).into_any_element()
            }
        };
        div().w(px(ancho_columna)).h_full().flex().justify_center().child(div().w(px(ancho_columna * factor)).h_full().child(contenido))
    });
    div().h(px(alto)).flex_none().flex().justify_center().children(columnas)
}

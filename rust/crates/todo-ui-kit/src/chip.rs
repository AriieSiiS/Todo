//! Chips de Material 3 (`FilterChip` y `ActionChip`).
//!
//! Medidas de la captura de Flutter: 34 px de alto con el borde, 8 px de
//! relleno, 8 a cada lado de la etiqueta y 18 para el icono. El borde de
//! Flutter no ocupa sitio, así que aquí va como capa encima.

use gpui_kit::{div, prelude::*, px, AnyElement, App, ClickEvent, Div, ElementId, Rgba, SharedString, Stateful, Window};

use crate::icono::Icono;
use crate::superficie::borde_de_color;
use crate::tema::{con_alfa, tinta_legible};
use crate::texto::Texto;
use crate::{iconos, Tema};

pub const ALTO: f32 = 34.0;
/// Separación entre chips de un `Wrap` (`spacing` y `runSpacing`).
pub const SEPARACION: f32 = 8.0;
const GRUPO: &str = "chip";

/// Colores de un chip.
struct Aspecto {
    fondo: Option<Rgba>,
    borde: Option<Rgba>,
    tinta: Rgba,
    peso: u16,
    radio: f32,
}

fn chip(id: impl Into<SharedString>, icono: Option<AnyElement>, texto: impl Into<SharedString>, a: Aspecto) -> Stateful<Div> {
    let tinta = a.tinta;
    let mut raiz = div()
        .id(ElementId::Name(id.into()))
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .h(px(ALTO))
        .px(px(9.0))
        .rounded(px(a.radio))
        .cursor_pointer()
        .group(GRUPO);
    if let Some(fondo) = a.fondo {
        raiz = raiz.bg(fondo);
    }
    let velo = div().absolute().top_0().left_0().size_full().rounded(px(a.radio));
    raiz = raiz.child(velo.group_hover(GRUPO, move |s| s.bg(con_alfa(tinta, 0.08))));
    if let Some(borde) = a.borde {
        raiz = raiz.child(borde_de_color(borde, a.radio));
    }
    if let Some(icono) = icono {
        raiz = raiz.child(div().min_w(px(18.0)).h(px(18.0)).flex().items_center().justify_center().child(icono));
    }
    raiz.child(div().px(px(8.0)).child(Texto::boton(texto, a.tinta).peso(a.peso).una_linea()))
}

/// `FilterChip` del tema: borde `outlineVariant`; elegido, fondo
/// `secondaryContainer` y la marca en lugar del icono.
pub fn filtro(id: impl Into<SharedString>, texto: impl Into<SharedString>, icono: Option<char>, elegido: bool, tema: &Tema) -> Stateful<Div> {
    let (fondo, borde, tinta) = if elegido { (Some(tema.m3_tonal), None, tema.m3_sobre_tonal) } else { (None, Some(tema.m3_divisor), tema.m3_variante) };
    let icono = match (elegido, icono) {
        (true, None) => Some(Icono::new(iconos::CHECK_ROUNDED, tinta).tam(18.0).into_any_element()),
        // Con avatar, Flutter pinta la marca (3/4 del avatar) encima.
        (true, Some(c)) => Some(
            avatar(Icono::new(c, tinta).tam(16.0))
                .relative()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icono::new(iconos::CHECK_ROUNDED, tinta).tam(14.0)),
                )
                .into_any_element(),
        ),
        (false, icono) => icono.map(|c| avatar(Icono::new(c, tema.m3_primario).tam(16.0)).into_any_element()),
    };
    chip(id, icono, texto, Aspecto { fondo, borde, tinta, peso: 500, radio: 8.0 })
}

/// `ChoiceChip` con un avatar propio (p. ej. un círculo de color): elegido,
/// fondo `secondaryContainer` y la marca encima del avatar.
pub fn eleccion(id: impl Into<SharedString>, texto: impl Into<SharedString>, avatar: Option<AnyElement>, elegido: bool, tema: &Tema) -> Stateful<Div> {
    let (fondo, borde, tinta) = if elegido { (Some(tema.m3_tonal), None, tema.m3_sobre_tonal) } else { (None, Some(tema.m3_divisor), tema.m3_variante) };
    let marca = || Icono::new(iconos::CHECK_ROUNDED, tinta).tam(18.0).into_any_element();
    let icono = match (elegido, avatar) {
        (true, None) => Some(marca()),
        (true, Some(a)) => Some(
            div()
                .relative()
                .w(px(20.0))
                .h(px(18.0))
                .flex()
                .items_center()
                .justify_center()
                .child(a)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icono::new(iconos::CHECK_ROUNDED, tinta).tam(14.0)),
                )
                .into_any_element(),
        ),
        (false, a) => a.map(|a| div().w(px(20.0)).h(px(18.0)).flex().items_center().justify_center().child(a).into_any_element()),
    };
    chip(id, icono, texto, Aspecto { fondo, borde, tinta, peso: 500, radio: 8.0 })
}

/// Hueco del `avatar`: 20 de ancho (uno más a cada lado que la marca).
fn avatar(icono: Icono) -> Div {
    div().w(px(20.0)).h(px(18.0)).flex().items_center().justify_center().child(icono)
}

/// `ActionChip` con icono (p. ej. «Personalizar»).
pub fn accion(id: impl Into<SharedString>, texto: impl Into<SharedString>, icono: char, tema: &Tema) -> Stateful<Div> {
    let icono = avatar(Icono::new(icono, tema.m3_primario).tam(16.0)).into_any_element();
    chip(id, Some(icono), texto, Aspecto { fondo: None, borde: Some(tema.m3_divisor), tinta: tema.m3_variante, peso: 500, radio: 8.0 })
}

/// `FilterChip` de una categoría (`avatar: Icon(category.icon, size: 17)`):
/// elegido, fondo del color al 22 % y la marca en su color.
pub fn filtro_de_color(id: impl Into<SharedString>, texto: impl Into<SharedString>, (icono, color): (char, Rgba), elegido: bool, tema: &Tema) -> Stateful<Div> {
    let tinta = if elegido { tema.m3_sobre_tonal } else { tema.m3_variante };
    let simbolo = avatar(Icono::new(icono, if elegido { tinta } else { tema.m3_primario }).tam(17.0)).relative();
    let simbolo = simbolo.when(elegido, |d| {
        d.child(div().absolute().top_0().left_0().size_full().flex().items_center().justify_center().child(Icono::new(iconos::CHECK_ROUNDED, color).tam(14.0)))
    });
    let (fondo, borde) = if elegido { (Some(con_alfa(color, 0.22)), None) } else { (None, Some(tema.m3_divisor)) };
    chip(id, Some(simbolo.into_any_element()), texto, Aspecto { fondo, borde, tinta, peso: 500, radio: 8.0 })
}

/// `InputChip` de una categoría con su icono y la cruz: fondo del color al
/// 16 % y borde al 38 %.
pub fn entrada_de_color(
    id: impl Into<SharedString>,
    texto: impl Into<SharedString>,
    (icono, color): (char, Rgba),
    tema: &Tema,
    al_borrar: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let cruz = div()
        .id(ElementId::Name(format!("{id}-quitar").into()))
        .size(px(18.0))
        .mr(px(8.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(Icono::new(iconos::CLOSE, tema.m3_variante).tam(18.0))
        .on_click(al_borrar);
    let simbolo = avatar(Icono::new(icono, tema.m3_variante).tam(16.0)).into_any_element();
    let aspecto = Aspecto { fondo: Some(con_alfa(color, 0.16)), borde: Some(con_alfa(color, 0.38)), tinta: tema.m3_variante, peso: 500, radio: 8.0 };
    chip(id, Some(simbolo), texto, aspecto).cursor_default().pr(px(0.0)).child(cruz)
}

/// Chip de categoría del editor: redondo, teñido con su color.
pub fn de_color(id: impl Into<SharedString>, texto: impl Into<SharedString>, color: Rgba, elegido: bool, tema: &Tema) -> Stateful<Div> {
    let fondo = con_alfa(color, if elegido { 0.16 } else { 0.08 });
    let borde = elegido.then(|| con_alfa(color, 0.35));
    let tinta = if elegido { color } else { tema.m3_sobre_menu };
    let icono = elegido.then(|| Icono::new(iconos::CHECK_ROUNDED, tema.m3_sobre_tonal).tam(18.0).into_any_element());
    chip(id, icono, texto, Aspecto { fondo: Some(fondo), borde, tinta, peso: 400, radio: ALTO / 2.0 })
}

/// Etiqueta de color (`_ReferenceTagChip`): píldora con texto de 13 en
/// seminegrita y, si hay, un icono de 14 delante.
pub fn etiqueta(texto: &str, fondo: Rgba, tinta: Rgba, icono: Option<char>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .px(px(12.0))
        .py(px(6.0))
        .rounded_full()
        .bg(fondo)
        .when_some(icono, |d, icono| d.child(Icono::new(icono, tinta).tam(14.0)).child(div().w(px(5.0))))
        .child(Texto::new(SharedString::from(texto.to_owned()), tinta).tam(13.0).peso(600))
}

/// `_SoftChip`: píldora con el color al 14 % (o `panelAlt`).
pub fn suave(texto: impl Into<SharedString>, icono: Option<char>, color: Option<Rgba>, tema: &Tema) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .px(px(10.0))
        .py(px(7.0))
        .rounded_full()
        .bg(color.map_or(tema.panel_alt, |c| con_alfa(c, 0.14)))
        .when_some(icono, |d, icono| d.child(Icono::new(icono, color.unwrap_or(tema.texto_suave)).tam(15.0)).child(div().w(px(6.0))))
        .child(Texto::new(texto, tema.texto_fuerte).espaciado(0.0).una_linea())
}

/// `_miniBadge`: pastilla de 12 px con la tinta legible sobre su fondo.
pub fn insignia(texto: impl Into<SharedString>, fondo: Rgba, tinta: Rgba, tema: &Tema) -> Div {
    div()
        .flex_none()
        .min_w_0()
        .px(px(8.0))
        .py(px(4.0))
        .rounded_full()
        .bg(fondo)
        .child(Texto::new(texto, tinta_legible(tema, fondo, tinta)).tam(12.0).una_linea())
}

/// `Chip` sin acción (p. ej. las etiquetas de una prenda): borde fino y radio 8.
pub fn simple(id: impl Into<SharedString>, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    chip(id, None, texto, Aspecto { fondo: None, borde: Some(tema.m3_divisor), tinta: tema.m3_variante, peso: 500, radio: 8.0 }).cursor_default()
}

/// `InputChip` con la cruz de quitar (`Icons.clear`, el mismo dibujo que `close`).
pub fn borrable(
    id: impl Into<SharedString>,
    texto: impl Into<SharedString>,
    tema: &Tema,
    al_borrar: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let cruz = div()
        .id(ElementId::Name(format!("{id}-quitar").into()))
        .size(px(18.0))
        .mr(px(8.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(Icono::new(iconos::CLOSE, tema.m3_variante).tam(18.0))
        .on_click(al_borrar);
    chip(id, None, texto, Aspecto { fondo: None, borde: Some(tema.m3_divisor), tinta: tema.m3_variante, peso: 400, radio: 8.0 })
        .cursor_default()
        .pr(px(0.0))
        .child(cruz)
}

//! Formulario del editor de categorías (`_buildCategoryForm`).

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Entity, Window};
use todo_ui_kit::campo::Campo;
use todo_ui_kit::color::hex;
use todo_ui_kit::icono::{Icono, Simbolo};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::EditorCategoria;
use crate::editores::etiqueta;
use crate::editores::piezas::caja_suave;

const ICONOS: [char; 8] = [
    i::SPA_OUTLINED,
    i::FAVORITE_BORDER_ROUNDED,
    i::BATHTUB_ROUNDED,
    i::AUTO_AWESOME_OUTLINED,
    i::LOCAL_FLORIST_OUTLINED,
    i::WATER_DROP_OUTLINED,
    i::DARK_MODE_OUTLINED,
    i::SENTIMENT_SATISFIED_ALT_OUTLINED,
];

/// `_ColorPicker`: círculos de 28 con aro negro de 2 en el elegido.
const COLORES: [u32; 9] = [0xFF60_7A5A, 0xFFC8_A46A, 0xFFAA_5C4D, 0xFF6A_7D93, 0xFF8C_6D8A, 0xFFF2_A67A, 0xFF8F_B6EF, 0xFFAA_D5A1, 0xFFB7_AAA3];

/// Borde de las casillas de icono (`0xFFE2D5C4`).
const BORDE_CLARO: u32 = 0xFFE2_D5C4;

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

pub(super) fn formulario(e: &EditorCategoria, tema: &Tema, window: &Window, cx: &mut Context<EditorCategoria>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(etiqueta("Nombre de la categoría", tema))
        .child(hueco(6.0))
        .child(nombre(e, tema, window, cx))
        .child(hueco(18.0))
        .child(etiqueta("Descripción", tema))
        .child(hueco(6.0))
        .child(descripcion(e, tema, window, cx))
        .child(hueco(18.0))
        .child(etiqueta("Icono", tema))
        .child(hueco(8.0))
        .child(iconos(e, tema, cx))
        .child(hueco(18.0))
        .child(etiqueta("Color", tema))
        .child(hueco(8.0))
        .child(colores(e, tema, cx))
        .child(hueco(12.0))
        .child(codigo(e.color, tema))
}

fn caja(campo: &Entity<Campo>, final_: Option<AnyElement>, tema: &Tema, window: &Window, cx: &Context<EditorCategoria>) -> Div {
    let enfocado = campo.read(cx).enfocado(window);
    marco::campo(tema, enfocado, None, campo.clone(), final_)
}

/// Con texto, una cruz para vaciarlo (`suffixIcon`): el `IconButton` de 40
/// va centrado en un hueco de 48, así que el icono queda a 12 del borde.
fn nombre(e: &EditorCategoria, tema: &Tema, window: &Window, cx: &mut Context<EditorCategoria>) -> Div {
    let vacio = e.nombre.read(cx).texto().is_empty();
    let cruz = (!vacio).then(|| {
        div()
            .mr(px(-8.0))
            .child(boton::de_icono("vaciar-nombre", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| {
                e.nombre.update(cx, |c, cx| c.poner_texto("", cx));
                cx.notify();
            })))
            .into_any_element()
    });
    caja(&e.nombre, cruz, tema, window, cx)
}

/// `suffixText` con la cuenta sobre 200 (solo con foco o texto).
fn descripcion(e: &EditorCategoria, tema: &Tema, window: &Window, cx: &Context<EditorCategoria>) -> Div {
    let campo = e.descripcion.read(cx);
    let largo = campo.texto().encode_utf16().count();
    let contador = (campo.enfocado(window) || largo > 0).then(|| {
        div()
            .self_start()
            .pt(px(12.0))
            .pr(px(8.0))
            .child(Texto::new(format!("{largo}/200"), tema.m3_variante).tam(16.0).espaciado(0.5).una_linea())
            .into_any_element()
    });
    caja(&e.descripcion, contador, tema, window, cx)
}

/// Ocho casillas de 54 × 50 y la de «…» que abre «Elegir icono».
fn iconos(e: &EditorCategoria, tema: &Tema, cx: &mut Context<EditorCategoria>) -> Div {
    let color = argb(e.color);
    let casilla = |id: &'static str, n: usize| {
        div().id((id, n)).w(px(54.0)).h(px(50.0)).flex_none().flex().items_center().justify_center().border_1().rounded(px(14.0)).cursor_pointer()
    };
    let fijas = ICONOS.iter().enumerate().map(|(n, &codigo)| {
        let simbolo = Simbolo::material(codigo);
        let elegido = e.icono == simbolo;
        casilla("icono-fijo", n)
            .bg(if elegido { con_alfa(color, 0.12) } else { tema.panel })
            .border_color(if elegido { color } else { argb(BORDE_CLARO) })
            .on_click(cx.listener(move |e, _, _, cx| e.poner_icono(simbolo, cx)))
            .child(Icono::new(codigo, tema.m3_sobre_menu))
    });
    let mas = casilla("icono-mas", 0)
        .bg(tema.m3_contenedor_maximo)
        .border_color(argb(BORDE_CLARO))
        .on_click(cx.listener(|e, _, _, cx| e.abrir_selector_icono(cx)))
        .child(Icono::new(i::MORE_HORIZ_ROUNDED, tema.m3_sobre_menu));
    div().flex().flex_wrap().gap(px(10.0)).children(fijas).child(mas)
}

/// Los nueve colores y el botón «Elegir color».
fn colores(e: &EditorCategoria, tema: &Tema, cx: &mut Context<EditorCategoria>) -> Div {
    let circulos = COLORES.iter().map(|&valor| {
        let aro = if valor == e.color { argb(0xFF00_0000) } else { con_alfa(argb(0xFF00_0000), 0.0) };
        div()
            .id(("color", valor as usize))
            .size(px(28.0))
            .flex_none()
            .rounded_full()
            .bg(argb(valor))
            .border(px(2.0))
            .border_color(aro)
            .cursor_pointer()
            .on_click(cx.listener(move |e, _, _, cx| e.poner_color(valor, cx)))
    });
    let elegir = boton::contorno("elegir-color", tema)
        .child(Icono::new(i::PALETTE_OUTLINED, tema.texto_fuerte).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta("Elegir color", tema.texto_fuerte))
        .on_click(cx.listener(|e, _, window, cx| e.abrir_selector_color(window, cx)));
    div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().flex().flex_wrap().gap(px(10.0)).children(circulos))
        .child(div().w(px(10.0)).flex_none())
        .child(elegir)
}

/// Muestra de 28 (radio 8), el código y un icono de copiar (sin acción, como en Flutter).
fn codigo(color: u32, tema: &Tema) -> Div {
    caja_suave(tema)
        .px(px(12.0))
        .py(px(10.0))
        .flex()
        .items_center()
        .child(div().size(px(28.0)).flex_none().rounded(px(8.0)).bg(argb(color)))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(hex(color), tema.texto_fuerte)))
        .child(Icono::new(i::COPY_ROUNDED, tema.texto_fuerte).tam(18.0))
}

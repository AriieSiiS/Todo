//! Pestaña Pintura (`_MiniPinturaTab`): la lista de pasos, el giro «Así
//! queda pintada» y el paso elegido con sus pinturas y zonas.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, SharedString};
use todo_dominio::miniaturas::{CajaMiniaturas, PasoPintura};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::superficie;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::acciones::MenuAbierto;
use super::pasos::{lista, navegacion, Paso, Posicion, Tipo};
use super::Ficha;
use crate::pantallas::miniaturas::comun::{chip_suave, color_hex, colores_hasta, muestra, muestra_de_pintura, VERDE, ZONAS};

pub(super) fn vista(f: &Ficha, caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> AnyElement {
    if caja.guia.is_empty() {
        let anadir = boton::texto_con_icono("anadir-primer-paso", i::ADD_ROUNDED, "Añadir paso", tema)
            .on_click(cx.listener(|f, _, window, cx| f.abrir_paso(None, window, cx)));
        let columna = div()
            .flex()
            .flex_col()
            .items_center()
            .child(Texto::new("Todavía no hay pasos de pintura.", tema.texto_suave))
            .child(div().h(px(8.0)))
            .child(anadir);
        return div().size_full().flex().items_center().justify_center().child(columna).into_any_element();
    }
    let indice = f.paso_pintura;
    let pasos = caja.guia.iter().map(|p| Paso { titulo: p.titulo.clone(), subtitulo: p.fase.clone(), hecho: p.hecho, inicio: Some(inicio(p, tema)) }).collect();
    div()
        .size_full()
        .flex()
        .child(div().w(px(280.0)).flex_none().child(lista(Tipo::Pintura, pasos, indice, tema, cx)))
        .child(div().w(px(18.0)).flex_none())
        .child(div().flex_1().min_w_0().child(f.giro_pintura.clone()))
        .child(div().w(px(18.0)).flex_none())
        .child(panel(f, caja, indice, tema, cx))
        .into_any_element()
}

/// Delante de cada paso: la muestra de su primer color o una llave.
fn inicio(paso: &PasoPintura, tema: &Tema) -> AnyElement {
    let mut valores: Vec<&str> = Vec::new();
    for v in paso.zonas.values().filter_map(|v| v.as_str()) {
        if !valores.contains(&v) {
            valores.push(v);
        }
    }
    let caja = div().size(px(26.0)).flex_none().flex().items_center().justify_center();
    match valores.first() {
        None => caja.child(Icono::new(i::HANDYMAN_ROUNDED, tema.texto_suave).tam(20.0)).into_any_element(),
        Some(v) => caja.child(muestra(color_hex(v), 26.0, v.ends_with('*'))).into_any_element(),
    }
}

fn titulo_seccion(texto: &'static str, tema: &Tema) -> Texto {
    Texto::new(texto, tema.texto_suave).tam(11.0).espaciado(1.1).peso(700)
}

/// Fase del paso y el menú «más».
fn arriba(f: &Ficha, paso: &PasoPintura, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let mas = div()
        .relative()
        .child(f.boton_paso.capa())
        .child(boton::de_icono("mas-paso", i::MORE_VERT_ROUNDED, tema.m3_variante).on_click(cx.listener(|f, _, _, cx| f.abrir_menu(MenuAbierto::Paso, cx))));
    div()
        .flex()
        .items_center()
        .when(!paso.fase.is_empty(), |d| d.child(chip_suave(paso.fase.clone(), None, Some(tema.acento), tema)))
        .child(div().flex_1())
        .child(mas)
}

/// Chips de las zonas del paso con el color que llevan hasta él.
fn zonas(caja: &CajaMiniaturas, indice: usize, tema: &Tema) -> Div {
    let paso = &caja.guia[indice];
    let colores = colores_hasta(caja, indice);
    let chips = paso.zonas.iter().map(|(zona, valor)| {
        let nombre =
            if zona == "todo" { "Toda la figura".to_owned() } else { ZONAS.iter().find(|(z, _)| z == zona).map_or(zona.clone(), |(_, n)| (*n).to_owned()) };
        let color = colores.iter().find(|(z, _)| z == zona).map(|(_, c)| c.as_str()).or(valor.as_str()).unwrap_or_default();
        chip_suave(nombre, None, Some(color_hex(color)), tema)
    });
    div().flex().flex_wrap().gap(px(6.0)).children(chips)
}

/// La tarjeta de 380 con el paso elegido.
fn panel(f: &Ficha, caja: &CajaMiniaturas, indice: usize, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let paso = &caja.guia[indice];
    let arriba = arriba(f, paso, tema, cx);
    let mut lista_ = div().id("detalle-paso").flex_1().min_h_0().overflow_y_scroll().flex().flex_col();
    if !paso.pinturas.is_empty() {
        lista_ = lista_.child(titulo_seccion("PINTURAS", tema)).child(div().h(px(8.0)));
        for (n, nombre) in paso.pinturas.iter().enumerate() {
            lista_ = lista_.child(fila_pintura(caja, nombre, n, tema, cx));
        }
        lista_ = lista_.child(div().h(px(10.0)));
    }
    if !paso.zonas.is_empty() {
        lista_ = lista_.child(titulo_seccion("ZONAS", tema)).child(div().h(px(8.0))).child(zonas(caja, indice, tema)).child(div().h(px(12.0)));
    }
    lista_ = lista_.child(Texto::new(paso.descripcion.clone(), tema.texto_fuerte).tam(14.5).alto(1.5));
    superficie(tema)
        .w(px(380.0))
        .flex_none()
        .p(px(18.0))
        .flex()
        .flex_col()
        .child(arriba)
        .child(div().h(px(8.0)))
        .child(Texto::titulo_grande(paso.titulo.clone(), tema.texto_fuerte).peso(800))
        .child(div().h(px(12.0)))
        .child(lista_)
        .child(div().h(px(12.0)))
        .child(navegacion(Posicion { tipo: Tipo::Pintura, indice, total: caja.guia.len(), hecho: paso.hecho }, true, tema, cx))
}

/// `_MiniPaintRow`: muestra, nombre y tipo, y «La tengo» o «Me falta».
fn fila_pintura(caja: &CajaMiniaturas, nombre: &str, n: usize, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let pintura = caja.pinturas.iter().position(|p| p.nombre == nombre);
    let datos = pintura.map(|p| &caja.pinturas[p]);
    let tengo = datos.is_some_and(|p| p.tengo);
    let mut textos = div().flex_1().min_w_0().flex().flex_col().child(Texto::new(nombre.to_owned(), tema.texto_fuerte).peso(700));
    if let Some(tipo) = datos.map(|p| p.tipo.clone()).filter(|t| !t.is_empty()) {
        textos = textos.child(Texto::new(tipo, tema.texto_suave).tam(12.5));
    }
    let color_icono = if tengo { VERDE } else { tema.m3_primario };
    let icono = if tengo { i::CHECK_CIRCLE_ROUNDED } else { i::ADD_SHOPPING_CART_ROUNDED };
    let texto = if tengo { "La tengo" } else { "Me falta" };
    let primario = tema.m3_primario;
    let mut accion = div()
        .id(SharedString::from(format!("tengo-{n}")))
        .h(px(32.0))
        .pl(px(12.0))
        .pr(px(16.0))
        .flex()
        .flex_none()
        .items_center()
        .rounded_full()
        .child(Icono::new(icono, color_icono).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta(texto, primario));
    accion = match pintura {
        Some(indice) => {
            accion.cursor_pointer().hover(move |s| s.bg(con_alfa(primario, 0.08))).on_click(cx.listener(move |f, _, _, cx| f.alternar_pintura(indice, cx)))
        }
        None => accion.opacity(0.38),
    };
    div().pb(px(8.0)).flex().items_center().child(muestra_de_pintura(caja, nombre, 34.0)).child(div().w(px(12.0))).child(textos).child(accion)
}

//! Pestaña de códigos QR (`_HouseholdQrTab`), el QR con flores
//! (`_HouseholdFlowerQr`) y su ampliación (`_showHouseholdQr`).

use gpui_kit::{
    canvas, div, fill, point, prelude::*, px, size, uniform_list, AnyElement, App, Bounds, Context, Div, Pixels, Rgba, SharedString, Stateful, Window,
};
use qrcode::{Color, EcLevel, QrCode};
use todo_aplicacion::hogar::texto_qr;
use todo_dominio::hogar::ObjetoHogar;
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::inventario::aviso_vacio;
use super::PantallaHogar;

const ANCHO_MAXIMO: f32 = 560.0;
const ALTO: f32 = 224.0;
const HUECO: f32 = 14.0;
const TINTA: Rgba = argb(0xFF35_422E);
const FONDO: Rgba = argb(0xFFF0_F5E8);
const BORDE: Rgba = argb(0xFFD3_DFC5);
const FLOR_VERDE: Rgba = argb(0xFF8D_A574);
const FLOR_ROSA: Rgba = argb(0xFFB8_8A93);

pub(super) fn vista(p: &mut PantallaHogar, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaHogar>) -> AnyElement {
    if p.datos.read(cx).espacio.objetos_hogar_activos().next().is_none() {
        return aviso_vacio(false, tema).into_any_element();
    }
    div().size_full().flex().flex_col().child(aviso(tema)).child(div().h(px(14.0)).flex_none()).child(rejilla(p, window, cx)).into_any_element()
}

/// «Códigos QR automáticos» con su explicación.
fn aviso(tema: &Tema) -> Div {
    let icono = div()
        .size(px(42.0))
        .flex_none()
        .rounded(px(13.0))
        .bg(con_alfa(tema.acento, 0.16))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(i::QR_CODE_2_ROUNDED, tema.acento));
    let textos =
        div().flex_1().min_w_0().flex().flex_col().child(Texto::new("Códigos QR automáticos", tema.texto_fuerte).peso(800)).child(div().h(px(3.0))).child(
            Texto::new(
                "Cada artículo recibe su QR al crearse y se actualiza con su ficha. Funciona sin internet y no incluye precio, ubicación ni número de serie.",
                tema.texto_suave,
            )
            .alto(1.35),
        );
    div()
        .relative()
        .flex_none()
        .w_full()
        .px(px(18.0))
        .py(px(14.0))
        .bg(tema.panel_alt)
        .rounded(px(18.0))
        .flex()
        .items_center()
        .child(icono)
        .child(div().w(px(14.0)))
        .child(textos)
        .child(borde_de_color(tema.borde_pagina, 18.0))
}

/// `SliverGridDelegateWithMaxCrossAxisExtent`: columnas de 560 como mucho.
fn medidas(ancho: f32) -> (usize, f32) {
    let columnas = ((ancho / (ANCHO_MAXIMO + HUECO)).ceil() as usize).max(1);
    (columnas, ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0))
}

fn rejilla(p: &PantallaHogar, window: &mut Window, cx: &mut Context<PantallaHogar>) -> Div {
    let ancho = f32::from(p.medida_qr.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _) = medidas(ancho);
    let filas = p.datos.read(cx).espacio.objetos_hogar_por_nombre().len().div_ceil(columnas);
    let lista = uniform_list(
        "rejilla-qr",
        filas,
        cx.processor(move |p: &mut PantallaHogar, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t) = medidas(f32::from(p.medida_qr.limites().size.width));
            let objetos: Vec<ObjetoHogar> = p.datos.read(cx).espacio.objetos_hogar_por_nombre().into_iter().cloned().collect();
            rango
                .map(|fila| {
                    let tarjetas = objetos
                        .iter()
                        .skip(fila * columnas)
                        .take(columnas)
                        .enumerate()
                        .map(|(n, o)| div().absolute().top_0().left(px(n as f32 * (ancho_t + HUECO))).child(tarjeta(o, ancho_t, &tema, cx)));
                    div().relative().h(px(ALTO + HUECO)).children(tarjetas)
                })
                .collect()
        }),
    )
    .track_scroll(&p.rejilla_qr)
    .size_full();
    div().relative().flex_1().min_h_0().child(p.medida_qr.capa()).child(lista)
}

/// `_HouseholdQrCard`: nombre, marca y modelo, qué lleva el QR y el QR.
fn tarjeta(o: &ObjetoHogar, ancho: f32, tema: &Tema, cx: &Context<PantallaHogar>) -> Stateful<Div> {
    let textos = textos(o, tema);
    let id = o.id.clone();
    let velo_raton = tema.velo_raton();
    let grupo: SharedString = format!("qr-{}", o.id).into();
    div()
        .id(SharedString::from(format!("tarjeta-qr-{}", o.id)))
        .group(grupo.clone())
        .relative()
        .w(px(ancho))
        .h(px(ALTO))
        .p(px(16.0))
        .bg(tema.panel)
        .rounded(px(18.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(textos)
        .child(div().w(px(14.0)))
        .child(con_flores(&texto_qr(o), 176.0))
        .child(div().absolute().top_0().left_0().size_full().rounded(px(18.0)).group_hover(grupo, move |s| s.bg(velo_raton)))
        .child(borde_de_color(tema.borde_panel, 18.0))
        .on_click(cx.listener(move |p, _, _, cx| p.ver_qr(Some(id.clone()), cx)))
}

/// Columna de textos de la tarjeta QR.
fn textos(o: &ObjetoHogar, tema: &Tema) -> Div {
    let identidad = o.identidad();
    let identidad = if identidad.is_empty() { o.categoria.clone() } else { identidad };
    let (icono, texto) = if o.manual_en_la_web().is_some() { (i::MENU_BOOK_OUTLINED, "Ficha y manual web") } else { (i::QR_CODE_2_ROUNDED, "Ficha básica") };
    let contenido = div()
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.acento).tam(17.0))
        .child(div().w(px(7.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(texto, tema.texto_fuerte).tam(12.0).una_linea()));
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(Texto::new(o.nombre.clone(), tema.texto_fuerte).tam(17.0).peso(800).max_lineas(2))
        .child(div().h(px(5.0)))
        .child(Texto::new(identidad, tema.texto_suave).max_lineas(2))
        .child(div().flex_1())
        .child(contenido)
        .child(div().h(px(10.0)))
        .child(Texto::new("Pulsa para ampliar", tema.texto_fuerte).tam(12.0))
}

/// `_HouseholdFlowerQr`: el QR en blanco sobre un marco verde claro con
/// una flor en dos esquinas.
fn con_flores(texto: &str, tam: f32) -> Div {
    let flor = |color: Rgba| Icono::new(i::LOCAL_FLORIST_ROUNDED, color).tam(21.0);
    div()
        .relative()
        .flex_none()
        .size(px(tam))
        .bg(FONDO)
        .rounded(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(tam - 28.0)).bg(argb(0xFFFF_FFFF)).rounded(px(14.0)).p(px(9.0)).child(codigo(texto)))
        .child(div().absolute().left(px(3.0)).top(px(3.0)).child(flor(FLOR_VERDE)))
        .child(div().absolute().right(px(3.0)).bottom(px(3.0)).child(flor(FLOR_ROSA)))
        .child(borde_de_color(BORDE, 24.0))
}

/// Los módulos del QR (corrección baja, como `qr_flutter`).
fn codigo(texto: &str) -> impl IntoElement {
    let modulos = QrCode::with_error_correction_level(texto.as_bytes(), EcLevel::L).ok().map(|c| (c.width(), c.to_colors()));
    canvas(
        |_, _, _| {},
        move |limites: Bounds<Pixels>, _, window, _| {
            let Some((lado, colores)) = &modulos else { return };
            let celda = f32::from(limites.size.width.min(limites.size.height)) / *lado as f32;
            let origen = limites.origin;
            // Bordes redondeados a píxel: sin rendijas entre módulos.
            let borde = |n: usize| (n as f32 * celda).round();
            for (n, color) in colores.iter().enumerate() {
                if *color != Color::Dark {
                    continue;
                }
                let (x, y) = (n % lado, n / lado);
                let (x0, y0, x1, y1) = (borde(x), borde(y), borde(x + 1), borde(y + 1));
                let caja = Bounds { origin: point(origen.x + px(x0), origen.y + px(y0)), size: size(px(x1 - x0), px(y1 - y0)) };
                window.paint_quad(fill(caja, TINTA));
            }
        },
    )
    .size_full()
}

/// El QR de 340 con «Cerrar».
pub(super) fn ampliado(p: &PantallaHogar, id: &str, tema: &Tema, cx: &Context<PantallaHogar>) -> Option<Dialogo> {
    let objeto = p.datos.read(cx).espacio.objeto_hogar(id)?;
    let contenido = div()
        .flex()
        .flex_col()
        .items_center()
        .child(con_flores(&texto_qr(objeto), 340.0))
        .child(div().h(px(16.0)))
        .child(Texto::new("Escanea este código para consultar la ficha básica del artículo.", tema.m3_variante).centrado());
    let cerrar = boton::relleno_de_color("cerrar-qr", "Cerrar", tema.acento, if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) })
        .on_click(cx.listener(|p, _, _, cx| p.ver_qr(None, cx)));
    let yo = cx.weak_entity();
    let al_cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.ver_qr(None, cx));
    };
    Some(Dialogo::new(objeto.nombre.clone(), contenido, al_cerrar).accion(cerrar).prioridad(30))
}

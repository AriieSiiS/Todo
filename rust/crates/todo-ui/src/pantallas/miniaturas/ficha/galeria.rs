//! Pestaña Galería (`_MiniGaleriaTab` y `_MiniMosaico`): tus fotos y la
//! referencia oficial.

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, px, AnyElement, Context, Div, ObjectFit, SharedString};
use todo_dominio::miniaturas::CajaMiniaturas;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::fotos::Origen;
use super::Ficha;
use crate::pantallas::miniaturas::comun::{girando, imagen, BLANCO, ESCENARIO_OSCURO};

const ANCHO_MAXIMO: f32 = 260.0;
const HUECO: f32 = 12.0;

pub(super) fn vista(f: &Ficha, caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> AnyElement {
    let cabecera = cabecera(f, caja.fotos.len(), tema, cx);
    let ancho = f32::from(f.heroe.limites().size.width);
    let mut lista = div().id("galeria").size_full().overflow_y_scroll().flex().flex_col().child(cabecera).child(div().h(px(12.0)).flex_none());
    lista = if caja.fotos.is_empty() {
        lista.child(vacia(f.importando, tema, cx))
    } else {
        let rutas: Vec<String> = caja.fotos.iter().map(|p| if p.miniatura.is_empty() { p.imagen.clone() } else { p.miniatura.clone() }).collect();
        let pies: Vec<String> = caja.fotos.iter().map(|p| p.pie.clone()).collect();
        lista.child(mosaico(&rutas, &pies, ancho, Origen::Propias, cx))
    };
    let mut oficiales = caja.galeria.clone();
    if !caja.imagen.is_empty() {
        oficiales.push(caja.imagen.clone());
    }
    if !oficiales.is_empty() {
        let titulo = div()
            .flex()
            .items_center()
            .child(Texto::titulo_medio("Referencia oficial", tema.texto_fuerte))
            .child(div().w(px(10.0)))
            .child(Texto::new("Pintadas por Games Workshop", tema.texto_suave).una_linea());
        lista = lista.child(div().h(px(24.0)).flex_none()).child(titulo).child(div().h(px(12.0)).flex_none()).child(mosaico(
            &oficiales,
            &[],
            ancho,
            Origen::Oficiales,
            cx,
        ));
    }
    lista.into_any_element()
}

/// «Tus miniaturas», cuántas hay y «Añadir fotos».
fn cabecera(f: &Ficha, n: usize, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let cuantas = if n == 0 { "Aún no hay fotos".to_owned() } else { format!("{n} {}", if n == 1 { "foto" } else { "fotos" }) };
    let mut anadir = boton::relleno_con_icono("anadir-fotos", i::ADD_A_PHOTO_ROUNDED, "Añadir fotos", tema);
    anadir = if f.importando { anadir.opacity(0.38) } else { anadir.on_click(cx.listener(|f, _, _, cx| f.anadir_fotos(cx))) };
    div()
        .flex()
        .items_center()
        .child(Texto::titulo_medio("Tus miniaturas", tema.texto_fuerte))
        .child(div().w(px(10.0)))
        .child(Texto::new(cuantas, tema.texto_suave).una_linea())
        .child(div().flex_1())
        .when(f.importando, |d| d.child(div().pr(px(12.0)).child(girando(18.0, 2.0, tema.m3_primario))))
        .child(anadir)
}

/// Recuadro para añadir la primera foto.
fn vacia(importando: bool, tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::PHOTO_CAMERA_OUTLINED, tema.texto_suave).tam(38.0))
        .child(div().h(px(8.0)))
        .child(Texto::new("Cuando las termines, añade aquí tus fotos.", tema.texto_suave));
    let tinta = tema.texto_fuerte;
    let fondo = con_alfa(tema.panel_alt, 0.5);
    div()
        .id("galeria-vacia")
        .relative()
        .h(px(150.0))
        .flex_none()
        .rounded(px(22.0))
        .bg(fondo)
        .flex()
        .items_center()
        .justify_center()
        .child(todo_ui_kit::borde::anillo(tema.borde_panel, 1.5, 22.0))
        .child(columna)
        .when(!importando, |d| {
            d.cursor_pointer().hover(move |s| s.bg(todo_ui_kit::tema::velo(fondo, tinta))).on_click(cx.listener(|f, _, _, cx| f.anadir_fotos(cx)))
        })
}

/// Rejilla de cuadrados de 260 como mucho con su pie abajo.
fn mosaico(rutas: &[String], pies: &[String], ancho: f32, origen: Origen, cx: &mut Context<Ficha>) -> Div {
    let (id, fondo_blanco) = if origen == Origen::Oficiales { ("oficial", true) } else { ("propia", false) };
    let columnas = (((ancho + HUECO) / (ANCHO_MAXIMO + HUECO)).ceil() as usize).max(1);
    let lado = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    let celdas: Vec<_> = rutas
        .iter()
        .enumerate()
        .map(|(n, ruta)| {
            let pie = pies.get(n).filter(|p| !p.is_empty()).map(|p| pie(p));
            div()
                .id(SharedString::from(format!("{id}-{n}")))
                .absolute()
                .top_0()
                .left(px((n % columnas) as f32 * (lado + HUECO)))
                .size(px(lado))
                .rounded(px(20.0))
                .overflow_hidden()
                .bg(if fondo_blanco { BLANCO } else { ESCENARIO_OSCURO })
                .cursor_pointer()
                .child(div().absolute().top_0().left_0().size_full().rounded(px(20.0)).overflow_hidden().child(imagen(ruta, ObjectFit::Cover)))
                .children(pie.map(|p| p.rounded_b(px(20.0))))
                .on_click(cx.listener(move |f, _, window, cx| f.ver_fotos(origen, n, window, cx)))
        })
        .collect();
    let mut filas = div().flex().flex_col().flex_none().gap(px(HUECO));
    let mut resto = celdas.into_iter();
    loop {
        let fila: Vec<_> = resto.by_ref().take(columnas).collect();
        if fila.is_empty() {
            break;
        }
        filas = filas.child(div().relative().h(px(lado)).children(fila));
    }
    filas
}

/// Pie sobre un degradado oscuro, abajo de la foto.
fn pie(texto: &str) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .p(px(10.0))
        .bg(linear_gradient(180.0, linear_color_stop(argb(0x0000_0000), 0.0), linear_color_stop(argb(0xCC00_0000), 1.0)))
        .child(Texto::new(texto.to_owned(), BLANCO).tam(12.5).max_lineas(2))
}

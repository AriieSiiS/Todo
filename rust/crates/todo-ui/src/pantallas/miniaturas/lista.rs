//! Lista de cajas: cifras, filtros por estado, la rejilla de tarjetas y el
//! pie (`_MiniaturesPageState.build`, `_MiniStat`, `_MiniKitCard`).

use gpui_kit::{div, linear_color_stop, linear_gradient, point, prelude::*, px, BoxShadow, Context, Div, MouseButton, MouseDownEvent, Stateful};
use todo_dominio::miniaturas::{CajaMiniaturas, EstadoMiniatura};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::{argb, con_alfa, hsla};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, pastilla, Tema};

use super::comun::{anillo, barra_figuras, chip_estado_oscuro, color_hex, imagen_cubre, muestra, BLANCO, ESCENARIO_OSCURO, ORO, VERDE};
use super::PantallaMiniaturas;

const ANCHO_MAXIMO: f32 = 330.0;
const HUECO: f32 = 18.0;
const PROPORCION: f32 = 0.7;

/// Cajas ordenadas por nombre.
fn ordenadas(p: &PantallaMiniaturas, cx: &Context<PantallaMiniaturas>) -> Vec<CajaMiniaturas> {
    let mut cajas = p.datos.read(cx).espacio.estado.miniaturas.clone();
    cajas.sort_by_key(|c| c.nombre.to_lowercase());
    cajas
}

pub(super) fn vista(p: &PantallaMiniaturas, tema: &Tema, cx: &mut Context<PantallaMiniaturas>) -> Div {
    let cajas = ordenadas(p, cx);
    if cajas.is_empty() {
        return div().flex_1().min_h_0().child(vacio(tema, cx));
    }
    let visibles: Vec<&CajaMiniaturas> = cajas.iter().filter(|c| p.filtro.is_none_or(|f| c.estado() == f)).collect();
    let pie = Texto::new("Pulsa una caja para ver su montaje, su guía de pintura y el modelo 3D.", tema.texto_suave).tam(12.5);
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(cifras(&cajas, tema))
        .child(div().h(px(16.0)).flex_none())
        .child(filtros(p, &cajas, tema, cx))
        .child(div().h(px(18.0)).flex_none())
        .child(div().flex_1().min_h_0().relative().child(p.medida.capa()).child(rejilla(p, &visibles, tema, cx)))
        .child(div().pt(px(8.0)).flex_none().child(pie))
}

/// `_MiniStat` × 4.
fn cifras(cajas: &[CajaMiniaturas], tema: &Tema) -> Div {
    let figuras: usize = cajas.iter().map(|c| c.figuras.len()).sum();
    let terminadas: usize = cajas.iter().map(CajaMiniaturas::terminadas).sum();
    let mut nombres: Vec<&str> = cajas.iter().flat_map(|c| c.pinturas.iter().map(|p| p.nombre.as_str())).collect();
    nombres.sort_unstable();
    nombres.dedup();
    let mut tengo: Vec<&str> = cajas.iter().flat_map(|c| c.pinturas.iter().filter(|p| p.tengo).map(|p| p.nombre.as_str())).collect();
    tengo.sort_unstable();
    tengo.dedup();
    let n = cajas.len();
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .flex_none()
        .child(cifra(i::INVENTORY_2_ROUNDED, n.to_string(), if n == 1 { "caja" } else { "cajas" }, tema.acento, tema))
        .child(cifra(i::SHIELD_ROUNDED, figuras.to_string(), "figuras", tema.acento, tema))
        .child(cifra(i::VERIFIED_ROUNDED, terminadas.to_string(), if terminadas == 1 { "terminada" } else { "terminadas" }, VERDE, tema))
        .child(cifra(i::PALETTE_ROUNDED, format!("{}/{}", tengo.len(), nombres.len()), "pinturas que tienes", ORO, tema))
}

fn cifra(icono: char, valor: String, etiqueta: &'static str, tono: gpui_kit::Rgba, tema: &Tema) -> Div {
    let cuadro = div()
        .size(px(36.0))
        .flex_none()
        .rounded(px(12.0))
        .bg(con_alfa(tono, 0.16))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(icono, tono).tam(19.0));
    div()
        .relative()
        .flex()
        .items_center()
        // 12, 10 y 18 de relleno más el borde, que ocupa sitio.
        .pl(px(13.0))
        .pr(px(19.0))
        .py(px(11.0))
        .rounded(px(18.0))
        .bg(tema.panel)
        .child(todo_ui_kit::superficie::borde(tema, 18.0))
        .child(cuadro)
        .child(div().w(px(11.0)))
        .child(Texto::new(valor, tema.texto_fuerte).tam(20.0).peso(800).una_linea())
        .child(div().w(px(7.0)))
        .child(Texto::new(etiqueta, tema.texto_suave).una_linea())
}

/// «Todas» y una pastilla por cada estado que tenga alguna caja.
fn filtros(p: &PantallaMiniaturas, cajas: &[CajaMiniaturas], tema: &Tema, cx: &mut Context<PantallaMiniaturas>) -> Div {
    let todas = pastilla::filtro("mini-todas", "Todas", None, p.filtro.is_none(), tema).on_click(cx.listener(|p, _, _, cx| {
        p.filtro = None;
        cx.notify();
    }));
    let estados = EstadoMiniatura::TODOS.iter().copied().filter(|e| cajas.iter().any(|c| c.estado() == *e)).map(|estado| {
        let id = format!("mini-filtro-{}", estado.texto());
        pastilla::filtro(id, estado.plural(), Some(super::comun::icono_estado(estado)), p.filtro == Some(estado), tema).on_click(cx.listener(
            move |p, _, _, cx| {
                p.filtro = if p.filtro == Some(estado) { None } else { Some(estado) };
                cx.notify();
            },
        ))
    });
    div().flex().flex_wrap().gap(px(8.0)).flex_none().child(todas).children(estados)
}

/// Rejilla con columnas de 330 como mucho, 18 de hueco y proporción 0,7.
fn rejilla(p: &PantallaMiniaturas, cajas: &[&CajaMiniaturas], tema: &Tema, cx: &mut Context<PantallaMiniaturas>) -> Stateful<Div> {
    let ancho = f32::from(p.medida.limites().size.width);
    let columnas = (((ancho + HUECO) / (ANCHO_MAXIMO + HUECO)).ceil() as usize).max(1);
    let ancho_t = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    let alto_t = ancho_t / PROPORCION;
    let filas = cajas.chunks(columnas).map(|fila| {
        let tarjetas = fila.iter().enumerate().map(|(n, caja)| {
            div().absolute().top_0().left(px(n as f32 * (ancho_t + HUECO))).w(px(ancho_t)).h(px(alto_t)).child(tarjeta(caja, (ancho_t, alto_t), tema, cx))
        });
        div().relative().flex_none().h(px(alto_t)).children(tarjetas)
    });
    div().id("rejilla-miniaturas").absolute().top_0().left_0().size_full().overflow_y_scroll().flex().flex_col().gap(px(HUECO)).children(filas)
}

/// Sombra de `Material` con elevación 3 o 10 (`Colors.black54`).
fn sombra(elevacion: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: hsla(argb(0x5C00_0000)),
        offset: point(px(0.0), px(elevacion * 0.75)),
        blur_radius: px(elevacion * 2.0),
        spread_radius: px(0.0),
        inset: false,
    }]
}

/// `_MiniKitCard`: la portada con el estado, el anillo de figuras pintadas,
/// el nombre, los colores de la guía y la barra de figuras. Al pasar el
/// ratón crece un 2 % y se eleva.
fn tarjeta(caja: &CajaMiniaturas, tam: (f32, f32), tema: &Tema, cx: &mut Context<PantallaMiniaturas>) -> Stateful<Div> {
    let total = caja.figuras.len();
    let pintadas = caja.terminadas();
    let valor = if total == 0 { 0.0 } else { pintadas as f32 / total as f32 };
    let (abrir, menu) = (caja.id.clone(), caja.id.clone());
    let crece = 0.01;
    div()
        .id(gpui_kit::SharedString::from(format!("caja-{}", caja.id)))
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(px(26.0))
        .bg(ESCENARIO_OSCURO)
        .overflow_hidden()
        .shadow(sombra(3.0))
        .cursor_pointer()
        .hover(move |s| s.shadow(sombra(10.0)).top(gpui_kit::relative(-crece)).left(gpui_kit::relative(-crece)).size(gpui_kit::relative(1.0 + 2.0 * crece)))
        .child(div().absolute().top_0().left_0().size_full().rounded(px(26.0)).overflow_hidden().child(imagen_cubre(
            caja.imagen_portada(),
            tam,
            (0.0, -1.0),
            26.0,
        )))
        .child(velo())
        .child(div().absolute().top(px(14.0)).left(px(14.0)).child(chip_estado_oscuro(caja.estado(), tema)))
        .child(div().absolute().top(px(10.0)).right(px(12.0)).child(anillo(valor, format!("{pintadas}/{total}"))))
        .child(textos(caja, tema))
        .on_click(cx.listener(move |p, _, window, cx| p.abrir(&abrir, window, cx)))
        .on_mouse_down(MouseButton::Right, cx.listener(move |p, ev: &MouseDownEvent, _, cx| p.abrir_menu(&menu, ev.position, cx)))
}

/// Degradado vertical: transparente hasta el 42 %, CC al 72 % y F2 al final.
fn velo() -> Div {
    let tramo = |desde: u32, hasta: u32, parte: f32| {
        div().w_full().h(gpui_kit::relative(parte)).flex_none().bg(linear_gradient(
            180.0,
            linear_color_stop(argb(desde), 0.0),
            linear_color_stop(argb(hasta), 1.0),
        ))
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .flex_col()
        .child(div().w_full().h(gpui_kit::relative(0.42)).flex_none())
        .child(tramo(0x000E_0B09, 0xCC0E_0B09, 0.30))
        .child(tramo(0xCC0E_0B09, 0xF20E_0B09, 0.28).rounded_b(px(26.0)))
}

/// Nombre, facción y juego, los colores de la guía y la barra de figuras.
fn textos(caja: &CajaMiniaturas, tema: &Tema) -> Div {
    let subtitulo = [caja.faccion.as_str(), caja.juego.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    let mut colores: Vec<&str> = Vec::new();
    for p in caja.pinturas.iter().filter(|p| !p.color.is_empty() && p.tipo != "Barniz") {
        if !colores.contains(&p.color.as_str()) && colores.len() < 9 {
            colores.push(&p.color);
        }
    }
    let mut texto = div()
        .absolute()
        .left(px(18.0))
        .right(px(18.0))
        .bottom(px(18.0))
        .flex()
        .flex_col()
        .child(Texto::new(caja.nombre.clone(), BLANCO).tam(21.0).alto(1.1).peso(800).max_lineas(2));
    if !subtitulo.is_empty() {
        texto = texto.child(div().h(px(4.0))).child(Texto::new(subtitulo, con_alfa(BLANCO, 0.72)).tam(13.0).una_linea());
    }
    if !colores.is_empty() {
        let fila = div().flex().children(colores.iter().map(|c| div().pr(px(5.0)).child(muestra(color_hex(c), 17.0, false))));
        texto = texto.child(div().h(px(12.0))).child(fila);
    }
    texto.child(div().h(px(12.0))).child(barra_figuras(caja, 6.0, tema))
}

/// `_MiniEmpty`.
fn vacio(tema: &Tema, cx: &mut Context<PantallaMiniaturas>) -> Div {
    let anadir = boton::texto_con_icono("mini-vacia-anadir", i::ADD_ROUNDED, "Añadir caja", tema)
        .on_click(cx.listener(|p, _, window, cx| p.abrir_editor(None, window, cx)));
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::SHIELD_OUTLINED, tema.texto_suave).tam(46.0))
        .child(div().h(px(12.0)))
        .child(Texto::titulo_medio("Todavía no hay miniaturas", tema.texto_fuerte))
        .child(div().h(px(6.0)))
        .child(Texto::new("Añade una caja para seguir su montaje, su pintura y tus fotos.", tema.texto_suave))
        .child(div().h(px(14.0)))
        .child(anadir);
    div().size_full().flex().items_center().justify_center().child(columna)
}

//! Rejilla de Compras: `_ShoppingCard`, `_ShoppingFolderCard` y el aviso
//! sin compras. Columnas de al menos 260, proporción 0,78 y 14 de hueco.

use gpui_kit::{div, prelude::*, px, uniform_list, AnyElement, Context, Div, MouseButton, MouseDownEvent, ObjectFit, SharedString, Stateful, Window};
use todo_almacen::rutas::archivo_de;
use todo_aplicacion::compras::{dinero, Casilla};
use todo_dominio::compras::ArticuloCompra;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{MenuCompra, PantallaCompras, SECCION};
use crate::pantallas::ropa::imagen::en_hueco;

const ANCHO_MINIMO: f32 = 260.0;
const PROPORCION: f32 = 0.78;
const HUECO: f32 = 14.0;
const RADIO: f32 = 18.0;

/// Columnas y tamaño de tarjeta para el ancho medido.
fn medidas(ancho: f32) -> (usize, f32, f32) {
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).max(1);
    let ancho_tarjeta = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    (columnas, ancho_tarjeta, ancho_tarjeta / PROPORCION)
}

/// Rejilla perezosa: solo se dibujan las filas que se ven.
pub(super) fn rejilla(p: &PantallaCompras, cuantas: usize, window: &mut Window, cx: &mut Context<PantallaCompras>) -> Div {
    let ancho = f32::from(p.medida.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _, _) = medidas(ancho);
    let lista = uniform_list(
        "rejilla-compras",
        cuantas.div_ceil(columnas),
        cx.processor(move |p: &mut PantallaCompras, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t, alto_t) = medidas(f32::from(p.medida.limites().size.width));
            let casillas = p.casillas(cx);
            rango
                .map(|fila| {
                    let tarjetas = casillas.iter().skip(fila * columnas).take(columnas).enumerate().filter_map(|(n, c)| {
                        let x = n as f32 * (ancho_t + HUECO);
                        let tarjeta = casilla(p, c, &tema, cx)?;
                        Some(div().absolute().top_0().left(px(x)).w(px(ancho_t)).h(px(alto_t)).child(tarjeta))
                    });
                    div().relative().h(px(alto_t + HUECO)).children(tarjetas)
                })
                .collect()
        }),
    )
    .track_scroll(&p.rejilla)
    .size_full();
    div().relative().size_full().child(p.medida.capa()).child(lista)
}

fn casilla(p: &PantallaCompras, c: &Casilla, tema: &Tema, cx: &Context<PantallaCompras>) -> Option<AnyElement> {
    let espacio = &p.datos.read(cx).espacio;
    match c {
        Casilla::Articulo(id) => Some(tarjeta(espacio.compra(id)?, tema, cx).into_any_element()),
        Casilla::Carpeta { categoria, subcategoria, ids } => {
            let articulos: Vec<ArticuloCompra> = ids.iter().filter_map(|id| espacio.compra(id).cloned()).collect();
            Some(carpeta((categoria, subcategoria), &articulos, tema, cx)?.into_any_element())
        }
    }
}

/// `_ShoppingImage`: la imagen entera sobre `panelAlt`, o la bolsa de 58.
pub(super) fn imagen(a: &ArticuloCompra, miniatura: bool, tema: &Tema) -> Div {
    let ruta = if miniatura { a.ruta_miniatura() } else { &a.imagen };
    let reserva = *tema;
    let dibujo = match archivo_de(SECCION, ruta) {
        Some(ruta) => {
            en_hueco(nitida(ruta).object_fit(ObjectFit::Contain).with_fallback(move || bolsa(&reserva).into_any_element()).into_element()).into_any_element()
        }
        None => bolsa(tema).into_any_element(),
    };
    div().size_full().bg(tema.panel_alt).child(dibujo)
}

fn bolsa(tema: &Tema) -> Div {
    div().size_full().flex().items_center().justify_center().child(Icono::new(i::SHOPPING_BAG_OUTLINED, tema.texto_suave).tam(58.0))
}

/// La categoría en una pastilla negra arriba a la izquierda (hasta 52 del borde derecho).
fn insignia(texto: &str) -> Div {
    let pastilla = div()
        .px(px(9.0))
        .py(px(5.0))
        .rounded_full()
        .bg(con_alfa(argb(0xFF00_0000), 0.64))
        .child(Texto::new(texto.to_owned(), argb(0xFFFF_FFFF)).tam(11.0).peso(700).alto_natural().una_linea());
    div().absolute().top(px(10.0)).left(px(10.0)).right(px(52.0)).flex().child(div().min_w_0().child(pastilla))
}

/// Imagen con su insignia y lo de la esquina, recortada arriba.
fn foto(a: &ArticuloCompra, categoria: &str, esquina: impl IntoElement, tema: &Tema) -> Div {
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .rounded_t(px(RADIO))
        .overflow_hidden()
        .child(imagen(a, true, tema))
        .child(insignia(categoria))
        .child(div().absolute().top(px(8.0)).right(px(8.0)).child(esquina))
}

/// Marco de la tarjeta: fondo, radio, velo del ratón y borde.
fn marco(id: String, contenido: [Div; 2], tema: &Tema) -> Stateful<Div> {
    let velo = tema.velo_raton();
    let grupo: SharedString = format!("tarjeta-{id}").into();
    let [arriba, abajo] = contenido;
    div()
        .id(SharedString::from(id))
        .group(grupo.clone())
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(RADIO))
        .cursor_pointer()
        .child(arriba)
        .child(abajo)
        .child(div().absolute().top_0().left_0().size_full().rounded(px(RADIO)).group_hover(grupo, move |s| s.bg(velo)))
        .child(borde_de_color(tema.borde_panel, RADIO))
}

/// Precio de referencia, opciones o «Precio por anotar».
fn precio(a: &ArticuloCompra) -> String {
    match a.precio_referencia {
        Some(p) => dinero(p),
        None if a.ofertas.is_empty() => "Precio por anotar".into(),
        None => format!("{} opciones de compra", a.ofertas.len()),
    }
}

fn tarjeta(a: &ArticuloCompra, tema: &Tema, cx: &Context<PantallaCompras>) -> Stateful<Div> {
    let id = a.id.clone();
    let estrella = boton::de_icono_tam(format!("estrella-{}", a.id), if a.prioritaria { i::STAR_ROUNDED } else { i::STAR_OUTLINE_ROUNDED }, tema.acento, 18.0)
        .size(px(32.0))
        .on_click(cx.listener(move |p, _, _, cx| {
            cx.stop_propagation();
            p.cambiar(cx, |e| e.alternar_prioridad_compra(&id));
        }));
    // El fondo va debajo, para que el velo del ratón se sume a él.
    let estrella = div().rounded_full().bg(con_alfa(tema.panel, 0.95)).child(estrella);
    let detalle = [a.tienda.as_str(), &a.subcategoria].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
    let objetivo = a.precio_objetivo.map_or_else(|| "Sin precio objetivo".to_owned(), |p| format!("Objetivo: {}", dinero(p)));
    let estado = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::new(a.estado.nombre(), tema.texto_suave).tam(12.0)))
        .children((!a.enlace.is_empty()).then(|| Icono::new(i::LINK_ROUNDED, tema.texto_fuerte).tam(18.0)));
    let textos = div()
        .flex_none()
        .p(px(13.0))
        .flex()
        .flex_col()
        .child(Texto::new(a.nombre.clone(), tema.texto_fuerte).peso(800).max_lineas(2))
        .child(div().h(px(4.0)))
        .child(Texto::new(detalle, tema.texto_suave).tam(12.0).una_linea())
        .child(div().h(px(9.0)))
        .child(Texto::new(precio(a), tema.texto_fuerte).tam(13.0).peso(700).una_linea())
        .child(Texto::new(objetivo, tema.texto_suave).tam(12.0).una_linea())
        .child(div().h(px(8.0)))
        .child(estado);
    let (abrir, menu) = (a.id.clone(), a.id.clone());
    marco(format!("compra-{}", a.id), [foto(a, &a.categoria, estrella, tema), textos], tema)
        .on_click(cx.listener(move |p, _, _, cx| p.abrir_ficha(&abrir, cx)))
        .on_mouse_down(MouseButton::Right, cx.listener(move |p, ev: &MouseDownEvent, _, cx| p.abrir_menu(MenuCompra::Articulo(menu.clone()), ev.position, cx)))
}

/// Pie de una carpeta: nombre, cuántos productos y «Ver opciones».
fn textos_carpeta(nombre: &str, cuantos: usize, tema: &Tema) -> Div {
    let titulo = div()
        .flex()
        .items_center()
        .child(Icono::new(i::FOLDER_OUTLINED, tema.acento).tam(20.0))
        .child(div().w(px(8.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(nombre.to_owned(), tema.texto_fuerte).peso(800).max_lineas(2)));
    let opciones = div()
        .flex()
        .items_center()
        .child(div().flex_1().child(Texto::new("Ver opciones", tema.acento).tam(13.0)))
        .child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.acento).tam(20.0));
    div()
        .flex_none()
        .p(px(13.0))
        .flex()
        .flex_col()
        .child(titulo)
        .child(div().h(px(6.0)))
        .child(Texto::new(format!("{cuantos} {}", if cuantos == 1 { "producto" } else { "productos" }), tema.texto_suave).tam(12.0))
        .child(div().h(px(10.0)))
        .child(opciones)
}

fn carpeta((categoria, sub): (&String, &String), articulos: &[ArticuloCompra], tema: &Tema, cx: &Context<PantallaCompras>) -> Option<Stateful<Div>> {
    let portada = articulos.iter().find(|a| !a.imagen.is_empty()).or(articulos.first())?;
    let clave = (categoria.clone(), sub.clone());
    let (abrir, menu, boton_menu) = (clave.clone(), clave.clone(), clave);
    let mas = boton::de_icono(format!("mas-carpeta-{categoria}-{sub}"), i::MORE_HORIZ_ROUNDED, tema.m3_variante).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |p, ev: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            p.abrir_menu(MenuCompra::Carpeta(boton_menu.0.clone(), boton_menu.1.clone()), ev.position, cx);
        }),
    );
    let mas = div().rounded_full().bg(tema.panel).child(mas);
    let textos = textos_carpeta(if sub.is_empty() { categoria } else { sub }, articulos.len(), tema);
    let tarjeta = marco(format!("carpeta-{categoria}-{sub}"), [foto(portada, categoria, mas, tema), textos], tema)
        .on_click(cx.listener(move |p, _, _, cx| {
            p.carpeta = Some(abrir.clone());
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |p, ev: &MouseDownEvent, _, cx| p.abrir_menu(MenuCompra::Carpeta(menu.0.clone(), menu.1.clone()), ev.position, cx)),
        );
    Some(tarjeta)
}

/// Sin compras o sin resultados: el marcador, el título y «Añadir a compras».
pub(super) fn vacio(hay: bool, tema: &Tema, cx: &Context<PantallaCompras>) -> Div {
    let titulo = if hay { "No hay compras con estos filtros" } else { "Tu próxima compra empieza aquí" };
    let anadir = boton::relleno_con_icono("compras-vacio-anadir", i::ADD_ROUNDED, "Añadir a compras", tema)
        .on_click(cx.listener(|p, _, window, cx| p.abrir_editor(None, window, cx)));
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::BOOKMARK_BORDER_ROUNDED, tema.texto_fuerte).tam(44.0))
        .child(div().h(px(12.0)))
        .child(Texto::new(titulo, tema.texto_fuerte).tam(18.0).peso(700))
        .child(div().h(px(8.0)))
        .child(anadir);
    div().size_full().flex().items_center().justify_center().child(columna)
}

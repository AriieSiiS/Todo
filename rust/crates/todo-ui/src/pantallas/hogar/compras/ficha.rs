//! Ficha de compra (`_showShoppingDetail` y `_ShoppingDetailPanel`), los
//! menús de tarjeta y carpeta y «Eliminar compra».

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Stateful, Window};
use todo_aplicacion::compras::{dinero, enlace_valido};
use todo_dominio::compras::ArticuloCompra;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Menu, Opcion};
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{rejilla, MenuCompra, PantallaCompras};

const ANCHO: f32 = 1040.0;
const ALTO: f32 = 760.0;
const ANCHO_DATOS: f32 = 410.0;
const PRIORIDAD: usize = 10;

pub(super) fn dialogo(p: &PantallaCompras, id: &str, tema: &Tema, window: &Window, cx: &Context<PantallaCompras>) -> Option<AnyElement> {
    let a = p.datos.read(cx).espacio.compra(id)?.clone();
    let dibujo = p.visor.dibujar("zoom-compra", rejilla::imagen(&a, false, tema));
    // Los hijos no se recortan con las esquinas del panel: cada uno lleva las suyas.
    let foto = div().flex_1().h_full().rounded_l(px(28.0)).overflow_hidden().child(dibujo);
    let fila = div().size_full().flex().child(foto).child(datos(p, &a, tema, cx));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_ficha(cx));
    });
    Some(dialogo::libre("ficha-compra", (ANCHO, ALTO), fila, (cerrar, PRIORIDAD)).dibujar(window, cx))
}

/// Datos de la ficha, en el orden de Flutter.
fn filas(a: &ArticuloCompra) -> Vec<(&'static str, String)> {
    let mut filas = vec![("Categoría", a.categoria.clone())];
    if !a.subcategoria.is_empty() {
        filas.push(("Subcategoría", a.subcategoria.clone()));
    }
    if !a.tienda.is_empty() {
        filas.push(("Tienda", a.tienda.clone()));
    }
    filas.push(("Estado", a.estado.nombre().to_owned()));
    if a.prioritaria {
        filas.push(("Prioridad", "Prioritaria".to_owned()));
    }
    filas
}

/// Etiqueta de 12 en gris y el valor en 600 (`_ShoppingPrice` y los datos).
fn dato(etiqueta: &'static str, valor: String, tema: &Tema) -> Div {
    div()
        .flex()
        .flex_col()
        .child(Texto::new(etiqueta, tema.texto_suave).tam(12.0))
        .child(div().h(px(2.0)))
        .child(Texto::new(valor, tema.texto_fuerte).peso(600))
}

/// «Notas» o «Investigación y comparativas» con su texto.
fn bloque(titulo: &'static str, texto: &str, tema: &Tema) -> Option<Div> {
    (!texto.is_empty()).then(|| {
        div()
            .pt(px(20.0))
            .flex()
            .flex_col()
            .child(Texto::new(titulo, tema.texto_suave).tam(12.0).peso(600))
            .child(div().h(px(6.0)))
            .child(Texto::new(texto.to_owned(), tema.texto_fuerte).alto(1.45))
    })
}

fn lista(a: &ArticuloCompra, tema: &Tema) -> Stateful<Div> {
    let sin = |v: Option<f64>| v.map_or_else(|| "Sin anotar".to_owned(), dinero);
    let precios = div()
        .flex()
        .items_start()
        .child(div().flex_1().child(dato("Precio de referencia", sin(a.precio_referencia), tema)))
        .child(div().w(px(16.0)))
        .child(div().flex_1().child(dato("Me gustaría pagar", sin(a.precio_objetivo), tema)));
    let datos = filas(a).into_iter().map(|(e, v)| dato(e, v, tema).pb(px(11.0)));
    div()
        .id("datos-compra")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .pb(px(24.0))
        .flex()
        .flex_col()
        .children(datos)
        .child(div().h(px(4.0)))
        .child(precios)
        .child(div().h(px(8.0)))
        .child(Texto::new("La referencia y el objetivo se anotan manualmente.", tema.texto_suave).tam(12.0))
        .children(bloque("Notas", &a.notas, tema))
        .children(bloque("Investigación y comparativas", &a.investigacion, tema))
}

fn datos(p: &PantallaCompras, a: &ArticuloCompra, tema: &Tema, cx: &Context<PantallaCompras>) -> Div {
    let mas = boton::de_icono("mas-compra", i::MORE_HORIZ_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| {
        p.menu_ficha = true;
        cx.notify();
    }));
    let mas = div().relative().child(mas).child(p.boton_mas.capa());
    let cerrar = boton::de_icono("cerrar-ficha-compra", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_ficha(cx)));
    let arriba = div().flex().items_center().child(div().flex_1().child(Texto::cuerpo("Ficha de compra", tema.texto_suave))).child(mas).child(cerrar);
    div()
        .w(px(ANCHO_DATOS))
        .flex_none()
        .h_full()
        .bg(tema.panel)
        .rounded_r(px(28.0))
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(arriba)
        .child(Texto::titular_pequeno(a.nombre.clone(), tema.m3_sobre_menu))
        .child(div().h(px(14.0)))
        .child(lista(a, tema))
        .child(divisor(tema))
        .child(div().h(px(16.0)))
        .children(enlace(a, tema, cx))
        .child(botones(a, tema, cx))
}

/// «Abrir enlace de origen» (`FilledButton.tonalIcon`), si es web.
fn enlace(a: &ArticuloCompra, tema: &Tema, cx: &Context<PantallaCompras>) -> Option<Div> {
    let url = a.enlace.trim().to_owned();
    if !enlace_valido(&url) {
        return None;
    }
    let boton = boton::tonal("abrir-enlace-compra", tema.m3_tonal)
        .h(px(40.0))
        .rounded(px(20.0))
        .w_full()
        .justify_center()
        .child(Icono::new(i::OPEN_IN_NEW_ROUNDED, tema.m3_sobre_tonal).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta("Abrir enlace de origen", tema.m3_sobre_tonal))
        .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)));
    Some(div().pb(px(12.0)).child(boton))
}

/// «Comprado» o «Pendiente» y «Editar».
fn botones(a: &ArticuloCompra, tema: &Tema, cx: &Context<PantallaCompras>) -> Div {
    let (icono, texto) = if a.comprado() { (i::UNDO_ROUNDED, "Pendiente") } else { (i::CHECK_ROUNDED, "Comprado") };
    let id = a.id.clone();
    let estado = ancho(boton::contorno_con_icono("estado-compra", icono, texto, tema)).on_click(cx.listener(move |p, _, _, cx| {
        p.cambiar(cx, |e| e.alternar_comprado(&id));
    }));
    let id = a.id.clone();
    let editar = ancho(boton::relleno_con_icono("editar-compra", i::EDIT_ROUNDED, "Editar", tema))
        .on_click(cx.listener(move |p, _, window, cx| p.abrir_editor(Some(id.clone()), window, cx)));
    div().flex().child(estado).child(div().w(px(12.0))).child(editar)
}

/// Botón que ocupa su parte de la fila (`Expanded`).
fn ancho(b: Stateful<Div>) -> Stateful<Div> {
    b.flex_1().flex_shrink(1.0).min_w_0()
}

/// Opción de menú que cierra los menús y hace algo con la pantalla.
fn opcion(
    texto: &str,
    icono: Option<char>,
    cx: &Context<PantallaCompras>,
    hacer: impl Fn(&mut PantallaCompras, &mut Window, &mut Context<PantallaCompras>) + 'static,
) -> Opcion {
    let yo = cx.weak_entity();
    let o = Opcion::new(texto.to_owned(), move |window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.menu = None;
            p.menu_ficha = false;
            hacer(p, window, cx);
            cx.notify();
        });
    });
    match icono {
        Some(c) => o.con_icono(c),
        None => o,
    }
}

fn cerrar_menus(cx: &Context<PantallaCompras>) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = cx.weak_entity();
    move |_, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.menu = None;
            p.menu_ficha = false;
            cx.notify();
        });
    }
}

/// «Más opciones» de la ficha: prioridad y «Eliminar de compras».
pub(super) fn menu_ficha(p: &PantallaCompras, cx: &Context<PantallaCompras>) -> Option<AnyElement> {
    if !p.menu_ficha {
        return None;
    }
    let a = p.datos.read(cx).espacio.compra(p.ficha.as_deref()?)?.clone();
    let id = a.id.clone();
    let prioridad = opcion(texto_prioridad(&a), Some(icono_prioridad(&a)), cx, move |p, _, cx| p.cambiar(cx, |e| e.alternar_prioridad_compra(&id)));
    let id = a.id.clone();
    let eliminar = opcion("Eliminar de compras", Some(i::DELETE_OUTLINE_ROUNDED), cx, move |p, _, _| p.borrar = Some((id.clone(), true)));
    Some(Menu::new(vec![prioridad, eliminar], p.boton_mas.ancla(), cerrar_menus(cx)).sobre(PRIORIDAD + 2).into_any_element())
}

fn texto_prioridad(a: &ArticuloCompra) -> &'static str {
    if a.prioritaria {
        "Quitar prioridad"
    } else {
        "Marcar como prioritaria"
    }
}

fn icono_prioridad(a: &ArticuloCompra) -> char {
    if a.prioritaria {
        i::STAR_ROUNDED
    } else {
        i::STAR_OUTLINE_ROUNDED
    }
}

/// Botón derecho en una tarjeta o en una carpeta.
pub(super) fn menu_contextual(p: &PantallaCompras, cx: &Context<PantallaCompras>) -> Option<AnyElement> {
    let (menu, ancla) = p.menu.clone()?;
    let opciones = match menu {
        MenuCompra::Carpeta(c, s) => vec![opcion("Desagrupar", None, cx, move |p, _, cx| p.cambiar(cx, |e| e.agrupar_compras(&c, &s, false)))],
        MenuCompra::Articulo(id) => opciones_articulo(p, &id, cx)?,
    };
    Some(Menu::new(opciones, ancla, cerrar_menus(cx)).into_any_element())
}

/// `_showShoppingCardMenu`.
fn opciones_articulo(p: &PantallaCompras, id: &str, cx: &Context<PantallaCompras>) -> Option<Vec<Opcion>> {
    let espacio = &p.datos.read(cx).espacio;
    let a = espacio.compra(id)?.clone();
    let mut opciones = Vec::new();
    if espacio.compra_reagrupable(&a) {
        let (c, s) = a.carpeta();
        opciones.push(opcion("Agrupar de nuevo", Some(i::CREATE_NEW_FOLDER_OUTLINED), cx, move |p, _, cx| p.cambiar(cx, |e| e.agrupar_compras(&c, &s, true))));
    }
    let id = a.id.clone();
    opciones.push(opcion("Editar", Some(i::EDIT_OUTLINED), cx, move |p, window, cx| p.abrir_editor(Some(id.clone()), window, cx)));
    let id = a.id.clone();
    opciones.push(opcion(texto_prioridad(&a), Some(icono_prioridad(&a)), cx, move |p, _, cx| p.cambiar(cx, |e| e.alternar_prioridad_compra(&id))));
    let (texto, icono) = if a.comprado() { ("Volver a pendientes", i::UNDO_ROUNDED) } else { ("Marcar como comprado", i::CHECK_ROUNDED) };
    let id = a.id.clone();
    opciones.push(opcion(texto, Some(icono), cx, move |p, _, cx| p.cambiar(cx, |e| e.alternar_comprado(&id))));
    let id = a.id.clone();
    opciones.push(opcion("Eliminar", Some(i::DELETE_OUTLINE_ROUNDED), cx, move |p, _, _| p.borrar = Some((id.clone(), false))).con_separador());
    Some(opciones)
}

/// «Eliminar compra»: «¿Eliminar «X» de tu lista?».
pub(super) fn confirmacion(p: &PantallaCompras, id: &str, tema: &Tema, cx: &Context<PantallaCompras>) -> Option<Dialogo> {
    let nombre = p.datos.read(cx).espacio.compra(id)?.nombre.clone();
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.borrar = None;
            cx.notify();
        });
    };
    let cancelar = boton::texto("cancelar-borrar-compra", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| {
        p.borrar = None;
        cx.notify();
    }));
    let confirmar = boton::relleno_de_color("confirmar-borrar-compra", "Confirmar", tema.acento, boton::tinta_relleno(tema))
        .on_click(cx.listener(|p, _, _, cx| p.borrar_confirmado(cx)));
    let texto = dialogo::texto(format!("¿Eliminar «{nombre}» de tu lista?"), tema);
    Some(Dialogo::new("Eliminar compra", texto, cerrar).accion(cancelar).accion(confirmar).prioridad(20))
}

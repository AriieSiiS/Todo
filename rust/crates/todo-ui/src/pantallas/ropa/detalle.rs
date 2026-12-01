//! Ficha de una prenda (`_showWardrobeItemDetail`): la imagen grande a la
//! izquierda y los datos a la derecha, con «Favorita» y «Editar».

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Window};
use todo_almacen::rutas::imagen_ropa;
use todo_aplicacion::Espacio;
use todo_dominio::ropa::Prenda;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, dialogo, iconos as i, Tema};

use super::{imagen, PantallaRopa};

const ANCHO: f32 = 980.0;
const ALTO: f32 = 760.0;
const ANCHO_DATOS: f32 = 350.0;

pub(super) fn dialogo(p: &PantallaRopa, id: &str, tema: &Tema, window: &Window, cx: &Context<PantallaRopa>) -> Option<AnyElement> {
    let espacio = &p.datos.read(cx).espacio;
    let prenda = espacio.prenda(id)?;
    let dibujo = imagen::contenida(&prenda.imagen, tema);
    let dibujo = if imagen_ropa(&prenda.imagen).is_some() { p.visor.dibujar("zoom-prenda", dibujo).into_any_element() } else { dibujo };
    // Los hijos no se recortan con las esquinas del panel: cada uno lleva las suyas.
    let foto = div().flex_1().h_full().bg(tema.panel_alt).rounded_l(px(28.0)).child(dibujo);
    let fila = div().size_full().flex().child(foto).child(datos(espacio, prenda, tema, cx));
    let yo = cx.entity().downgrade();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_detalle(cx));
    });
    Some(dialogo::libre("detalle-prenda", (ANCHO, ALTO), fila, (cerrar, 10)).dibujar(window, cx))
}

/// `_WardrobeItemDetailPanel`.
fn datos(espacio: &Espacio, prenda: &Prenda, tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let cerrar = boton::de_icono("cerrar-detalle", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_detalle(cx)));
    let arriba = div().flex().items_center().child(div().flex_1().child(Texto::cuerpo("Detalle de prenda", tema.texto_suave))).child(cerrar);
    let mut lista = div().id("datos-prenda").flex_1().min_h_0().overflow_y_scroll().flex().flex_col();
    for (etiqueta, valor) in filas(espacio, prenda) {
        let bloque = div()
            .pb(px(12.0))
            .flex()
            .flex_col()
            .child(Texto::new(etiqueta, tema.texto_suave).tam(12.0))
            .child(div().h(px(2.0)))
            .child(Texto::new(valor, tema.texto_fuerte).peso(600));
        lista = lista.child(bloque);
    }
    if !prenda.etiquetas.is_empty() {
        let chips = prenda.etiquetas.iter().enumerate().map(|(n, e)| chip::simple(format!("etiqueta-{n}"), e.clone(), tema));
        lista = lista
            .child(Texto::new("Etiquetas", tema.texto_suave).tam(12.0))
            .child(div().h(px(7.0)))
            .child(div().flex().flex_wrap().gap(px(7.0)).children(chips));
    }
    let pie = pie(prenda, tema, cx);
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
        .child(Texto::titular_pequeno(prenda.nombre.clone(), tema.m3_sobre_menu))
        .child(div().h(px(16.0)))
        .child(lista)
        .child(div().h(px(12.0)))
        .child(pie)
}

/// Favorita y «Editar».
fn pie(prenda: &Prenda, tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let id = prenda.id.clone();
    let icono = if prenda.favorita { i::FAVORITE_ROUNDED } else { i::FAVORITE_BORDER_ROUNDED };
    let favorita = div()
        .id("favorita-detalle")
        .size(px(40.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(tema.m3_tonal)
        .child(Icono::new(icono, tema.m3_sobre_tonal).tam(24.0))
        .on_click(cx.listener(move |p, _, _, cx| {
            let id = id.clone();
            p.cambiar(cx, |e| e.alternar_favorita(&id));
            p.cerrar_detalle(cx);
        }));
    let id = prenda.id.clone();
    let editar = boton::relleno_con_icono("editar-prenda", i::EDIT_OUTLINED, "Editar", tema).on_click(cx.listener(move |p, _, window, cx| {
        p.cerrar_detalle(cx);
        p.abrir_editor(Some(id.clone()), window, cx);
    }));
    div().flex().items_center().child(favorita).child(div().flex_1()).child(editar)
}

/// Datos que se muestran, en el orden de Flutter.
fn filas(espacio: &Espacio, p: &Prenda) -> Vec<(&'static str, String)> {
    let mut filas = vec![("Categoría", p.categoria.clone()), ("Lavandería", p.lavado.etiqueta().to_owned())];
    if !p.material.trim().is_empty() {
        filas.push(("Material", p.material.clone()));
    }
    for (etiqueta, lista) in [("Colores", &p.colores), ("Temporadas", &p.temporadas), ("Ocasiones", &p.ocasiones)] {
        if !lista.is_empty() {
            filas.push((etiqueta, lista.join(", ")));
        }
    }
    if espacio.mostrar_usos() {
        filas.push(("Usos", p.usos.to_string()));
    }
    if let Some(precio) = p.precio {
        filas.push(("Precio", format!("{precio:.2} €")));
    }
    filas
}

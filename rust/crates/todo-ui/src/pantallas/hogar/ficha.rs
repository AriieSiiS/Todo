//! Ficha de un artículo (`_showHouseholdDetail` y `_HouseholdDetailPanel`):
//! la imagen con zoom a la izquierda y los datos a la derecha.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Window};
use todo_almacen::rutas::archivo_de;
use todo_aplicacion::hogar::texto_fecha;
use todo_dominio::hogar::ObjetoHogar;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::menu::{Menu, Opcion};
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::imagen::{self, SECCION};
use super::PantallaHogar;

const ANCHO: f32 = 1040.0;
const ALTO: f32 = 760.0;
const ANCHO_DATOS: f32 = 410.0;
const PRIORIDAD: usize = 10;

pub(super) fn dialogo(p: &PantallaHogar, id: &str, tema: &Tema, window: &Window, cx: &Context<PantallaHogar>) -> Option<AnyElement> {
    let objeto = p.datos.read(cx).espacio.objeto_hogar(id)?.clone();
    let dibujo = imagen::contenida(&objeto.imagen, tema);
    let dibujo = if imagen::existe(&objeto.imagen) { p.visor.dibujar("zoom-hogar", dibujo).into_any_element() } else { dibujo };
    // Los hijos no se recortan con las esquinas del panel: cada uno lleva las suyas.
    let foto = div().flex_1().h_full().bg(tema.panel_alt).rounded_l(px(28.0)).child(dibujo);
    let fila = div().size_full().flex().child(foto).child(datos(p, &objeto, tema, cx));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_ficha(cx));
    });
    Some(dialogo::libre("ficha-hogar", (ANCHO, ALTO), fila, (cerrar, PRIORIDAD)).dibujar(window, cx))
}

/// Datos que se muestran, en el orden de Flutter.
fn filas(o: &ObjetoHogar) -> Vec<(&'static str, String)> {
    let mut filas = vec![("Categoría", o.categoria.clone())];
    for (etiqueta, valor) in [("Marca", &o.marca), ("Modelo", &o.modelo), ("Número de serie", &o.serie), ("Ubicación", &o.ubicacion), ("Tienda", &o.tienda)] {
        if !valor.is_empty() {
            filas.push((etiqueta, valor.clone()));
        }
    }
    if let Some(f) = &o.compra {
        filas.push(("Compra", texto_fecha(f)));
    }
    if let Some(f) = &o.garantia {
        filas.push(("Garantía hasta", texto_fecha(f)));
    }
    if let Some(precio) = o.precio {
        filas.push(("Precio", format!("{precio:.2} €")));
    }
    filas
}

/// Cabecera de la ficha: «Ficha del hogar», más opciones y cerrar.
fn arriba(p: &PantallaHogar, tema: &Tema, cx: &Context<PantallaHogar>) -> Div {
    let mas = div().relative().child(boton::de_icono("mas-hogar", i::MORE_HORIZ_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| {
        p.menu_ficha = true;
        cx.notify();
    })));
    let mas = mas.child(p.boton_mas.capa());
    let cerrar = boton::de_icono("cerrar-ficha-hogar", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_ficha(cx)));
    div().flex().items_center().child(div().flex_1().child(Texto::cuerpo("Ficha del hogar", tema.texto_suave))).child(mas).child(cerrar)
}

fn datos(p: &PantallaHogar, o: &ObjetoHogar, tema: &Tema, cx: &Context<PantallaHogar>) -> Div {
    let arriba = arriba(p, tema, cx);
    let mut lista = div().id("datos-hogar").flex_1().min_h_0().overflow_y_scroll().pb(px(24.0)).flex().flex_col();
    for (etiqueta, valor) in filas(o) {
        let bloque = div()
            .pb(px(11.0))
            .flex()
            .flex_col()
            .child(Texto::new(etiqueta, tema.texto_suave).tam(12.0))
            .child(div().h(px(2.0)))
            .child(Texto::new(valor, tema.texto_fuerte).peso(600));
        lista = lista.child(bloque);
    }
    if !o.etiquetas.is_empty() {
        let chips = o.etiquetas.iter().enumerate().map(|(n, e)| chip::simple(format!("etiqueta-hogar-{n}"), e.clone(), tema));
        lista = lista.child(div().flex().flex_wrap().gap(px(7.0)).children(chips)).child(div().h(px(12.0)));
    }
    if !o.notas.is_empty() {
        lista = lista.child(Texto::new(o.notas.clone(), tema.texto_fuerte).alto(1.45));
    }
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
        .child(Texto::titular_pequeno(o.nombre.clone(), tema.m3_sobre_menu))
        .child(div().h(px(14.0)))
        .child(lista)
        .child(divisor(tema))
        .child(div().h(px(16.0)))
        .children(documentos(o, tema, cx))
        .child(botones(o, tema, cx))
}

/// «Abrir manual» o «Manual web» y «Abrir factura».
fn documentos(o: &ObjetoHogar, tema: &Tema, cx: &Context<PantallaHogar>) -> Option<Div> {
    let web = o.manual_en_la_web().map(str::to_owned);
    let manual = (o.tiene_manual() || web.is_some()).then(|| {
        let (texto, ruta) = if o.tiene_manual() { ("Abrir manual", Some(o.manual.clone())) } else { ("Manual web", None) };
        ancho(boton::relleno_con_icono("abrir-manual", i::MENU_BOOK_ROUNDED, texto, tema)).on_click(cx.listener(move |p, _, _, cx| match &ruta {
            Some(r) => abrir_archivo(p, r, cx),
            None => {
                if let Some(enlace) = &web {
                    cx.open_url(enlace);
                }
            }
        }))
    });
    let factura = o.tiene_factura().then(|| {
        let ruta = o.factura.clone();
        ancho(boton::relleno_con_icono("abrir-factura", i::RECEIPT_LONG_ROUNDED, "Abrir factura", tema))
            .on_click(cx.listener(move |p, _, _, cx| abrir_archivo(p, &ruta, cx)))
    });
    if manual.is_none() && factura.is_none() {
        return None;
    }
    let separacion = (manual.is_some() && factura.is_some()).then(|| div().w(px(10.0)));
    let fila = div().flex().children(manual).children(separacion).children(factura);
    Some(
        div()
            .flex()
            .flex_col()
            .child(Texto::new("Documentos", tema.texto_suave).tam(12.0).peso(600))
            .child(div().h(px(8.0)))
            .child(fila)
            .child(div().h(px(12.0))),
    )
}

/// «Código QR» y «Editar».
fn botones(o: &ObjetoHogar, tema: &Tema, cx: &Context<PantallaHogar>) -> Div {
    let id = o.id.clone();
    let qr = ancho(boton::contorno_con_icono("qr-ficha", i::QR_CODE_2_ROUNDED, "Código QR", tema))
        .on_click(cx.listener(move |p, _, _, cx| p.ver_qr(Some(id.clone()), cx)));
    let id = o.id.clone();
    let editar = ancho(boton::relleno_con_icono("editar-hogar", i::EDIT_ROUNDED, "Editar", tema))
        .on_click(cx.listener(move |p, _, window, cx| p.abrir_editor(Some(id.clone()), window, cx)));
    div().flex().child(qr).child(div().w(px(10.0))).child(editar)
}

/// Botón que ocupa su parte de la fila (`Expanded`).
fn ancho(b: gpui_kit::Stateful<Div>) -> gpui_kit::Stateful<Div> {
    b.flex_1().flex_shrink(1.0).min_w_0()
}

/// `_openHouseholdFile`: con la aplicación del sistema.
fn abrir_archivo(p: &mut PantallaHogar, relativa: &str, cx: &mut Context<PantallaHogar>) {
    match archivo_de(SECCION, relativa) {
        Some(ruta) => cx.open_with_system(&ruta),
        None => p.avisar("El documento no está disponible.", cx),
    }
}

/// Menú «Más opciones» con «Archivar artículo».
pub(super) fn menu(p: &PantallaHogar, _: &Tema, cx: &Context<PantallaHogar>) -> Option<AnyElement> {
    if !p.menu_ficha || p.ficha.is_none() {
        return None;
    }
    let yo = cx.weak_entity();
    let archivar = Opcion::new("Archivar artículo", move |_, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.menu_ficha = false;
            p.archivar = p.ficha.clone();
            cx.notify();
        });
    })
    .con_icono(i::ARCHIVE_OUTLINED);
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.menu_ficha = false;
            cx.notify();
        });
    };
    Some(Menu::new(vec![archivar], p.boton_mas.ancla(), cerrar).sobre(PRIORIDAD + 2).into_any_element())
}

/// «Archivar artículo»: deja de aparecer en el inventario.
pub(super) fn confirmacion(tema: &Tema, cx: &Context<PantallaHogar>) -> Dialogo {
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.archivar = None;
            cx.notify();
        });
    };
    let cancelar = boton::texto("cancelar-archivar", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| {
        p.archivar = None;
        cx.notify();
    }));
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let confirmar =
        boton::relleno_de_color("confirmar-archivar", "Confirmar", tema.acento, tinta).on_click(cx.listener(|p, _, _, cx| p.archivar_confirmado(cx)));
    Dialogo::new("Archivar artículo", dialogo::texto("El artículo dejará de aparecer en el inventario.", tema), cerrar)
        .accion(cancelar)
        .accion(confirmar)
        .prioridad(20)
}

//! Campos del editor (`_form`): información básica, compra y garantía,
//! documentación y organización.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Entity, Window};
use todo_aplicacion::hogar::Documento;
use todo_ui_kit::campo::Campo;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::{EditorObjeto, Fecha, PRIORIDAD};

const OBLIGATORIO: &str = "Este campo es obligatorio";

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

pub(super) fn formulario(e: &EditorObjeto, tema: &Tema, window: &Window, cx: &Context<EditorObjeto>) -> impl IntoElement {
    let campo = |c: &Entity<Campo>| marco::con_etiqueta(tema, c, None, window, cx);
    let categoria = categoria(e, tema, window, cx);
    let documentos = div().flex().flex_wrap().gap(px(10.0)).child(pdf(e, Documento::Manual, tema, cx)).child(pdf(e, Documento::Factura, tema, cx));
    div()
        .id("formulario-hogar")
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .track_scroll(&e.desplazamiento)
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(Texto::titulo_medio("Información básica", tema.texto_fuerte))
        .child(hueco(14.0))
        .child(con_texto(campo(&e.campos.nombre), e.errores.nombre.then_some(OBLIGATORIO), tema))
        .child(hueco(12.0))
        .child(categoria)
        .child(hueco(12.0))
        .child(pareja(campo(&e.campos.marca), campo(&e.campos.modelo)))
        .child(hueco(12.0))
        .child(pareja(campo(&e.campos.serie), campo(&e.campos.ubicacion)))
        .child(hueco(24.0))
        .child(Texto::titulo_medio("Compra y garantía", tema.texto_fuerte))
        .child(hueco(14.0))
        .child(pareja(campo(&e.campos.tienda), precio_con_error(e, tema, window, cx)))
        .child(hueco(12.0))
        .child(pareja(fecha(e, Fecha::Compra, tema, cx), fecha(e, Fecha::Garantia, tema, cx)))
        .child(hueco(24.0))
        .child(Texto::titulo_medio("Documentación", tema.texto_fuerte))
        .child(hueco(14.0))
        .child(campo(&e.campos.manual_web))
        .child(hueco(12.0))
        .child(documentos)
        .child(hueco(24.0))
        .child(Texto::titulo_medio("Organización y notas", tema.texto_fuerte))
        .child(hueco(14.0))
        .child(con_ayuda(campo(&e.campos.etiquetas), "Separa varias etiquetas con comas", tema))
        .child(hueco(12.0))
        .child(campo(&e.campos.notas))
}

/// Precio con su error si no es un importe.
fn precio_con_error(e: &EditorObjeto, tema: &Tema, window: &Window, cx: &Context<EditorObjeto>) -> Div {
    con_texto(precio(&e.campos.precio, tema, window, cx), e.errores.precio.then_some("Escribe un importe válido"), tema)
}

/// Categoría: lista al editar; al crear, campo de texto obligatorio.
fn categoria(e: &EditorObjeto, tema: &Tema, window: &Window, cx: &Context<EditorObjeto>) -> Div {
    let campo = |c: &Entity<Campo>| marco::con_etiqueta(tema, c, None, window, cx);
    if e.editando() {
        let abrir = cx.listener(|e, _, _, cx| {
            e.menu_categoria = true;
            cx.notify();
        });
        let lista = desplegable::campo("categoria-hogar", &Opcion::texto(e.categoria_elegida.clone()), None, &e.medida_categoria, tema).on_click(abrir);
        div().relative().w_full().child(lista).child(marco::etiqueta_flotante("Categoría", tema.m3_variante, tema.panel, 17.0))
    } else {
        con_texto(campo(&e.campos.categoria), e.errores.categoria.then_some(OBLIGATORIO), tema)
    }
}

/// Botón del manual o la factura en PDF: el archivo elegido, «Cambiar…» o «Añadir…».
fn pdf(e: &EditorObjeto, documento: Documento, tema: &Tema, cx: &Context<EditorObjeto>) -> gpui_kit::Stateful<Div> {
    let (icono, elegido, tiene, cambiar, anadir) = match documento {
        Documento::Manual => (i::MENU_BOOK_OUTLINED, &e.manual, e.tiene_manual, "Cambiar manual", "Añadir manual PDF"),
        Documento::Factura => (i::RECEIPT_LONG_OUTLINED, &e.factura, e.tiene_factura, "Cambiar factura", "Añadir factura PDF"),
    };
    let texto = match elegido.as_ref().and_then(|r| r.file_name()) {
        Some(nombre) => nombre.to_string_lossy().into_owned(),
        None if tiene => cambiar.to_owned(),
        None => anadir.to_owned(),
    };
    boton::contorno_con_icono(format!("pdf-{}", documento.carpeta()), icono, texto, tema).on_click(cx.listener(move |e, _, _, cx| e.elegir_pdf(documento, cx)))
}

/// `_pairedFields`: dos campos en una fila con 12 de separación.
fn pareja(primero: impl IntoElement, segundo: impl IntoElement) -> Div {
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(primero))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(segundo))
}

/// Texto de error bajo el campo (`errorText`): 12 px a 16 del borde.
fn con_texto(campo: impl IntoElement, error: Option<&'static str>, tema: &Tema) -> Div {
    let texto = error.map(|t| div().pt(px(4.0)).px(px(16.0)).child(Texto::new(t, tema.peligro).tam(12.0)));
    div().flex().flex_col().child(campo).children(texto)
}

/// `helperText` bajo el campo.
fn con_ayuda(campo: impl IntoElement, ayuda: &'static str, tema: &Tema) -> Div {
    div().flex().flex_col().child(campo).child(div().pt(px(4.0)).px(px(16.0)).child(Texto::new(ayuda, tema.m3_variante).tam(12.0)))
}

/// Precio con el sufijo «€».
fn precio(campo: &Entity<Campo>, tema: &Tema, window: &Window, cx: &App) -> Div {
    let c = campo.read(cx);
    let enfocado = c.enfocado(window);
    let sufijo = Texto::new("€", tema.m3_variante).tam(16.0).into_any_element();
    let caja = marco::campo(tema, enfocado, None, campo.clone(), Some(div().pr(px(8.0)).child(sufijo).into_any_element()));
    let color = if enfocado { tema.m3_primario } else { tema.m3_variante };
    let etiqueta = (c.etiqueta_arriba(window) || !c.texto().is_empty()).then(|| marco::etiqueta_flotante("Precio", color, tema.panel, 17.0));
    div().relative().w_full().child(caja).children(etiqueta)
}

/// `_HouseholdDateButton`: la fecha o «Sin fecha», quitarla y elegirla.
fn fecha(e: &EditorObjeto, cual: Fecha, tema: &Tema, cx: &Context<EditorObjeto>) -> Div {
    let (etiqueta, valor, id) = match cual {
        Fecha::Compra => ("Fecha de compra", e.compra, "compra"),
        Fecha::Garantia => ("Garantía hasta", e.garantia, "garantia"),
    };
    let texto = valor.map_or_else(|| "Sin fecha".to_owned(), |d| d.format("%d/%m/%Y").to_string());
    let quitar = valor.map(|_| {
        boton::de_icono_tam(format!("quitar-{id}"), i::CLOSE_ROUNDED, tema.m3_variante, 18.0).on_click(cx.listener(move |e, _, _, cx| {
            e.poner_fecha(cual, None);
            cx.notify();
        }))
    });
    let elegir = boton::de_icono_tam(format!("elegir-{id}"), i::CALENDAR_MONTH_ROUNDED, tema.m3_variante, 19.0)
        .on_click(cx.listener(move |e, _, _, cx| e.abrir_fecha(cual, cx)));
    let fila = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::new(texto, tema.texto_fuerte).tam(16.0).una_linea()))
        .children(quitar)
        .child(elegir);
    let caja = marco::caja(tema, false).child(div().pl(px(20.0)).pr(px(8.0)).py(px(8.0)).child(fila));
    div().relative().w_full().child(caja).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}

/// Lista de categorías abierta (al editar).
pub(super) fn menu(e: &EditorObjeto, cx: &Context<EditorObjeto>) -> Option<AnyElement> {
    if !e.menu_categoria {
        return None;
    }
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu_categoria = false;
                cx.notify();
            });
        })
    };
    let opciones = e.categorias.iter().map(|c| Opcion::texto(c.clone())).collect();
    let elegida = e.categorias.iter().position(|c| *c == e.categoria_elegida).unwrap_or(0);
    let categorias = e.categorias.clone();
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| {
            if let Some(c) = categorias.get(n) {
                e.categoria_elegida = c.clone();
            }
            e.menu_categoria = false;
            cx.notify();
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, e.medida_categoria.limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2).into_any_element())
}

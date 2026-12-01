//! La receta abierta (`_showRecipeDetail` y `_RecipeDetailPanel`): la
//! imagen a la izquierda y, a la derecha, los ingredientes, los pasos, las
//! etiquetas y los botones. Al elegir algo se cierra y después se actúa.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, SharedString, Window};
use todo_aplicacion::recetas::{duracion, raciones};
use todo_dominio::recetas::Receta;
use todo_ui_kit::dialogo::{self, Accion, Hueco};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Menu, Opcion};
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::{imagen, PantallaRecetas, PRIORIDAD};

const ANCHO: f32 = 1120.0;
const ALTO: f32 = 820.0;

/// Lo que se elige en la ficha.
#[derive(Clone, Copy)]
enum Eleccion {
    Compra,
    Cocina,
    Editar,
    Archivar,
}

pub(super) fn dialogo(p: &PantallaRecetas, id: &str, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaRecetas>) -> Option<AnyElement> {
    let r = p.datos.read(cx).espacio.receta(id).cloned()?;
    let foto = div()
        .relative()
        .flex_grow(4.0)
        .flex_shrink(1.0)
        .flex_basis(px(0.0))
        .min_w_0()
        .h_full()
        .overflow_hidden()
        .child(imagen::cubierta(&r.imagen, tema))
        .child(div().absolute().top(px(14.0)).left(px(14.0)).child(imagen::insignia(r.categoria.clone())));
    let contenido = div().size_full().flex().child(foto).child(panel(p, &r, tema, cx));
    let yo = cx.weak_entity();
    let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.ficha = None;
            cx.notify();
        });
    });
    Some(dialogo::libre("ficha-receta", Hueco::from((ANCHO, ALTO)), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
}

impl Eleccion {
    fn hacer(self, p: &mut PantallaRecetas, id: String, window: &mut Window, cx: &mut Context<PantallaRecetas>) {
        p.ficha = None;
        p.menu_mas = false;
        match self {
            Self::Editar => p.abrir_editor(Some(id), window, cx),
            Self::Compra => p.crear_tarea(true, |e| e.comprar_receta(&id), cx),
            Self::Cocina => p.crear_tarea(false, |e| e.cocinar_receta(&id), cx),
            Self::Archivar => p.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.archivar_receta(&id))),
        }
        cx.notify();
    }
}

/// La columna de la derecha (`flex: 5`).
fn panel(p: &PantallaRecetas, r: &Receta, tema: &Tema, cx: &Context<PantallaRecetas>) -> Div {
    let cuerpo = div().id("cuerpo-ficha-receta").flex_1().min_h_0().overflow_y_scroll().child(cuerpo(r, tema));
    div()
        .flex_grow(5.0)
        .flex_shrink(1.0)
        .flex_basis(px(0.0))
        .min_w_0()
        .h_full()
        .bg(tema.panel)
        .pt(px(20.0))
        .px(px(24.0))
        .pb(px(18.0))
        .flex()
        .flex_col()
        .child(arriba(p, tema, cx))
        .child(Texto::titular_pequeno(r.titulo.clone(), tema.texto_fuerte))
        .child(div().h(px(10.0)).flex_none())
        .child(chips(r, tema))
        .child(div().h(px(14.0)).flex_none())
        .child(cuerpo)
        .child(divisor(tema))
        .child(div().h(px(14.0)).flex_none())
        .child(botones(r, tema, cx))
}

/// «Ficha de receta», el «…» y la cruz.
fn arriba(p: &PantallaRecetas, tema: &Tema, cx: &Context<PantallaRecetas>) -> Div {
    let mas = boton::de_icono("ficha-receta-mas", i::MORE_HORIZ_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| {
        p.menu_mas = true;
        cx.notify();
    }));
    let cerrar = boton::de_icono("ficha-receta-cerrar", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| {
        p.ficha = None;
        cx.notify();
    }));
    div()
        .flex()
        .items_center()
        .child(div().flex_1().child(Texto::cuerpo("Ficha de receta", tema.texto_suave)))
        .child(div().relative().child(mas).child(p.medida_mas.capa()))
        .child(cerrar)
}

fn chips(r: &Receta, tema: &Tema) -> Div {
    let cocina = (!r.cocina.is_empty()).then(|| chip::suave(r.cocina.clone(), Some(i::PUBLIC_ROUNDED), None, tema));
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .child(chip::suave(duracion(r), Some(i::SCHEDULE_ROUNDED), None, tema))
        .child(chip::suave(raciones(r.raciones), Some(i::PEOPLE_ALT_OUTLINED), None, tema))
        .children(cocina)
}

/// Descripción, ingredientes, pasos, etiquetas y el enlace a la original.
fn cuerpo(r: &Receta, tema: &Tema) -> Div {
    let mut c = div().flex().flex_col();
    if !r.descripcion.is_empty() {
        c = c.child(Texto::cuerpo(r.descripcion.clone(), tema.texto_fuerte).alto(1.45)).child(hueco(18.0));
    }
    c = c.child(titulo_seccion(i::SHOPPING_BASKET_OUTLINED, "Ingredientes", Some(r.ingredientes.len()), tema)).child(hueco(8.0));
    if r.ingredientes.iter().any(|x| x.es_condimento()) {
        let nota = Texto::new("Los condimentos se añadirán a Compras sin la medida de la receta.", tema.texto_suave).tam(12.0);
        let fila = div()
            .pb(px(10.0))
            .flex()
            .items_center()
            .child(Icono::new(i::SPA_OUTLINED, tema.acento).tam(16.0))
            .child(div().w(px(7.0)))
            .child(div().flex_1().child(nota));
        c = c.child(fila);
    }
    c = c.child(ingredientes(r, tema)).child(hueco(17.0));
    c = c.child(titulo_seccion(i::FORMAT_LIST_NUMBERED_ROUNDED, "Preparación", Some(r.pasos.len()), tema)).child(hueco(8.0)).child(pasos(r, tema));
    if !r.etiquetas.is_empty() {
        let chips = r.etiquetas.iter().enumerate().map(|(n, t)| chip::simple(SharedString::from(format!("etiqueta-receta-{n}")), t.clone(), tema));
        c = c.child(hueco(8.0)).child(div().flex().flex_wrap().gap(px(7.0)).children(chips));
    }
    if !r.fuente.is_empty() {
        let url = r.fuente.clone();
        let enlace =
            boton::texto_con_icono("receta-original", i::OPEN_IN_NEW_ROUNDED, "Abrir receta original", tema).on_click(move |_, _, cx| cx.open_url(&url));
        c = c.child(hueco(10.0)).child(div().flex().child(enlace));
    }
    c
}

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

/// Viñetas con la hoja si es un condimento.
fn ingredientes(r: &Receta, tema: &Tema) -> Div {
    if r.ingredientes.is_empty() {
        return div().child(Texto::cuerpo("Ingredientes pendientes.", tema.texto_suave));
    }
    let filas = r.ingredientes.iter().map(|x| {
        let hoja = x.es_condimento().then(|| div().pl(px(8.0)).pt(px(1.0)).child(Icono::new(i::SPA_OUTLINED, tema.acento).tam(17.0)));
        div()
            .pb(px(7.0))
            .flex()
            .items_start()
            .child(div().pt(px(7.0)).child(Icono::new(i::CIRCLE, tema.m3_icono).tam(6.0)))
            .child(div().w(px(9.0)).flex_none())
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(x.texto.clone(), tema.texto_fuerte)))
            .children(hoja)
    });
    div().flex().flex_col().children(filas)
}

/// Pasos numerados en un círculo de 26 sobre `panelAlt`.
fn pasos(r: &Receta, tema: &Tema) -> Div {
    if r.pasos.is_empty() {
        return div().child(Texto::cuerpo("Pasos pendientes.", tema.texto_suave));
    }
    let filas = r.pasos.iter().enumerate().map(|(n, paso)| {
        let numero = div()
            .size(px(26.0))
            .flex_none()
            .rounded_full()
            .bg(tema.panel_alt)
            .flex()
            .items_center()
            .justify_center()
            .child(Texto::new((n + 1).to_string(), tema.texto_fuerte).tam(12.0));
        div()
            .pb(px(12.0))
            .flex()
            .items_start()
            .child(numero)
            .child(div().w(px(10.0)).flex_none())
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(paso.clone(), tema.texto_fuerte).alto(1.4)))
    });
    div().flex().flex_col().children(filas)
}

/// `_RecipeSectionTitle`: icono en el acento, `titleMedium` y la cuenta.
pub(super) fn titulo_seccion(icono: char, titulo: impl Into<SharedString>, cuenta: Option<usize>, tema: &Tema) -> Div {
    let cuenta = cuenta.map(|n| div().pl(px(8.0)).child(Texto::cuerpo(n.to_string(), tema.texto_suave)));
    div()
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.acento).tam(24.0))
        .child(div().w(px(8.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::titulo_medio(titulo, tema.texto_fuerte).una_linea()))
        .children(cuenta)
}

/// «Crear compra» y «Planificar cocina», y «Editar receta» a todo lo ancho.
fn botones(r: &Receta, tema: &Tema, cx: &Context<PantallaRecetas>) -> Div {
    let accion = |a: Eleccion, id: String| cx.listener(move |p, _, window, cx| a.hacer(p, id.clone(), window, cx));
    let sin_ingredientes = r.ingredientes.is_empty();
    let compra = boton::relleno_con_icono("receta-crear-compra", i::SHOPPING_CART_ROUNDED, "Crear compra", tema).w_full();
    let compra = if sin_ingredientes { compra.opacity(0.38) } else { compra.on_click(accion(Eleccion::Compra, r.id.clone())) };
    let cocina = boton::relleno_con_icono("receta-planificar", i::EVENT_AVAILABLE_ROUNDED, "Planificar cocina", tema)
        .w_full()
        .on_click(accion(Eleccion::Cocina, r.id.clone()));
    let editar = boton::contorno_con_icono("receta-editar", i::EDIT_ROUNDED, "Editar receta", tema).w_full().on_click(accion(Eleccion::Editar, r.id.clone()));
    let fila = div().flex().child(div().flex_1().child(compra)).child(div().w(px(10.0)).flex_none()).child(div().flex_1().child(cocina));
    div().flex_none().flex().flex_col().child(fila).child(div().h(px(10.0))).child(editar)
}

/// El menú «…» con «Archivar receta».
pub(super) fn menu(p: &PantallaRecetas, cx: &Context<PantallaRecetas>) -> Option<AnyElement> {
    if !p.menu_mas {
        return None;
    }
    let id = p.ficha.clone()?;
    let yo = cx.weak_entity();
    let archivar = {
        let yo = yo.clone();
        Opcion::new("Archivar receta", move |window: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| Eleccion::Archivar.hacer(p, id.clone(), window, cx));
        })
        .con_icono(i::ARCHIVE_OUTLINED)
    };
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.menu_mas = false;
            cx.notify();
        });
    };
    Some(Menu::new(vec![archivar], p.medida_mas.ancla(), cerrar).sobre(PRIORIDAD + 2).into_any_element())
}

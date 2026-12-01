//! Campos de la derecha (`_form`): identificación, cuidados, seguridad
//! para gatos, rutinas y organización; y el desplegable abierto.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Entity, Window};
use todo_aplicacion::plantas_tareas::{etiqueta_cuidado, etiqueta_seguridad};
use todo_dominio::enumerados::{SeguridadGatos, TipoCuidado};
use todo_ui_kit::campo::Campo;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::{rutinas, EditorPlanta, Fecha, Menu, C, PRIORIDAD};
use crate::pantallas::plantas::titulo;

pub(super) const SEGURIDADES: [SeguridadGatos; 4] =
    [SeguridadGatos::NoToxica, SeguridadGatos::Precaucion, SeguridadGatos::Toxica, SeguridadGatos::SinVerificar];
pub(super) const TIPOS: [TipoCuidado; 8] = [
    TipoCuidado::Riego,
    TipoCuidado::Abonado,
    TipoCuidado::Revision,
    TipoCuidado::Trasplante,
    TipoCuidado::Poda,
    TipoCuidado::Limpieza,
    TipoCuidado::Pulverizacion,
    TipoCuidado::Personalizada,
];

pub(super) fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

/// `_editorHeading`: 18 encima y 12 debajo.
fn encabezado(texto: &'static str, tema: &Tema) -> Div {
    div().pt(px(18.0)).pb(px(12.0)).child(titulo(texto, tema))
}

pub(super) fn formulario(e: &EditorPlanta, tema: &Tema, window: &Window, cx: &Context<EditorPlanta>) -> impl IntoElement {
    let entrada = |c: C| entrada(e, c, tema, window, cx);
    let nombre = div().pb(px(12.0)).child(con_error(
        marco::con_etiqueta(tema, e.campo(C::Nombre), None, window, cx),
        e.sin_nombre.then_some("Este campo es obligatorio"),
        tema,
    ));
    div()
        .id("formulario-planta")
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .track_scroll(&e.desplazamiento)
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(encabezado("Identificación", tema))
        .child(nombre)
        .child(pareja(entrada(C::Comun), entrada(C::Cientifico)))
        .child(pareja(entrada(C::Cultivar), entrada(C::Ubicacion)))
        .child(div().pb(px(12.0)).child(fecha(e, tema, cx)))
        .child(entrada(C::Descripcion))
        .child(cuidados(e, tema, window, cx))
        .child(encabezado("Seguridad para gatos", tema))
        .child(seguridad(e, tema, cx))
        .child(hueco(12.0))
        .child(entrada(C::NotasSeguridad))
        .child(entrada(C::Fuentes))
        .child(encabezado("Rutinas automáticas", tema))
        .children(e.rutinas.iter().enumerate().map(|(n, r)| rutinas::tarjeta(n, r, tema, window, cx)))
        .child(
            ancho(boton::contorno_icono_tinta("anadir-rutina", i::ADD_ROUNDED, "Añadir rutina", tema))
                .on_click(cx.listener(|e, _, window, cx| e.anadir_rutina(window, cx))),
        )
        .child(encabezado("Organización", tema))
        .child(entrada(C::Etiquetas))
        .child(entrada(C::Notas))
}

/// `_input`: el campo con 12 debajo.
fn entrada(e: &EditorPlanta, c: C, tema: &Tema, window: &Window, cx: &Context<EditorPlanta>) -> Div {
    div().pb(px(12.0)).child(marco::con_etiqueta(tema, e.campo(c), None, window, cx))
}

/// «Cuidados»: luz, riego, humedad, temperatura, sustrato, abonado, poda,
/// propagación, trasplante y problemas.
fn cuidados(e: &EditorPlanta, tema: &Tema, window: &Window, cx: &Context<EditorPlanta>) -> Div {
    let entrada = |c: C| entrada(e, c, tema, window, cx);
    div()
        .flex()
        .flex_col()
        .child(encabezado("Cuidados", tema))
        .child(entrada(C::Luz))
        .child(entrada(C::Riego))
        .child(pareja(entrada(C::Humedad), entrada(C::Temperatura)))
        .child(entrada(C::Sustrato))
        .child(entrada(C::Abonado))
        .child(pareja(entrada(C::Poda), entrada(C::Propagacion)))
        .child(entrada(C::Trasplante))
        .child(entrada(C::Problemas))
}

/// Un botón dentro de la lista ocupa todo el ancho.
pub(super) fn ancho(b: gpui_kit::Stateful<Div>) -> gpui_kit::Stateful<Div> {
    b.w_full()
}

/// `_pair`: dos campos en una fila con 12 de separación.
fn pareja(primero: impl IntoElement, segundo: impl IntoElement) -> Div {
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(primero))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(segundo))
}

/// Texto de error bajo el campo (`errorText`): 12 px a 16 del borde.
pub(super) fn con_error(campo: impl IntoElement, error: Option<&'static str>, tema: &Tema) -> Div {
    let texto = error.map(|t| div().pt(px(4.0)).px(px(16.0)).child(Texto::new(t, tema.peligro).tam(12.0)));
    div().flex().flex_col().child(campo).children(texto)
}

/// `_dateButton`: «Fecha de adquisición» o «Adquirida el …».
fn fecha(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> impl IntoElement {
    let texto = match e.adquirida {
        Some(dia) => format!("Adquirida el {}", dia.format("%d/%m/%Y")),
        None => "Fecha de adquisición".to_owned(),
    };
    ancho(boton::contorno_icono_tinta("fecha-adquisicion", i::CALENDAR_TODAY_OUTLINED, texto, tema))
        .on_click(cx.listener(|e, _, _, cx| e.abrir_fecha(Fecha::Adquirida, cx)))
}

/// Desplegable «Clasificación».
fn seguridad(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> Div {
    let abrir = cx.listener(|e, _, _, cx| {
        e.menu = Some(Menu::Seguridad);
        cx.notify();
    });
    let lista = desplegable::campo("seguridad-planta", &Opcion::texto(etiqueta_seguridad(e.seguridad)), None, &e.medida_seguridad, tema).on_click(abrir);
    con_etiqueta(lista, "Clasificación", tema)
}

/// Un desplegable con `labelText`: la etiqueta siempre va sobre el borde.
pub(super) fn con_etiqueta(campo: impl IntoElement, etiqueta: &'static str, tema: &Tema) -> Div {
    div().relative().w_full().child(campo).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}

/// Campo con su etiqueta flotante (el editor de rutinas lo usa también).
pub(super) fn con_marco(c: &Entity<Campo>, tema: &Tema, window: &Window, cx: &App) -> Div {
    marco::con_etiqueta(tema, c, None, window, cx)
}

/// El desplegable abierto: opciones, la elegida y qué hacer al elegir.
pub(super) fn menu(e: &EditorPlanta, cx: &Context<EditorPlanta>) -> Option<AnyElement> {
    let abierto = e.menu?;
    let (opciones, elegida, limites): (Vec<Opcion>, usize, _) = match abierto {
        Menu::Seguridad => (
            SEGURIDADES.iter().map(|s| Opcion::texto(etiqueta_seguridad(*s))).collect(),
            SEGURIDADES.iter().position(|s| *s == e.seguridad).unwrap_or(0),
            e.medida_seguridad.limites(),
        ),
        Menu::Tipo(n) => {
            let r = e.rutinas.get(n)?;
            (TIPOS.iter().map(|t| Opcion::texto(etiqueta_cuidado(*t))).collect(), TIPOS.iter().position(|t| *t == r.tipo).unwrap_or(0), r.medida_tipo.limites())
        }
        Menu::Frecuencia(n) => {
            let r = e.rutinas.get(n)?;
            let elegida = rutinas::FRECUENCIAS.iter().position(|(f, _)| *f == r.frecuencia).unwrap_or(0);
            (rutinas::FRECUENCIAS.iter().map(|(_, t)| Opcion::texto(*t)).collect(), elegida, r.medida_frecuencia.limites())
        }
    };
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu = None;
                cx.notify();
            });
        })
    };
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| {
            elegir(e, abierto, n);
            e.menu = None;
            cx.notify();
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, limites, al_elegir, cerrar).prioridad(PRIORIDAD + 2).into_any_element())
}

fn elegir(e: &mut EditorPlanta, menu: Menu, n: usize) {
    match menu {
        Menu::Seguridad => e.seguridad = SEGURIDADES.get(n).copied().unwrap_or(e.seguridad),
        Menu::Tipo(r) => {
            if let (Some(r), Some(t)) = (e.rutinas.get_mut(r), TIPOS.get(n)) {
                r.tipo = *t;
            }
        }
        Menu::Frecuencia(r) => {
            if let (Some(r), Some((f, _))) = (e.rutinas.get_mut(r), rutinas::FRECUENCIAS.get(n)) {
                r.frecuencia = *f;
            }
        }
    }
}

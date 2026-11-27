//! Diálogos de Hoy: confirmar el borrado y las rutinas en pausa.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, SharedString};
use todo_ui_kit::boton;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::texto::Texto;

use super::{accion, PantallaHoy, Vista};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DialogoHoy {
    /// `seleccion`: viene de la barra de selección, que se cierra al borrar.
    Borrar { ids: Vec<String>, seleccion: bool },
    Rutinas,
}

fn cerrar(p: &mut PantallaHoy, cx: &mut Context<PantallaHoy>) {
    p.dialogo = None;
    cx.notify();
}

pub fn dialogo(v: &Vista, cx: &Context<PantallaHoy>) -> Option<AnyElement> {
    Some(match v.pantalla.dialogo.as_ref()? {
        DialogoHoy::Borrar { ids, seleccion } => borrar(v, ids, *seleccion, cx).into_any_element(),
        DialogoHoy::Rutinas => rutinas(v, cx).into_any_element(),
    })
}

/// Texto de `_confirmAndDeleteTasks`.
fn mensaje(v: &Vista, ids: &[String]) -> (&'static str, String) {
    let subtareas = v
        .espacio
        .estado
        .tareas
        .iter()
        .filter(|t| !ids.contains(&t.id) && t.tarea_padre.as_ref().is_some_and(|p| ids.contains(p)))
        .count();
    let extra = match subtareas {
        0 => String::new(),
        1 => " También se borrará su subtarea.".to_owned(),
        n => format!(" También se borrarán sus {n} subtareas."),
    };
    let existentes: Vec<_> = v.espacio.estado.tareas.iter().filter(|t| ids.contains(&t.id)).collect();
    let total = if existentes.is_empty() { ids.len() } else { existentes.len() };
    let texto = match existentes.as_slice() {
        [una] if total == 1 => format!("Se borrará «{}».{extra}", una.titulo),
        _ => format!("Se borrarán {total} tareas.{extra}"),
    };
    (if total == 1 { "Borrar tarea" } else { "Borrar tareas" }, texto)
}

fn borrar(v: &Vista, ids: &[String], seleccion: bool, cx: &Context<PantallaHoy>) -> Dialogo {
    let (titulo, texto) = mensaje(v, ids);
    let ids = ids.to_vec();
    let confirmar = boton::relleno_de_color("confirmar-borrar", "Borrar", v.tema.peligro, v.tema.m3_sobre_primario).on_click(cx.listener(
        move |p, _, _, cx| {
            cerrar(p, cx);
            p.borrar(ids.clone(), seleccion, cx);
        },
    ));
    Dialogo::new(titulo, dialogo::texto(texto, &v.tema), accion(cx, cerrar))
        .accion(boton::texto("cancelar-borrar", "Cancelar", &v.tema).on_click(cx.listener(|p, _, _, cx| cerrar(p, cx))))
        .accion(confirmar)
}

/// `_showPausedRoutines`: lista de 480 de ancho con «Reanudar» en cada una.
fn rutinas(v: &Vista, cx: &Context<PantallaHoy>) -> Dialogo {
    let filas = v.espacio.rutinas_pausadas().into_iter().map(|t| {
        let id = t.id.clone();
        let reanudar = boton::texto(SharedString::from(format!("reanudar-{}", t.id)), "Reanudar", &v.tema).on_click(cx.listener(
            move |p, _, _, cx| {
                p.cambiar(cx, |e| e.pausar_rutina(&id, false));
                if p.datos.read(cx).espacio.rutinas_pausadas().is_empty() {
                    cerrar(p, cx);
                }
            },
        ));
        div()
            .h(px(56.0))
            .pl(px(16.0))
            .pr(px(24.0))
            .flex()
            .items_center()
            .child(div().flex_1().min_w_0().child(Texto::new(SharedString::from(t.titulo.clone()), v.tema.m3_sobre_menu).tam(16.0).una_linea()))
            .child(div().w(px(16.0)))
            .child(reanudar)
    });
    let lista = div().id("rutinas-pausadas").w(px(480.0)).max_h(px(400.0)).overflow_y_scroll().flex().flex_col().children(filas);
    Dialogo::new("Rutinas en pausa", lista, accion(cx, cerrar))
        .accion(boton::texto("cerrar-rutinas", "Cerrar", &v.tema).on_click(cx.listener(|p, _, _, cx| cerrar(p, cx))))
}

//! Columna de la derecha: «Resumen de proyectos»
//! (`_ReferenceProjectSummaryPanel`) y «Próximas tareas»
//! (`_ReferenceProjectMilestonesPanel`).

use gpui_kit::{div, prelude::*, px, Context, Div};
use todo_aplicacion::{formato, Espacio};
use todo_dominio::tarea::Tarea;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::tareas::color_hito;
use super::PantallaProyectos;

/// Cuántos hitos se ven antes de «Ver todas las tareas».
const HITOS_VISIBLES: usize = 4;

pub(super) fn resumen(espacio: &Espacio, tema: &Tema) -> Div {
    let r = espacio.resumen_proyectos();
    let lineas = [
        (i::PLAY_CIRCLE_OUTLINE_ROUNDED, 0xFF70_835D, "Activos", "Proyectos en curso", r.activos),
        (i::PAUSE_CIRCLE_OUTLINE_ROUNDED, 0xFFF0_AA2B, "En pausa", "Temporalmente detenidos", r.en_pausa),
        (i::CHECK_CIRCLE_OUTLINE_ROUNDED, 0xFF7D_7A73, "Finalizados", "Completados", r.finalizados),
        (i::CALENDAR_TODAY_OUTLINED, 0xFF8D_8A84, "Próximos a vencer", "En los próximos 7 días", r.proximos),
    ];
    let mut panel = superficie(tema)
        .p(px(18.0))
        .flex()
        .flex_col()
        .child(Texto::titular("Resumen de proyectos", tema.texto_fuerte).tam(21.0))
        .child(div().h(px(10.0)));
    for (n, (icono, tono, titulo, subtitulo, valor)) in lineas.into_iter().enumerate() {
        if n > 0 {
            panel = panel.child(div().h(px(24.0)).flex().items_center().child(divisor(tema)));
        }
        panel = panel.child(linea(icono, argb(tono), titulo, subtitulo, valor, tema));
    }
    panel
}

/// `_ReferenceSummaryLine`.
fn linea(icono: char, tono: gpui_kit::Rgba, titulo: &'static str, subtitulo: &'static str, valor: usize, tema: &Tema) -> Div {
    let caja = div()
        .size(px(46.0))
        .flex_none()
        .rounded(px(14.0))
        .bg(con_alfa(tono, 0.1))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(icono, tono));
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(titulo, tema.texto_fuerte).tam(17.0).peso(700))
        .child(div().h(px(4.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    div()
        .flex()
        .items_center()
        .child(caja)
        .child(div().w(px(14.0)))
        .child(textos)
        .child(Texto::new(valor.to_string(), tema.texto_fuerte).tam(18.0).peso(600))
}

pub(super) fn hitos(p: &PantallaProyectos, tema: &Tema, cx: &Context<PantallaProyectos>) -> Div {
    let espacio = &p.datos.read(cx).espacio;
    let hitos = espacio.hitos();
    let cabecera = div()
        .pt(px(16.0))
        .px(px(18.0))
        .pb(px(12.0))
        .flex()
        .items_center()
        .child(div().flex_1().child(Texto::titular("Próximas tareas", tema.texto_fuerte).tam(21.0)))
        .child(Texto::cuerpo("Por fecha", tema.texto_fuerte));
    let mut panel = superficie(tema).flex().flex_col().child(cabecera);
    if hitos.is_empty() {
        panel = panel.child(div().px(px(18.0)).pb(px(18.0)).child(Texto::cuerpo("No hay hitos previstos.", tema.texto_suave)));
    }
    let visibles = &hitos[..hitos.len().min(HITOS_VISIBLES)];
    for (n, t) in visibles.iter().enumerate() {
        panel = panel.child(hito(espacio, t, tema));
        if n + 1 < visibles.len() {
            panel = panel.child(divisor(tema));
        }
    }
    let hay = !hitos.is_empty();
    // La tinta de `InkWell` queda bajo la tarjeta: no hay efecto al pasar.
    let pie = div()
        .id("project-upcoming-all")
        .pt(px(14.0))
        .px(px(18.0))
        .pb(px(14.0))
        .flex()
        .items_center()
        .when(hay, |d| d.cursor_pointer().on_click(cx.listener(|p, _, _, cx| p.ver_todas(true, cx))))
        .child(div().flex_1().child(Texto::cuerpo("Ver todas las tareas", tema.texto_suave)))
        .child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.m3_sobre_menu));
    panel.child(pie)
}

/// Un hito: icono del proyecto, nombre, tarea, fecha y punto de prioridad.
fn hito(espacio: &Espacio, t: &Tarea, tema: &Tema) -> Div {
    let proyecto = t.proyectos.first().and_then(|id| espacio.proyecto(id));
    let color = proyecto.map(|q| argb(q.color));
    let icono = match proyecto {
        Some(q) => Icono::guardado(q.icono, i::FOLDER_OPEN_ROUNDED, argb(q.color)),
        None => Icono::new(i::FLAG_ROUNDED, tema.m3_sobre_menu),
    };
    let caja = div()
        .size(px(44.0))
        .flex_none()
        .rounded(px(14.0))
        .bg(con_alfa(color.unwrap_or(argb(0xFFED_E5D8)), 0.14))
        .flex()
        .items_center()
        .justify_center()
        .child(icono);
    let nombre = proyecto.map_or(t.titulo.clone(), |q| q.nombre.clone());
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(nombre, tema.texto_fuerte).tam(17.0).peso(700).una_linea())
        .child(div().h(px(4.0)))
        .child(Texto::cuerpo(t.titulo.clone(), tema.texto_suave).max_lineas(2));
    let fecha = t.programada.as_ref().map_or("Sin fecha".to_owned(), |f| formato::fecha_corta(f.dia()));
    div()
        .pt(px(12.0))
        .px(px(18.0))
        .pb(px(12.0))
        .flex()
        .items_center()
        .child(caja)
        .child(div().w(px(12.0)))
        .child(textos)
        .child(div().w(px(12.0)))
        .child(div().w(px(82.0)).flex_none().child(Texto::cuerpo(fecha, tema.texto_fuerte).a_la_derecha().max_lineas(2)))
        .child(div().w(px(10.0)))
        .child(div().size(px(8.0)).flex_none().rounded_full().bg(color_hito(t.prioridad)))
}

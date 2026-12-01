//! Lateral del editor de proyectos (`_buildProjectAside`).

use gpui_kit::{div, prelude::*, px, Context, Div};
use todo_aplicacion::formato;
use todo_dominio::enumerados::{EstadoProyecto, PrioridadTarea};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::EditorProyecto;
use crate::editores::piezas::{caja_suave, chip_etiqueta, linea_resumen, tarjeta_lateral};

pub(super) fn lateral(e: &EditorProyecto, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    let iniciales = e.iniciales(cx);
    let resumen = resumen(e, iniciales.len(), tema, cx);
    let proximas = div().flex().flex_col().children(iniciales.iter().take(4).map(|t| {
        div()
            .pb(px(12.0))
            .flex()
            .items_center()
            .child(Icono::new(i::CALENDAR_MONTH_OUTLINED, argb(0xFF6A_6A60)).tam(18.0))
            .child(div().w(px(10.0)))
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(t.titulo.clone(), tema.texto_fuerte)))
            .child(Texto::cuerpo(formato::fecha_corta(t.dia), tema.texto_suave))
    }));
    let espacio = &e.datos.read(cx).espacio;
    let vinculadas: Vec<_> = espacio.estado.categorias.iter().filter(|c| c.activa && e.categorias.contains(&c.id)).collect();
    let mut columna = div()
        .flex()
        .flex_col()
        .child(tarjeta_lateral("Resumen", Some("Así se verá tu proyecto."), resumen, tema))
        .child(div().h(px(14.0)))
        .child(tarjeta_lateral("Próximas tareas con fecha límite", None, proximas, tema));
    if !vinculadas.is_empty() {
        let chips = vinculadas.iter().map(|c| chip_etiqueta(c.nombre.clone(), con_alfa(argb(c.color), 0.16), argb(c.color)));
        columna =
            columna.child(div().h(px(14.0))).child(tarjeta_lateral("Categorías vinculadas", None, div().flex().flex_wrap().gap(px(8.0)).children(chips), tema));
    }
    columna
}

/// Tarjeta «Resumen»: icono, nombre, estado, fecha, prioridad y tareas.
fn resumen(e: &EditorProyecto, iniciales: usize, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    caja_suave(tema)
        .w_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .child(e.icono.icono(argb(e.color)))
                .child(div().w(px(10.0)))
                .child(div().flex_1().min_w_0().child(Texto::new(e.titulo(cx), tema.texto_fuerte).tam(18.0).peso(700))),
        )
        .child(div().h(px(10.0)))
        .child(div().flex().child(insignia_estado(e.estado)))
        .child(div().h(px(14.0)))
        .child(linea_resumen(i::CALENDAR_TODAY_OUTLINED, formato::fecha_larga(e.objetivo), tema))
        .child(linea_resumen(i::FLAG_OUTLINED, texto_prioridad(e.prioridad), tema))
        .child(linea_resumen(i::FORMAT_LIST_BULLETED_ROUNDED, format!("{} tareas iniciales", iniciales), tema))
        .child(linea_resumen(i::EVENT_NOTE_OUTLINED, format!("{} con fecha límite", iniciales), tema))
}

/// `_projectStatusBadge`.
fn insignia_estado(estado: EstadoProyecto) -> Div {
    let (fondo, tinta, texto) = match estado {
        EstadoProyecto::Activo => (0xFFEA_F0DE, 0xFF70_835D, "Activo"),
        EstadoProyecto::Pausado => (0xFFF9_EED9, 0xFFC5_8B2D, "En pausa"),
        EstadoProyecto::Completado => (0xFFED_EDED, 0xFF6F_6F6F, "Completado"),
        EstadoProyecto::Cancelado => (0xFFF4_E3E3, 0xFF9D_5C5C, "Cancelado"),
    };
    div().flex_none().px(px(10.0)).py(px(5.0)).rounded_full().bg(argb(fondo)).child(Texto::cuerpo(texto, argb(tinta)).peso(600))
}

/// `_priorityLabel`.
fn texto_prioridad(prioridad: PrioridadTarea) -> &'static str {
    match prioridad {
        PrioridadTarea::Baja => "Baja prioridad",
        PrioridadTarea::Media => "Prioridad media",
        PrioridadTarea::Alta => "Alta prioridad",
        PrioridadTarea::Urgente => "Urgente",
    }
}

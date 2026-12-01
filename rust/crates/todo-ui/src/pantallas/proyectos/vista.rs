//! Proyecto abierto a pantalla completa (`_ReferenceProjectFullView`).

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Rgba};
use todo_aplicacion::proyectos::{actividad_completada, color_estado, dia_amable, etiqueta_estado, CifrasProyecto};
use todo_aplicacion::{formato, Espacio};
use todo_dominio::enumerados::EstadoTarea;
use todo_dominio::organizacion::Proyecto;
use todo_dominio::tarea::Tarea;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::{tablero, tareas, PantallaProyectos};

pub(super) fn vista(p: &PantallaProyectos, id: &str, tema: &Tema, cx: &Context<PantallaProyectos>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let Some(q) = espacio.proyecto(id) else {
        return div().into_any_element();
    };
    let tareas = espacio.tareas_de_proyecto(id);
    let cifras = espacio.cifras_de_proyecto(id);
    let abiertas: Vec<&Tarea> = tareas.iter().copied().filter(|t| t.estado == EstadoTarea::Activa).collect();
    let hechas: Vec<&Tarea> = tareas.iter().copied().filter(|t| t.estado == EstadoTarea::Completada).collect();
    let hoy = espacio.ahora().date();
    let color = argb(q.color);

    let datos = [
        cifras.limite.as_ref().map_or("Sin fecha límite".to_owned(), |f| format!("Fecha límite: {}", dia_amable(f, hoy))),
        format!("{} completado", cifras.porcentaje()),
        format!("{} abiertas de {} tareas", abiertas.len(), tareas.len()),
    ];
    let progreso = progreso(&cifras, (abiertas.len(), tareas.len()), color, tema);
    let lista = lista_tareas(espacio, &tareas, abiertas.len(), tema, cx);
    let lado = div()
        .w(px(360.0))
        .flex_none()
        .flex()
        .flex_col()
        .child(lista_lateral(espacio, "Próximas tareas", &abiertas[..abiertas.len().min(4)], false, tema))
        .child(div().h(px(14.0)))
        .child(lista_lateral(espacio, "Actividad reciente", &hechas[..hechas.len().min(4)], true, tema));
    div()
        .id("vista-proyecto")
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(migas(q, tema, cx))
        .child(div().h(px(18.0)).flex_none())
        .child(cabecera(espacio, q, &datos, tema))
        .child(div().h(px(24.0)).flex_none())
        .child(progreso)
        .child(div().h(px(22.0)).flex_none())
        .child(div().flex().items_start().child(div().flex_1().min_w_0().child(lista)).child(div().w(px(18.0)).flex_none()).child(lado))
        .into_any_element()
}

/// «‹ Proyectos / nombre», «Añadir tarea» y «Editar proyecto».
fn migas(q: &Proyecto, tema: &Tema, cx: &Context<PantallaProyectos>) -> Div {
    let volver = boton::texto_con_icono("volver-proyectos", i::CHEVRON_LEFT_ROUNDED, "Proyectos", tema).on_click(cx.listener(|p, _, _, cx| p.volver(cx)));
    let anadir = boton::accion_cabecera("anadir-tarea-proyecto", i::ADD_ROUNDED, "Añadir tarea")
        .on_click(cx.listener(|p, _, window, cx| p.editar_tarea(None, window, cx)));
    let id = q.id.clone();
    let editar = boton::contorno("editar-proyecto", tema)
        .child(Icono::new(i::EDIT_OUTLINED, tema.texto_fuerte).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta("Editar proyecto", tema.texto_fuerte))
        .on_click(cx.listener(move |p, _, window, cx| p.editar_proyecto(Some(id.clone()), window, cx)));
    div()
        .flex()
        .items_center()
        .child(volver)
        .child(Texto::cuerpo(format!("/ {}", q.nombre), tema.texto_suave))
        .child(div().flex_1())
        .child(anadir)
        .child(div().w(px(12.0)))
        .child(editar)
}

/// Icono de 72, nombre, descripción y la fila de estado, categoría y cifras.
fn cabecera(espacio: &Espacio, q: &Proyecto, datos: &[String], tema: &Tema) -> Div {
    let color = argb(q.color);
    let icono = div()
        .size(px(72.0))
        .flex_none()
        .rounded(px(18.0))
        .bg(con_alfa(color, 0.14))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::guardado(q.icono, i::FOLDER_OPEN_ROUNDED, color).tam(34.0));
    let estado = argb(color_estado(q.estado));
    let categoria = q.categorias.first().and_then(|c| espacio.estado.categoria(c));
    let etiquetas = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.0))
        .gap_y(px(10.0))
        .child(chip::etiqueta(etiqueta_estado(q.estado), con_alfa(estado, 0.16), estado, None))
        .children(categoria.map(|c| chip::etiqueta(&c.nombre, con_alfa(argb(c.color), 0.14), argb(c.color), None)))
        .children(datos.iter().map(|d| Texto::cuerpo(d.clone(), tema.texto_suave)));
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::titulo_pagina(q.nombre.clone(), tema.texto_fuerte))
        .child(div().h(px(8.0)))
        .child(
            div()
                .max_w(px(640.0))
                .child(Texto::new(if q.descripcion.is_empty() { " ".to_owned() } else { q.descripcion.clone() }, tema.texto_fuerte).tam(16.0).alto(1.35)),
        )
        .child(div().h(px(18.0)))
        .child(etiquetas);
    div().flex().items_start().child(icono).child(div().w(px(18.0)).flex_none()).child(textos)
}

/// `_ProjectFullMetric`: 128 de ancho con una raya a la izquierda.
fn metrica(valor: String, etiqueta: &'static str, tema: &Tema) -> Div {
    div()
        .w(px(128.0))
        .flex_none()
        .px(px(18.0))
        .border_l_1()
        .border_color(argb(0xFFE6_D9C8))
        .flex()
        .flex_col()
        .child(Texto::new(valor, tema.texto_fuerte).tam(24.0).peso(700).una_linea())
        .child(div().h(px(6.0)))
        .child(Texto::cuerpo(etiqueta, tema.texto_suave))
}

/// `_miniBadge`: píldora de 12 px.
fn insignia(texto: String, fondo: Rgba, tinta: Rgba) -> Div {
    div().flex_none().px(px(8.0)).py(px(4.0)).rounded_full().bg(fondo).child(Texto::new(texto, tinta).tam(12.0).una_linea())
}

/// «Tareas del proyecto» con todas sus tareas principales.
fn lista_tareas(espacio: &Espacio, tareas: &[&Tarea], abiertas: usize, tema: &Tema, cx: &Context<PantallaProyectos>) -> Div {
    let anadir = boton::texto_con_icono("anadir-tarea-lista", i::ADD_ROUNDED, "Añadir tarea", tema)
        .on_click(cx.listener(|p, _, window, cx| p.editar_tarea(None, window, cx)));
    let cabecera = div()
        .pt(px(16.0))
        .px(px(18.0))
        .pb(px(14.0))
        .flex()
        .items_center()
        .child(Texto::new("Tareas del proyecto", tema.texto_fuerte).tam(18.0).peso(700))
        .child(div().w(px(10.0)))
        .child(insignia(format!("{abiertas} abiertas"), argb(0xFFF0_ECE4), argb(0xFF6D_655B)))
        .child(div().flex_1())
        .child(anadir);
    let panel = superficie(tema).flex().flex_col().child(cabecera).child(divisor(tema));
    if tareas.is_empty() {
        return panel.child(div().p(px(18.0)).child(Texto::cuerpo("No hay tareas en este proyecto.", tema.texto_suave)));
    }
    panel.children(tareas::filas(espacio, tareas, "vista", tema, cx))
}

/// Barra de progreso y las cuatro métricas.
fn progreso(cifras: &CifrasProyecto, (abiertas, total): (usize, usize), color: Rgba, tema: &Tema) -> Div {
    let limite = cifras.limite.as_ref().map(|f| f.dia());
    let metricas = [
        (cifras.porcentaje(), "Completado"),
        (abiertas.to_string(), "Tareas abiertas"),
        (limite.map_or("-".to_owned(), |d| format!("{} {}", d.format("%-d"), formato::mes_corto(d))), "Fecha límite"),
        (total.to_string(), "Tareas totales"),
    ];
    superficie(tema)
        .p(px(22.0))
        .flex()
        .items_center()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::new("Progreso del proyecto", tema.texto_fuerte).tam(17.0).peso(700))
                .child(div().h(px(16.0)))
                .child(tablero::barra(cifras.progreso(), 8.0, color)),
        )
        .child(div().w(px(28.0)))
        .children(metricas.into_iter().map(|(valor, etiqueta)| metrica(valor, etiqueta, tema)))
}

/// `_ProjectFullSidebarList`: «Próximas tareas» o «Actividad reciente».
fn lista_lateral(espacio: &Espacio, titulo: &'static str, tareas: &[&Tarea], hechas: bool, tema: &Tema) -> Div {
    let hoy = espacio.ahora().date();
    let panel = superficie(tema).p(px(18.0)).flex().flex_col().child(Texto::new(titulo, tema.texto_fuerte).tam(18.0).peso(700)).child(div().h(px(14.0)));
    if tareas.is_empty() {
        let vacio = if hechas { "Sin actividad reciente." } else { "No hay tareas próximas." };
        return panel.child(Texto::cuerpo(vacio, tema.texto_suave));
    }
    panel.children(tareas.iter().map(|t| {
        let categoria = t.categorias.first().and_then(|c| espacio.estado.categoria(c));
        let color = categoria.map_or(argb(0xFF70_835D), |c| argb(c.color));
        let icono = match categoria {
            Some(c) => Icono::guardado(c.icono, i::TASK_ALT_ROUNDED, color),
            None => Icono::new(i::TASK_ALT_ROUNDED, color),
        };
        let caja = div().size(px(34.0)).flex_none().rounded(px(10.0)).bg(con_alfa(color, 0.14)).flex().items_center().justify_center().child(icono.tam(18.0));
        let linea = if hechas { actividad_completada(t, hoy) } else { t.programada.as_ref().map_or("Sin fecha".to_owned(), |f| dia_amable(f, hoy)) };
        let textos = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(Texto::new(t.titulo.clone(), tema.texto_fuerte).peso(600).max_lineas(2))
            .child(div().h(px(4.0)))
            .child(Texto::new(linea, tema.texto_suave).tam(13.0));
        div()
            .pb(px(14.0))
            .flex()
            .items_start()
            .child(caja)
            .child(div().w(px(10.0)))
            .child(textos)
            .when_some(categoria, |d, c| d.child(div().w(px(8.0))).child(insignia(c.nombre.clone(), con_alfa(argb(c.color), 0.14), argb(c.color))))
    }))
}

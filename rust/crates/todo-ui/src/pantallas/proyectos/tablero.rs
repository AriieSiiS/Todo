//! «Mis proyectos» (`_ReferenceProjectsBoard` y `_ReferenceProjectRow`).

use gpui_kit::{div, prelude::*, px, Context, Div, MouseButton, Rgba, SharedString};
use todo_aplicacion::formato;
use todo_aplicacion::proyectos::CifrasProyecto;
use todo_aplicacion::Espacio;
use todo_dominio::organizacion::Proyecto;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::{borde_de_color, divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::{MenuAbierto, PantallaProyectos};

pub(super) fn tablero(p: &PantallaProyectos, ids: &[String], elegido: Option<&str>, tema: &Tema, cx: &Context<PantallaProyectos>) -> Div {
    let cuenta = div().px(px(10.0)).py(px(4.0)).rounded(px(12.0)).bg(tema.panel_alt).child(Texto::cuerpo(ids.len().to_string(), tema.texto_suave));
    let cabecera = div()
        .pt(px(14.0))
        .pb(px(14.0))
        .px(px(18.0))
        .flex()
        .items_center()
        .child(Texto::titular("Mis proyectos", tema.texto_fuerte).tam(21.0))
        .child(div().w(px(10.0)))
        .child(cuenta);
    let lista = if ids.is_empty() {
        div().flex_1().flex().items_center().justify_center().child(Texto::cuerpo("No hay proyectos para este filtro.", tema.texto_suave)).into_any_element()
    } else {
        let espacio = &p.datos.read(cx).espacio;
        let filas: Vec<_> = ids.iter().filter_map(|id| espacio.proyecto(id)).map(|q| fila(espacio, q, elegido == Some(q.id.as_str()), tema, cx)).collect();
        div().id("lista-proyectos").flex_1().min_h_0().overflow_y_scroll().p(px(10.0)).flex().flex_col().gap(px(8.0)).children(filas).into_any_element()
    };
    superficie(tema).size_full().flex().flex_col().child(cabecera).child(divisor(tema)).child(lista)
}

/// Fila de un proyecto: icono, nombre, avance, tareas, fecha, categoría y «…».
fn fila(espacio: &Espacio, q: &Proyecto, elegida: bool, tema: &Tema, cx: &Context<PantallaProyectos>) -> impl IntoElement {
    let color = argb(q.color);
    let cifras = espacio.cifras_de_proyecto(&q.id);
    let (icono, nombre) = identidad(q, color, tema);
    let [avance, tareas, fecha] = columnas(&cifras, color, tema);
    let etiqueta = etiqueta(espacio, q);
    let mas = boton_mas(q, tema, cx);
    let (elegir, abrir) = (q.id.clone(), q.id.clone());
    let borde = if elegida { borde_de_color(tema.acento, 20.0).border(px(1.4)) } else { borde_de_color(tema.borde_panel, 20.0) };
    div()
        .id(SharedString::from(format!("proyecto-{}", q.id)))
        .relative()
        .flex_none()
        .pt(px(16.0))
        .pb(px(16.0))
        .px(px(18.0))
        .rounded(px(20.0))
        .bg(tema.panel)
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(move |p, ev: &gpui_kit::ClickEvent, _, cx| {
            if ev.click_count() >= 2 {
                p.abrir(&abrir, cx);
            } else {
                p.elegir(&elegir, cx);
            }
        }))
        .child(borde)
        .child(icono)
        .child(div().w(px(18.0)).flex_none())
        .child(nombre)
        .child(div().w(px(18.0)).flex_none())
        .child(avance)
        .child(div().w(px(18.0)).flex_none())
        .child(tareas)
        .child(div().w(px(18.0)).flex_none())
        .child(fecha)
        .child(div().w(px(12.0)).flex_none())
        .child(etiqueta)
        .child(mas)
}

/// Chip de la primera categoría en una columna de 132.
fn etiqueta(espacio: &Espacio, q: &Proyecto) -> Div {
    let categoria = q.categorias.first().and_then(|c| espacio.estado.categoria(c));
    div().w(px(132.0)).flex_none().flex().children(categoria.map(|c| chip::etiqueta(&c.nombre, con_alfa(argb(c.color), 0.14), argb(c.color), None)))
}

/// Icono del proyecto en su caja de 52 y la columna de nombre y descripción.
fn identidad(q: &Proyecto, color: Rgba, tema: &Tema) -> (Div, Div) {
    let icono = div()
        .size(px(52.0))
        .flex_none()
        .rounded(px(16.0))
        .bg(con_alfa(color, 0.12))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::guardado(q.icono, i::FOLDER_OPEN_ROUNDED, color).tam(28.0));
    let nombre = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(q.nombre.clone(), tema.texto_fuerte).tam(18.0).peso(700).una_linea())
        .child(div().h(px(4.0)))
        // Como `Text('')` de Flutter, sin descripción ocupa igual su línea.
        .child(Texto::cuerpo(if q.descripcion.is_empty() { " ".to_owned() } else { q.descripcion.clone() }, tema.texto_suave).alto(1.3).una_linea());
    (icono, nombre)
}

/// Columnas de avance, tareas abiertas y fecha límite.
fn columnas(cifras: &CifrasProyecto, color: Rgba, tema: &Tema) -> [Div; 3] {
    let avance = columna(86.0, true).child(Texto::new(cifras.porcentaje(), tema.texto_fuerte).tam(16.0).peso(600)).child(div().h(px(8.0))).child(barra(
        cifras.progreso(),
        5.0,
        color,
    ));
    let tareas = columna(110.0, false)
        .child(Texto::new(format!("{} / {}", cifras.abiertas, cifras.total), tema.texto_fuerte).tam(16.0).peso(600))
        .child(div().h(px(4.0)))
        .child(Texto::cuerpo("tareas abiertas", tema.texto_suave));
    let (dia, mes) = match &cifras.limite {
        None => ("Sin fecha".to_owned(), "límite".to_owned()),
        Some(f) => (formato::etiqueta_dia(f.dia()), format!("{} de {}", f.dia().format("%-d"), formato::mes_corto(f.dia()))),
    };
    let fecha = columna(118.0, false)
        .child(
            div()
                .flex()
                .items_center()
                .child(Icono::new(i::CALENDAR_TODAY_OUTLINED, tema.acento).tam(16.0))
                .child(div().w(px(8.0)))
                .child(div().flex_1().min_w_0().child(Texto::new(dia, tema.texto_fuerte).peso(600))),
        )
        .child(div().h(px(4.0)))
        .child(Texto::cuerpo(mes, tema.texto_suave));
    [avance, tareas, fecha]
}

/// «…» con el menú del proyecto.
fn boton_mas(q: &Proyecto, tema: &Tema, cx: &Context<PantallaProyectos>) -> impl IntoElement {
    let medida = Medida::default();
    let id = q.id.clone();
    let mas = div().relative().child(boton::de_icono(SharedString::from(format!("mas-{}", q.id)), i::MORE_HORIZ_ROUNDED, tema.m3_icono)).child(medida.capa());
    mas.on_mouse_down(
        MouseButton::Left,
        cx.listener(move |p, _, _, cx| {
            cx.stop_propagation();
            p.abrir_menu(MenuAbierto::Proyecto(id.clone(), medida.ancla()), cx);
        }),
    )
}

fn columna(ancho: f32, centrada: bool) -> Div {
    div().w(px(ancho)).flex_none().flex().flex_col().when(centrada, |d| d.items_center())
}

/// `LinearProgressIndicator` redondo: fondo `0xFFE8E1D6` y el avance del color.
pub(super) fn barra(progreso: f32, alto: f32, color: gpui_kit::Rgba) -> Div {
    div()
        .w_full()
        .h(px(alto))
        .rounded_full()
        .overflow_hidden()
        .bg(argb(0xFFE8_E1D6))
        .child(div().h_full().w(gpui_kit::relative(progreso.clamp(0.0, 1.0))).bg(color))
}

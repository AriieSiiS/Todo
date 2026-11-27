//! Panel «Detalle de categoría» (`_ReferenceCategoryDetailPanel`).

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, SharedString};
use todo_aplicacion::categorias::{es_rutina, etiqueta_recurrencia, linea_rutina};
use todo_aplicacion::Espacio;
use todo_dominio::enumerados::EstadoProyecto;
use todo_dominio::organizacion::Categoria;
use todo_dominio::tarea::Tarea;
use todo_ui_kit::chip::etiqueta;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{tarjeta, PantallaCategorias};
use crate::editores::tarea::Apertura;

pub fn panel(espacio: &Espacio, c: &Categoria, p: &PantallaCategorias, tema: &Tema, cx: &Context<PantallaCategorias>) -> AnyElement {
    let tareas = espacio.tareas_de_categoria(&c.id);
    let raiz: Vec<&Tarea> = tareas.iter().copied().filter(|t| t.tarea_padre.is_none()).collect();
    let rutinas: Vec<&Tarea> = raiz.iter().copied().filter(|t| es_rutina(t)).collect();
    let todas = p.rutinas_abiertas.as_deref() == Some(c.id.as_str());
    let proyectos: Vec<_> = espacio.estado.proyectos.iter().filter(|x| x.categorias.contains(&c.id)).take(3).collect();
    superficie(tema)
        .flex()
        .flex_col()
        .child(cabecera(c, tema, cx))
        .child(divisor(tema))
        .child(seccion(i::THUMB_UP_OFF_ALT_ROUNDED, "Tareas", Some(nueva_tarea(tema, cx)), lista_tareas(&raiz, tema, cx), tema))
        .child(divisor(tema))
        .child(seccion(i::EVENT_NOTE_ROUNDED, "Rutinas", None, lista_rutinas(&c.id, &rutinas, todas, tema, cx), tema))
        .child(divisor(tema))
        .child(seccion(i::FOLDER_OPEN_ROUNDED, "Proyectos", None, lista_proyectos(&proyectos, tema), tema))
        .into_any_element()
}

fn cabecera(c: &Categoria, tema: &Tema, cx: &Context<PantallaCategorias>) -> impl IntoElement {
    let descripcion = if c.descripcion.is_empty() {
        "Área clave para organizar tareas, rutinas y proyectos relacionados.".to_owned()
    } else {
        c.descripcion.clone()
    };
    let editar = boton::contorno("editar-categoria", tema)
        .child(Icono::new(i::EDIT_OUTLINED, tema.texto_fuerte).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta("Editar", tema.texto_fuerte))
        .on_click({
            let id = c.id.clone();
            cx.listener(move |p, _, window, cx| p.abrir_categoria(Some(id.clone()), window, cx))
        });
    let medida = Medida::default();
    let capa = medida.capa();
    let mas = boton::de_icono("menu-categoria", i::MORE_HORIZ_ROUNDED, tema.m3_icono).on_click(cx.listener(move |p, _, _, cx| {
        p.menu = Some(medida.ancla());
        cx.notify();
    }));
    let fila = div()
        .flex()
        .items_center()
        .child(tarjeta::icono(c, 44.0))
        .child(div().w(px(14.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::titular(SharedString::from(c.nombre.clone()), tema.texto_fuerte).una_linea()))
        .child(editar)
        .child(div().w(px(8.0)).flex_none())
        .child(div().relative().child(mas).child(capa));
    div()
        .pt(px(18.0))
        .px(px(18.0))
        .pb(px(16.0))
        .flex()
        .flex_col()
        .child(Texto::new("Detalle de categoría", tema.texto_suave))
        .child(div().h(px(18.0)))
        .child(fila)
        .child(div().h(px(16.0)))
        .child(Texto::new(SharedString::from(descripcion), tema.texto_fuerte).alto(1.45))
}

/// `_CategoryDetailSection`: icono, título y contenido con 18/16 de margen.
fn seccion(icono: char, titulo: &'static str, final_: Option<AnyElement>, contenido: impl IntoElement, tema: &Tema) -> Div {
    let cabecera = div()
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.acento).tam(18.0))
        .child(div().w(px(10.0)))
        .child(div().flex_1().child(Texto::new(titulo, tema.texto_fuerte).tam(17.0).peso(600)))
        .children(final_);
    div().px(px(18.0)).py(px(16.0)).flex().flex_col().child(cabecera).child(div().h(px(14.0))).child(contenido)
}

/// «+» de Tareas: una tarea nueva, sin categoría puesta (como en Flutter).
fn nueva_tarea(tema: &Tema, cx: &Context<PantallaCategorias>) -> AnyElement {
    boton::de_icono("nueva-tarea-categoria", i::ADD_ROUNDED, tema.m3_icono)
        .on_click(cx.listener(|p, _, window, cx| p.abrir_tarea(Apertura::default(), window, cx)))
        .into_any_element()
}

fn lista_tareas(raiz: &[&Tarea], tema: &Tema, cx: &Context<PantallaCategorias>) -> Div {
    let lista = div().flex().flex_col();
    if raiz.is_empty() {
        return lista.child(div().py(px(2.0)).child(Texto::new("No hay tareas todavía.", tema.texto_suave)));
    }
    lista.children(raiz.iter().take(4).map(|t| fila_tarea(t, tema, cx)))
}

fn fila_tarea(t: &Tarea, tema: &Tema, cx: &Context<PantallaCategorias>) -> impl IntoElement {
    let tipo = if t.rutina_pausada {
        "En pausa".to_owned()
    } else if t.recurrencia.es_recurrente() {
        etiqueta_recurrencia(t)
    } else {
        "Tarea única".to_owned()
    };
    let id = t.id.clone();
    let editar = boton::de_icono(SharedString::from(format!("editar-{}", t.id)), i::MORE_HORIZ_ROUNDED, tema.m3_icono).on_click(
        cx.listener(move |p, _, window, cx| p.abrir_tarea(Apertura { tarea: Some(id.clone()), ..Apertura::default() }, window, cx)),
    );
    div()
        .pb(px(12.0))
        .flex()
        .items_center()
        .child(div().size(px(18.0)).flex_none().rounded_full().border_1().border_color(tema.borde_panel))
        .child(div().w(px(12.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(SharedString::from(t.titulo.clone()), tema.texto_fuerte).tam(16.0)))
        .child(div().w(px(8.0)))
        .when(t.recurrencia.es_recurrente(), |d| {
            d.child(etiqueta("Rutina", argb(0xFFE3_F4F3), argb(0xFF5E_9B97), None)).child(div().w(px(8.0)))
        })
        .child(etiqueta(&tipo, argb(0xFFF4_F1EC), argb(0xFF7D_7A73), None))
        .child(editar)
}

/// Codo de las filas de rutinas y proyectos: 18 × 52 con borde izquierdo e inferior.
fn codo(tema: &Tema) -> impl IntoElement {
    div().w(px(18.0)).h(px(52.0)).mr(px(12.0)).flex_none().border_l_1().border_b_1().border_color(tema.borde_panel)
}

fn lista_rutinas(categoria: &str, rutinas: &[&Tarea], todas: bool, tema: &Tema, cx: &Context<PantallaCategorias>) -> Div {
    let visibles = if todas { rutinas.len() } else { rutinas.len().min(2) };
    let filas = rutinas[..visibles].iter().map(|t| {
        let id = t.id.clone();
        let pausada = t.rutina_pausada;
        let boton = boton::texto(SharedString::from(format!("pausar-{}", t.id)), if pausada { "Reanudar" } else { "Pausar" }, tema)
            .on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.pausar_rutina(&id, !pausada))));
        div()
            .pb(px(12.0))
            .flex()
            .items_start()
            .child(codo(tema))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(Texto::new(SharedString::from(t.titulo.clone()), tema.texto_fuerte).tam(16.0))
                    .child(div().h(px(4.0)))
                    .child(Texto::new(SharedString::from(linea_rutina(t)), tema.texto_suave)),
            )
            .child(boton)
    });
    let pie = if rutinas.len() > 2 {
        let (icono, texto) = if todas {
            (i::EXPAND_LESS_ROUNDED, "Ver menos rutinas".to_owned())
        } else {
            (i::EXPAND_MORE_ROUNDED, format!("Ver todas las rutinas ({})", rutinas.len()))
        };
        let categoria = categoria.to_owned();
        let color = tema.m3_primario;
        div()
            .id("ver-rutinas")
            .h(px(34.0))
            .flex()
            .items_center()
            .self_start()
            .cursor_pointer()
            .rounded_full()
            .hover(move |s| s.bg(con_alfa(color, 0.08)))
            .on_click(cx.listener(move |p, _, _, cx| {
                p.rutinas_abiertas = if todas { None } else { Some(categoria.clone()) };
                cx.notify();
            }))
            .child(Icono::new(icono, color).tam(18.0))
            .child(div().w(px(8.0)))
            .child(boton::etiqueta(texto, color))
            .into_any_element()
    } else {
        Texto::new(format!("Rutinas ({})", rutinas.len()), tema.texto_suave).into_any_element()
    };
    div().flex().flex_col().children(filas).child(pie)
}

fn lista_proyectos(proyectos: &[&todo_dominio::organizacion::Proyecto], tema: &Tema) -> Div {
    let filas = proyectos.iter().map(|x| {
        let (texto, color) = estado_proyecto(x.estado);
        div()
            .pb(px(12.0))
            .flex()
            .items_center()
            .child(codo(tema))
            .child(div().flex_1().min_w_0().child(Texto::new(SharedString::from(x.nombre.clone()), tema.texto_fuerte).tam(16.0)))
            .child(etiqueta(texto, con_alfa(color, 0.14), color, None))
    });
    div()
        .flex()
        .flex_col()
        .children(filas)
        .child(Texto::new(format!("Ver todos los proyectos ({})", proyectos.len()), tema.texto_suave))
}

/// `_projectStatusLabel` y `_projectStatusColor`.
pub fn estado_proyecto(estado: EstadoProyecto) -> (&'static str, gpui_kit::Rgba) {
    match estado {
        EstadoProyecto::Activo => ("Activo", argb(0xFF70_835D)),
        EstadoProyecto::Pausado => ("En pausa", argb(0xFFF0_AA2B)),
        EstadoProyecto::Completado => ("Finalizado", argb(0xFF7D_7A73)),
        EstadoProyecto::Cancelado => ("Cancelado", argb(0xFFE0_6B58)),
    }
}

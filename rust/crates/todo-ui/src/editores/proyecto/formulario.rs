//! Formulario del editor de proyectos (`_buildProjectForm`).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Entity, SharedString, Window};
use todo_aplicacion::formato;
use todo_dominio::enumerados::{EstadoProyecto, PrioridadTarea};
use todo_ui_kit::campo::Campo;
use todo_ui_kit::color::hex;
use todo_ui_kit::icono::{Icono, Simbolo};
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::segmentado::{botones, segmentado, Eleccion};
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{chip, iconos as i, marco, Tema};

use super::{iniciales, EditorProyecto, Fecha};
use crate::editores::aviso::texto_aviso;
use crate::editores::etiqueta;
use crate::editores::piezas::{caja_suave, circulos_color, contador};

const ICONOS: [char; 5] = [i::CELEBRATION_ROUNDED, i::CHAIR_ROUNDED, i::EMOJI_EMOTIONS_OUTLINED, i::SPORTS_GYMNASTICS_ROUNDED, i::MENU_BOOK_ROUNDED];
const ESTADOS: [(EstadoProyecto, &str); 3] =
    [(EstadoProyecto::Activo, "Activo"), (EstadoProyecto::Pausado, "En pausa"), (EstadoProyecto::Completado, "Completado")];
/// Recordatorios rápidos.
const AVISOS: [i64; 4] = [5, 30, 60, 1440];
/// Borde de las casillas de icono y del icono elegido.
const BORDE_CLARO: u32 = 0xFFE2_D5C4;
const BORDE_ELEGIDO: u32 = 0xFF70_835D;

pub(super) fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

/// Etiqueta, `separacion` y el control.
fn seccion(texto: &'static str, separacion: f32, control: impl IntoElement, tema: &Tema) -> Div {
    div().flex().flex_col().child(etiqueta(texto, tema)).child(hueco(separacion)).child(control)
}

/// Dos columnas iguales (`Expanded` + `Expanded`).
fn dos(a: impl IntoElement, b: impl IntoElement, separacion: f32) -> Div {
    div().flex().items_start().child(div().flex_1().min_w_0().child(a)).child(div().w(px(separacion)).flex_none()).child(div().flex_1().min_w_0().child(b))
}

pub(super) fn formulario(e: &EditorProyecto, tema: &Tema, window: &Window, cx: &mut Context<EditorProyecto>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(dos(seccion("Nombre del proyecto", 6.0, nombre(e, tema, window, cx), tema), seccion("Estado", 6.0, estado(e, tema, window, cx), tema), 20.0))
        .child(hueco(18.0))
        .child(dos(seccion("Descripción", 6.0, campo(&e.descripcion, 300, tema, window, cx), tema), icono_y_color(e, tema, cx), 20.0))
        .child(hueco(18.0))
        .child(dos(seccion("Fecha objetivo", 6.0, fecha(e, tema, cx), tema), seccion("Prioridad general", 6.0, prioridad(e, tema, cx), tema), 18.0))
        .child(hueco(18.0))
        .child(seccion("Categorías relacionadas", 8.0, categorias(e, tema, cx), tema))
        .child(hueco(18.0))
        .child(iniciales::seccion(e, tema, cx))
        .child(hueco(18.0))
        .child(
            div()
                .flex()
                .items_start()
                .child(div().flex_1().min_w_0().child(seccion("Notas", 6.0, campo(&e.notas, 1000, tema, window, cx), tema)))
                .child(div().w(px(18.0)).flex_none())
                .child(div().w(px(300.0)).flex_none().child(avisos(e, tema, cx))),
        )
}

/// Caja de un campo con su contador «N/máximo».
fn campo(campo: &Entity<Campo>, maximo: usize, tema: &Tema, window: &Window, cx: &Context<EditorProyecto>) -> Div {
    let c = campo.read(cx);
    let enfocado = c.enfocado(window);
    let largo = c.texto().encode_utf16().count();
    marco::campo(tema, enfocado, None, campo.clone(), contador(largo, maximo, enfocado || largo > 0, tema))
}

fn nombre(e: &EditorProyecto, tema: &Tema, window: &Window, cx: &Context<EditorProyecto>) -> Div {
    campo(&e.nombre, 100, tema, window, cx)
}

/// `SegmentedButton` de tres estados (un proyecto cancelado no marca ninguno).
fn estado(e: &EditorProyecto, tema: &Tema, window: &Window, cx: &Context<EditorProyecto>) -> Div {
    let elegido = ESTADOS.iter().position(|(estado, _)| *estado == e.estado).unwrap_or(usize::MAX);
    let textos: Vec<&'static str> = ESTADOS.iter().map(|(_, t)| *t).collect();
    let editor = cx.weak_entity();
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = editor.update(cx, |e, cx| e.cambiar(cx, |e| e.estado = ESTADOS[n].0));
    });
    div().flex().child(botones("estado-proyecto", &textos, Eleccion { elegida: elegido, al_elegir }, tema, window))
}

/// Caja «Color personalizado»: muestra y código; abre el selector.
fn personalizado(valor: u32, tema: &Tema, cx: &Context<EditorProyecto>) -> gpui_kit::Stateful<Div> {
    caja_suave(tema)
        .id("color-personalizado")
        .p(px(10.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(|e, _, window, cx| e.abrir_color(window, cx)))
        .child(div().size(px(28.0)).flex_none().rounded_full().bg(argb(valor)))
        .child(div().w(px(10.0)))
        .child(Icono::new(i::EDIT_OUTLINED, argb(0xFF6A_665F)).tam(18.0))
        .child(div().w(px(10.0)))
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(hex(valor), tema.texto_fuerte)))
}

/// Iconos, colores y «Color personalizado».
fn icono_y_color(e: &EditorProyecto, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    let color = argb(e.color);
    let casilla = |id: &'static str, n: usize, borde: u32| {
        div()
            .id((id, n))
            .size(px(40.0))
            .flex_none()
            .rounded(px(12.0))
            .bg(tema.m3_contenedor_maximo)
            .border_1()
            .border_color(argb(borde))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
    };
    let fijos = ICONOS.iter().enumerate().map(|(n, &codigo)| {
        let simbolo = Simbolo::material(codigo);
        let borde = if e.icono == simbolo { BORDE_ELEGIDO } else { BORDE_CLARO };
        casilla("icono-proyecto", n, borde).on_click(cx.listener(move |e, _, _, cx| e.cambiar(cx, |e| e.icono = simbolo))).child(Icono::new(codigo, color))
    });
    let mas = casilla("icono-proyecto-mas", 0, BORDE_CLARO)
        .on_click(cx.listener(|e, _, _, cx| e.abrir_icono(cx)))
        .child(Icono::new(i::MORE_HORIZ_ROUNDED, tema.m3_sobre_menu));
    let personalizado = personalizado(e.color, tema, cx);
    div()
        .flex()
        .flex_col()
        .child(etiqueta("Icono y color", tema))
        .child(hueco(6.0))
        .child(div().flex().flex_wrap().gap(px(8.0)).children(fijos).child(mas))
        .child(hueco(12.0))
        .child(circulos_color(e.color, cx, |e: &mut EditorProyecto, valor, cx| e.cambiar(cx, |e| e.color = valor)))
        .child(hueco(12.0))
        .child(seccion("Color personalizado", 6.0, personalizado, tema))
}

/// `_pickerField` con la fecha larga.
fn fecha(e: &EditorProyecto, tema: &Tema, cx: &Context<EditorProyecto>) -> impl IntoElement {
    let valor = Texto::cuerpo(formato::fecha_larga(e.objetivo), tema.texto_fuerte).una_linea();
    div()
        .id("fecha-objetivo")
        .cursor_pointer()
        .child(marco::campo(tema, false, Some(i::CALENDAR_TODAY_OUTLINED), valor, None))
        .on_click(cx.listener(|e, _, window, cx| e.abrir_fecha(Fecha::Objetivo, window, cx)))
}

/// Urgente se ve como Alta.
fn prioridad(e: &EditorProyecto, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    let elegida = match e.prioridad {
        PrioridadTarea::Baja => 0,
        PrioridadTarea::Media => 1,
        PrioridadTarea::Alta | PrioridadTarea::Urgente => 2,
    };
    let editor = cx.weak_entity();
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let prioridad = [PrioridadTarea::Baja, PrioridadTarea::Media, PrioridadTarea::Alta][n];
        let _ = editor.update(cx, |e, cx| e.cambiar(cx, |e| e.prioridad = prioridad));
    });
    segmentado("prioridad-proyecto", &["Baja", "Media", "Alta"], elegida, al_elegir, tema)
}

/// Un `FilterChip` por categoría activa.
fn categorias(e: &EditorProyecto, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    let espacio = &e.datos.read(cx).espacio;
    let chips = espacio.estado.categorias.iter().filter(|c| c.activa).map(|c| {
        let id = c.id.clone();
        let elegida = e.categorias.contains(&c.id);
        chip::de_color(SharedString::from(format!("categoria-{}", c.id)), c.nombre.clone(), argb(c.color), elegida, tema).on_click(cx.listener(
            move |e, _, _, cx| {
                e.cambiar(cx, |e| {
                    if elegida {
                        e.categorias.retain(|x| *x != id);
                    } else {
                        e.categorias.push(id.clone());
                    }
                })
            },
        ))
    });
    div().flex().flex_wrap().gap(px(chip::SEPARACION)).children(chips)
}

/// Recordatorios y «Sincronizar con calendario».
fn avisos(e: &EditorProyecto, tema: &Tema, cx: &Context<EditorProyecto>) -> Div {
    let mut chips: Vec<AnyElement> = AVISOS
        .iter()
        .map(|&minutos| {
            chip::filtro(
                SharedString::from(format!("aviso-{minutos}")),
                texto_aviso(minutos),
                Some(i::NOTIFICATIONS_NONE_ROUNDED),
                e.minutos_aviso == minutos,
                tema,
            )
            .on_click(cx.listener(move |e, _, _, cx| e.cambiar(cx, |e| e.minutos_aviso = minutos)))
            .into_any_element()
        })
        .collect();
    let personalizar = if AVISOS.contains(&e.minutos_aviso) { "Personalizar".to_owned() } else { texto_aviso(e.minutos_aviso) };
    chips.push(
        chip::accion("personalizar-aviso", personalizar, i::ADD_ROUNDED, tema)
            .on_click(cx.listener(|e, _, window, cx| e.abrir_aviso(window, cx)))
            .into_any_element(),
    );
    let conectado = e.calendario_conectado(cx);
    let alternar = interruptor("sincronizar-proyecto", e.sincronizar, tema)
        .when(conectado, |d| d.on_click(cx.listener(|e, _, _, cx| e.cambiar(cx, |e| e.sincronizar = !e.sincronizar))))
        .when(!conectado, |d| d.opacity(0.38).cursor_default());
    let calendario = caja_suave(tema)
        .px(px(12.0))
        .py(px(10.0))
        .flex()
        .items_center()
        .child(Icono::new(i::CALENDAR_MONTH_ROUNDED, argb(0xFF4A_82D9)))
        .child(div().w(px(10.0)))
        .child(div().flex_1().min_w_0().child(Texto::cuerpo("Google Calendar", tema.texto_fuerte).max_lineas(2)))
        .child(alternar);
    div()
        .flex()
        .flex_col()
        .child(seccion("Recordatorios", 8.0, div().flex().flex_wrap().gap(px(chip::SEPARACION)).children(chips), tema))
        .child(hueco(18.0))
        .child(seccion("Sincronizar con calendario", 8.0, calendario, tema))
}

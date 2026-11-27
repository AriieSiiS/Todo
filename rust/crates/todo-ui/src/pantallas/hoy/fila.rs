//! Filas del tablero (`_ReferenceTaskRow`, `_ReferenceSubtaskRow` y
//! `_ReferenceCompletedRow`).

use std::time::Duration;

use gpui_kit::{div, prelude::*, px, Animation, AnimationExt, AnyElement, Context, Div, MouseButton, MouseDownEvent, Rgba, SharedString};
use todo_aplicacion::hoy::{tarde, Completada};
use todo_aplicacion::formato;
use todo_dominio::enumerados::PrioridadTarea;
use todo_dominio::tarea::Tarea;
use todo_ui_kit::boton;
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::menu::Ancla;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;

use super::menus::{self, MenuHoy};
use super::pulsacion;
use super::{PantallaHoy, Vista};

const MUSGO: u32 = 0xFF70_835D;

pub fn tarea(v: &Vista, tarea: &Tarea, cx: &Context<PantallaHoy>) -> AnyElement {
    let subtareas = v.espacio.subtareas(&tarea.id);
    let marcada = v.pantalla.marcada(&tarea.id);
    let se_va = v.pantalla.desvaneciendo.contains(&tarea.id);
    let abiertas = !subtareas.is_empty() && v.pantalla.subtareas_abiertas && !tarea.plegada && !se_va;
    let mut bloque = div()
        .flex()
        .flex_col()
        .flex_none()
        .when(marcada, |d| d.bg(argb(0xFFEA_F3E2)).border_l_4().border_color(argb(MUSGO)))
        .child(fila_principal(v, tarea, !subtareas.is_empty(), cx));
    if abiertas {
        bloque = bloque.children(subtareas.into_iter().map(|s| subtarea(v, s, cx)));
    }
    if se_va {
        let id = SharedString::from(format!("se-va-{}", tarea.id));
        return bloque
            .with_animation(id, Animation::new(Duration::from_millis(420)), |d, t| d.opacity(1.0 - t))
            .into_any_element();
    }
    bloque.into_any_element()
}

fn fila_principal(v: &Vista, t: &Tarea, con_hijas: bool, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let marcada = v.pantalla.marcada(&t.id);
    let hecha = marcada || v.espacio.completada_en_dia(t, v.pantalla.dia);
    let seleccionando = v.pantalla.seleccionando;
    let id = t.id.clone();
    let fila = div()
        .id(SharedString::from(format!("fila-{}", t.id)))
        .flex()
        .items_center()
        .pt(px(12.0))
        .pb(px(12.0))
        .px(px(18.0))
        .cursor_pointer()
        .hover(|s| s.bg(v.tema.velo_raton()))
        .on_click(cx.listener(move |p, _, _, cx| pulsar_fila(p, &id, con_hijas, cx)))
        .on_mouse_down(MouseButton::Right, menu_derecho(&t.id, cx));
    pulsacion::larga(fila, &t.id, cx)
        .when(!seleccionando, |d| {
            d.child(asa(v, t, cx)).child(div().w(px(6.0)))
        })
        .child(marca(v, t, hecha, marcada, cx))
        .child(div().w(px(8.0)))
        .when(con_hijas && !seleccionando, |d| {
            let flecha = if t.plegada { i::KEYBOARD_ARROW_RIGHT_ROUNDED } else { i::KEYBOARD_ARROW_DOWN_ROUNDED };
            d.child(Icono::new(flecha, v.tema.texto_suave)).child(div().w(px(4.0)))
        })
        .child(titulo_y_etiquetas(v, t, hecha))
        .when(!seleccionando, |d| d.child(glifo(t)))
        .child(div().w(px(20.0)))
        .child(hora(v, t, 66.0, 600))
        .child(div().w(px(10.0)))
        .child(Icono::new(i::FLAG_ROUNDED, color_prioridad(t.prioridad)).tam(18.0))
        .child(div().w(px(8.0)))
        .when(!seleccionando, |d| d.child(boton_menu(v, t, cx)))
}

/// Asa para arrastrar la fila (`ReorderableDragStartListener`). No corta el
/// clic: si el ratón no se mueve, la pulsación abre la tarea como en Flutter.
fn asa(v: &Vista, t: &Tarea, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let id = t.id.clone();
    div()
        .child(Icono::new(i::DRAG_INDICATOR_ROUNDED, con_alfa(v.tema.texto_suave, 0.7)))
        .on_mouse_down(MouseButton::Left, cx.listener(move |p, e: &MouseDownEvent, _, cx| p.pulsar_asa(&id, e.position, cx)))
}

/// Botón «…» con el menú de la tarea.
fn boton_menu(v: &Vista, t: &Tarea, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let boton = boton::de_icono(format!("menu-{}", t.id), i::MORE_HORIZ_ROUNDED, v.tema.m3_icono);
    menus::boton(boton, MenuHoy::Tarea(t.id.clone()), cx)
}

/// Botón derecho sobre una fila: el menú de la tarea en el ratón.
fn menu_derecho(id: &str, cx: &Context<PantallaHoy>) -> Box<dyn Fn(&MouseDownEvent, &mut gpui_kit::Window, &mut gpui_kit::App)> {
    let id = id.to_owned();
    Box::new(cx.listener(move |p, e: &MouseDownEvent, _, cx| p.abrir_menu(MenuHoy::Tarea(id.clone()), Ancla::Raton(e.position), cx)))
}

fn pulsar_fila(p: &mut PantallaHoy, id: &str, con_hijas: bool, cx: &mut Context<PantallaHoy>) {
    if p.clic_tras_pulsacion_larga() {
        return;
    }
    if p.seleccionando {
        p.alternar_eleccion(id, cx);
    } else if con_hijas {
        p.cambiar(cx, |e| e.alternar_plegado(id));
    } else {
        p.editar(id, cx);
    }
}

/// Casilla, o el círculo verde mientras la tarea se completa.
fn marca(v: &Vista, t: &Tarea, hecha: bool, marcada: bool, cx: &Context<PantallaHoy>) -> AnyElement {
    if marcada && !v.pantalla.seleccionando {
        let circulo = div()
            .mx(px(10.0))
            .size(px(28.0))
            .rounded_full()
            .bg(argb(MUSGO))
            .flex()
            .items_center()
            .justify_center()
            .child(Icono::new(i::CHECK_ROUNDED, argb(0xFFFF_FFFF)).tam(20.0));
        return circulo.into_any_element();
    }
    let elegida = v.pantalla.elegidas.contains(&t.id);
    let valor = if v.pantalla.seleccionando { elegida } else { hecha };
    let id = t.id.clone();
    casilla(format!("casilla-{}", t.id), valor, Some(argb(MUSGO)), &v.tema)
        .on_click(cx.listener(move |p, _, _, cx| {
            cx.stop_propagation();
            if p.clic_tras_pulsacion_larga() {
                return;
            }
            if p.seleccionando { p.alternar_eleccion(&id, cx) } else { p.completar(&id, cx) }
        }))
        .into_any_element()
}

fn titulo_y_etiquetas(v: &Vista, t: &Tarea, hecha: bool) -> Div {
    let color = if hecha { argb(MUSGO) } else { v.tema.texto_fuerte };
    let mut caja = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(10.0))
        .gap_y(px(8.0))
        .child(Texto::titulo_medio(SharedString::from(t.titulo.clone()), color).tam(18.0).tachado(hecha));
    if let Some(categoria) = t.categorias.first().and_then(|c| v.espacio.estado.categoria(c)) {
        let tinta = argb(categoria.color);
        caja = caja.child(etiqueta(&categoria.nombre, con_alfa(tinta, 0.18), tinta, None));
    }
    if let Some(proyecto) = t.proyectos.first().and_then(|p| v.espacio.estado.proyectos.iter().find(|x| &x.id == p)) {
        caja = caja.child(etiqueta(&proyecto.nombre, argb(0xFFF0_ECE4), argb(0xFF5D_5A54), None));
    }
    if tarde(t, v.hoy) {
        caja = caja.child(etiqueta("Tarde", argb(0xFFFF_ECE6), argb(0xFFC0_4B37), Some(i::WARNING_AMBER_ROUNDED)));
    }
    caja
}

/// Etiqueta de color (`_ReferenceTagChip`).
pub fn etiqueta(texto: &str, fondo: Rgba, tinta: Rgba, icono: Option<char>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .px(px(12.0))
        .py(px(6.0))
        .rounded_full()
        .bg(fondo)
        .when_some(icono, |d, icono| d.child(Icono::new(icono, tinta).tam(14.0)).child(div().w(px(5.0))))
        .child(Texto::new(SharedString::from(texto.to_owned()), tinta).tam(13.0).peso(600))
}

/// Icono de estado (`_ReferenceTaskStateGlyph`).
fn glifo(t: &Tarea) -> AnyElement {
    let color = argb(0xFF8B_7D68);
    let icono = if t.recurrencia.es_recurrente() {
        Some(i::AUTORENEW_ROUNDED)
    } else if t.tiene_avisos() {
        Some(i::NOTIFICATIONS_ACTIVE_OUTLINED)
    } else if t.enlace_calendario.as_ref().is_some_and(|e| !e.is_null()) {
        Some(i::CALENDAR_MONTH_OUTLINED)
    } else {
        None
    };
    match icono {
        Some(icono) => Icono::new(icono, color).tam(18.0).into_any_element(),
        None => div().size(px(18.0)).flex_none().into_any_element(),
    }
}

fn hora(v: &Vista, t: &Tarea, ancho: f32, peso: u16) -> Div {
    let texto = t.programada.as_ref().map(|f| f.en_local()).filter(|m| formato::tiene_hora(*m)).map(formato::hora);
    div()
        .w(px(ancho))
        .flex_none()
        .flex()
        .justify_end()
        .when_some(texto, |d, texto| d.child(Texto::cuerpo(texto, v.tema.texto_suave).peso(peso)))
}

fn color_prioridad(prioridad: PrioridadTarea) -> Rgba {
    argb(match prioridad {
        PrioridadTarea::Urgente => 0xFFE5_4A44,
        PrioridadTarea::Alta => 0xFFF2_A633,
        PrioridadTarea::Media => 0xFFC9_BFB2,
        PrioridadTarea::Baja => 0xFFDC_D6CB,
    })
}

fn subtarea(v: &Vista, t: &Tarea, cx: &Context<PantallaHoy>) -> AnyElement {
    let hecha = v.espacio.completada_en_dia(t, v.pantalla.dia);
    let valor = if v.pantalla.seleccionando { v.pantalla.elegidas.contains(&t.id) } else { hecha };
    let color = if hecha { argb(MUSGO) } else { con_alfa(v.tema.texto_fuerte, 0.88) };
    let (id_fila, id_casilla) = (t.id.clone(), t.id.clone());
    let codo = div().w(px(18.0)).h(px(32.0)).mr(px(10.0)).flex_none().border_l_1().border_b_1().border_color(v.tema.borde_panel);
    let fila = div()
        .id(SharedString::from(format!("subfila-{}", t.id)))
        .flex()
        .items_center()
        .border_t_1()
        .border_color(v.tema.borde_panel)
        .pl(px(58.0))
        .pr(px(18.0))
        .py(px(10.0))
        .hover(|s| s.bg(v.tema.velo_raton()))
        .on_click(cx.listener(move |p, _, _, cx| pulsar_fila(p, &id_fila, false, cx)))
        .on_mouse_down(MouseButton::Right, menu_derecho(&t.id, cx));
    pulsacion::larga(fila, &t.id, cx)
        .child(codo)
        .child(casilla(format!("casilla-{}", t.id), valor, None, &v.tema).on_click(cx.listener(move |p, _, _, cx| {
            cx.stop_propagation();
            if p.clic_tras_pulsacion_larga() {
                return;
            }
            if p.seleccionando { p.alternar_eleccion(&id_casilla, cx) } else { p.completar(&id_casilla, cx) }
        })))
        .child(div().w(px(8.0)))
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(SharedString::from(t.titulo.clone()), color).tachado(hecha)))
        .child(hora(v, t, 66.0, 400))
        .child(div().w(px(12.0)))
        .when(!v.pantalla.seleccionando, |d| d.child(boton_menu(v, t, cx)))
        .into_any_element()
}

pub fn completada(v: &Vista, c: &Completada, cx: &Context<PantallaHoy>) -> AnyElement {
    let t = c.tarea;
    let seleccionando = v.pantalla.seleccionando;
    let (id_fila, reabrir_id) = (c.id.clone(), c.id.clone());
    let fila = div()
        .id(SharedString::from(format!("hecha-{}", c.id)))
        .flex()
        .items_center()
        .pt(px(12.0))
        .pb(px(12.0))
        .px(px(18.0))
        .cursor_pointer()
        .hover(|s| s.bg(v.tema.velo_raton()))
        .on_click(cx.listener(move |p, _, _, cx| {
            if !p.clic_tras_pulsacion_larga() && p.seleccionando {
                p.alternar_eleccion(&id_fila, cx);
            }
        }));
    let mut fila = pulsacion::larga(fila, &c.id, cx)
        .child(marca_completada(v, c, cx))
        .child(div().w(px(10.0)))
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(SharedString::from(t.titulo.clone()), v.tema.texto_suave).tachado(true)));
    if let Some(categoria) = t.categorias.first().and_then(|c| v.espacio.estado.categoria(c)) {
        let tinta = argb(categoria.color);
        fila = fila.child(div().pr(px(10.0)).child(etiqueta(&categoria.nombre, con_alfa(tinta, 0.15), tinta, None)));
    }
    fila.child(hora(v, t, 62.0, 400))
        .child(div().w(px(8.0)))
        .when(!seleccionando, |d| {
            d.child(
                boton::texto(format!("reabrir-{}", c.id), "Reabrir", &v.tema)
                    .on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.reabrir(&reabrir_id)))),
            )
        })
        .into_any_element()
}

/// Botón «Reabrir tarea», o la casilla mientras se selecciona.
fn marca_completada(v: &Vista, c: &Completada, cx: &Context<PantallaHoy>) -> AnyElement {
    let id = c.id.clone();
    if v.pantalla.seleccionando {
        let elegida = v.pantalla.elegidas.contains(&c.id);
        return casilla(format!("casilla-hecha-{}", c.id), elegida, None, &v.tema)
            .on_click(cx.listener(move |p, _, _, cx| {
                cx.stop_propagation();
                if !p.clic_tras_pulsacion_larga() {
                    p.alternar_eleccion(&id, cx);
                }
            }))
            .into_any_element();
    }
    boton::de_icono(format!("reabrir-icono-{}", c.id), i::CHECK_CIRCLE_OUTLINE_ROUNDED, argb(MUSGO))
        .on_click(cx.listener(move |p, _, _, cx| {
            cx.stop_propagation();
            p.cambiar(cx, |e| e.reabrir(&id));
        }))
        .into_any_element()
}

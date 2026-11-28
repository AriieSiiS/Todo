//! Cabecera (`_InboxHeader`) y barra de herramientas (`_InboxToolbar`).

use gpui_kit::{div, prelude::*, px, App, Context, Div, Stateful, Window};
use todo_aplicacion::notas::OrdenNotas;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Medida, Menu, Opcion};
use todo_ui_kit::superficie::borde;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, fuentes, iconos as i, marco, Tema};

use super::{MenuNotas, PantallaNotas};

const ANCHO_CITA: f32 = 880.0;
const ANCHO_COMPACTO: f32 = 1040.0;

pub fn cabecera(p: &PantallaNotas, tema: &Tema, cx: &Context<PantallaNotas>) -> impl IntoElement {
    let espacio = &p.datos.read(cx).espacio;
    let (total, archivadas) = (espacio.notas_bandeja().len(), espacio.notas_archivadas().len());
    let titulo = Texto::new("Notas", tema.texto_fuerte).familia(fuentes::SERIF_TITULAR).tam(40.0).peso(700).alto(1.0).espaciado(0.0);
    let recuento = Texto::cuerpo(format!("{total} {}", if total == 1 { "nota" } else { "notas" }), tema.texto_suave);
    let mut linea = div().flex().flex_wrap().items_center().gap(px(6.0)).child(recuento);
    if archivadas > 0 {
        let texto = if archivadas == 1 { "1 archivada".to_owned() } else { format!("{archivadas} archivadas") };
        let color = tema.m3_primario;
        let enlace = div()
            .id("ver-archivadas")
            .h(px(32.0))
            .px(px(6.0))
            .flex()
            .items_center()
            .rounded_full()
            .cursor_pointer()
            .hover(move |s| s.bg(con_alfa(color, 0.08)))
            .child(Icono::new(i::INVENTORY_2_OUTLINED, color).tam(16.0))
            .child(div().w(px(8.0)))
            .child(boton::etiqueta(texto, color))
            .on_click(cx.listener(|p, _, window, cx| p.abrir_archivadas(window, cx)));
        linea = linea.child(Texto::cuerpo("·", tema.texto_suave)).child(enlace);
    }
    let izquierda = div().flex_1().min_w_0().flex().flex_col().child(titulo).child(div().h(px(7.0))).child(linea);
    let cita = (p.ancho >= ANCHO_CITA).then(|| cita(tema));
    let nueva =
        boton::accion_cabecera("nueva-nota", i::ADD_ROUNDED, "Nueva nota").on_click(cx.listener(|p, _, window, cx| p.abrir_compositor(None, window, cx)));
    div().flex().flex_none().items_center().child(izquierda).children(cita).child(div().w(px(20.0))).child(nueva)
}

/// Raya, cita y subrayado musgo.
fn cita(tema: &Tema) -> Div {
    let texto = Texto::new("“Las grandes ideas empiezan\ncon una nota.”", tema.texto_suave).tam(13.5).alto(1.45).peso(600);
    let subrayado = div().w(px(34.0)).h(px(3.0)).rounded(px(2.0)).bg(argb(0xFF60_7A5A));
    div()
        .flex()
        .items_center()
        .child(div().w(px(1.0)).h(px(50.0)).bg(tema.borde_panel))
        .child(div().w(px(22.0)))
        .child(div().w(px(250.0)).flex().flex_col().child(texto).child(div().h(px(8.0))).child(subrayado))
}

pub fn barra(p: &PantallaNotas, tema: &Tema, window: &Window, cx: &Context<PantallaNotas>) -> impl IntoElement {
    let busqueda = div().flex_1().min_w_0().child(marco::con_etiqueta(tema, &p.busqueda, Some(i::SEARCH_ROUNDED), window, cx));
    let espacio = &p.datos.read(cx).espacio;
    let categoria = p.categoria.as_deref().and_then(|id| espacio.estado.categoria(id)).map_or("Todas las categorías".to_owned(), |c| c.nombre.clone());
    let filtro = caja("filtro-categoria-notas", tema)
        .min_w(px(178.0))
        .max_w(px(230.0))
        .px(px(16.0))
        .child(Icono::new(i::SELL_OUTLINED, tema.texto_fuerte).tam(20.0))
        .child(div().w(px(10.0)))
        .child(div().min_w_0().overflow_hidden().child(Texto::cuerpo(categoria, tema.texto_fuerte).una_linea()))
        .child(div().w(px(8.0)))
        .child(Icono::new(i::KEYBOARD_ARROW_DOWN_ROUNDED, tema.texto_fuerte).tam(20.0));
    let orden = caja("orden-notas", tema)
        .px(px(18.0))
        .child(Icono::new(i::SORT_ROUNDED, tema.texto_fuerte).tam(20.0))
        .child(div().w(px(10.0)))
        .child(Texto::cuerpo(p.orden.nombre(), tema.texto_fuerte).una_linea())
        .child(div().w(px(10.0)))
        .child(Icono::new(i::KEYBOARD_ARROW_DOWN_ROUNDED, tema.texto_fuerte).tam(20.0));
    let controles = div()
        .flex()
        .flex_none()
        .items_center()
        .child(con_menu(filtro, MenuNotas::Categoria, cx))
        .child(div().w(px(10.0)))
        .child(con_menu(orden, MenuNotas::Orden, cx))
        .child(div().w(px(10.0)))
        .child(vista(p.cuadricula, tema, cx));
    if p.ancho < ANCHO_COMPACTO {
        return div().flex().flex_col().child(busqueda).child(div().h(px(10.0))).child(div().flex().justify_end().child(controles));
    }
    div().flex().flex_none().items_center().child(busqueda).child(div().w(px(12.0))).child(controles)
}

/// Caja de 58 de alto, fondo `panel`, radio 18 y borde fino.
fn caja(id: &'static str, tema: &Tema) -> Stateful<Div> {
    div().id(id).relative().h(px(58.0)).flex().items_center().bg(tema.panel).rounded(px(18.0)).cursor_pointer().child(borde(tema, 18.0))
}

fn con_menu(boton: Stateful<Div>, menu: MenuNotas, cx: &Context<PantallaNotas>) -> Div {
    let medida = Medida::default();
    let capa = medida.capa();
    let abrir = cx.listener(move |p, _, _, cx| p.abrir_menu(menu.clone(), medida.ancla(), cx));
    div().relative().flex_none().child(boton.on_click(abrir)).child(capa)
}

/// `_InboxViewToggle`: lista y cuadrícula.
fn vista(cuadricula: bool, tema: &Tema, cx: &Context<PantallaNotas>) -> impl IntoElement {
    let boton = |id: &'static str, icono: char, elegido: bool, poner: bool| {
        let color = if elegido { argb(0xFF3F_5B3B) } else { tema.texto_suave };
        div()
            .id(id)
            .w(px(42.0))
            .h(px(46.0))
            .rounded(px(12.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(elegido, |d| d.bg(argb(0xFFE8_F0E3)))
            .child(Icono::new(icono, color).tam(20.0))
            .on_click(cx.listener(move |p, _, _, cx| {
                p.cuadricula = poner;
                cx.notify();
            }))
    };
    div()
        .relative()
        .h(px(58.0))
        .p(px(5.0))
        .flex()
        .items_center()
        .bg(tema.panel)
        .rounded(px(18.0))
        .child(borde(tema, 18.0))
        .child(boton("vista-lista", i::FORMAT_LIST_BULLETED_ROUNDED, !cuadricula, false))
        .child(boton("vista-cuadricula", i::GRID_VIEW_ROUNDED, cuadricula, true))
}

/// Menús de filtro de categoría y de orden.
pub fn menu(p: &PantallaNotas, cual: &MenuNotas, ancla: Ancla, cx: &Context<PantallaNotas>) -> Option<Menu> {
    let accion = |f: Box<dyn Fn(&mut PantallaNotas)>| {
        let yo = cx.weak_entity();
        move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| {
                f(p);
                cx.notify();
            });
        }
    };
    let (opciones, elegida) = match cual {
        MenuNotas::Categoria => {
            let espacio = &p.datos.read(cx).espacio;
            let mut opciones = vec![Opcion::new("Todas las categorías", accion(Box::new(|p| p.categoria = None)))];
            let mut elegida = 0;
            for c in espacio.estado.categorias.iter().filter(|c| c.activa) {
                if p.categoria.as_deref() == Some(c.id.as_str()) {
                    elegida = opciones.len();
                }
                let id = c.id.clone();
                let icono = todo_ui_kit::icono::Simbolo::guardado(c.icono, i::LABEL_ROUNDED).codigo;
                opciones.push(Opcion::new(c.nombre.clone(), accion(Box::new(move |p| p.categoria = Some(id.clone())))).con_icono(icono));
            }
            (opciones, elegida)
        }
        MenuNotas::Orden => {
            let opciones = OrdenNotas::TODOS.iter().map(|&o| Opcion::new(o.nombre(), accion(Box::new(move |p| p.orden = o)))).collect();
            (opciones, OrdenNotas::TODOS.iter().position(|o| *o == p.orden).unwrap_or(0))
        }
        MenuNotas::Nota(_) => return None,
    };
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.cerrar_menu(cx));
    };
    Some(Menu::new(opciones, ancla, cerrar).desplazado(0.0, Some(elegida)))
}

//! Tarjetas de la columna derecha: Ropa, «Secciones y pestañas»,
//! Categorías (secciones visibles) y Completadas.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div};
use todo_dominio::enumerados::Seccion;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::tarjeta::fila;
use super::PantallaAjustes;
use crate::shell::barra_lateral::destino;

pub fn ropa(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let mostrar = p.datos.read(cx).espacio.mostrar_usos();
    let interruptor = interruptor("mostrar-usos", mostrar, tema).on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.poner_mostrar_usos(!mostrar))));
    fila("Mostrar número de usos", interruptor, tema).into_any_element()
}

pub fn secciones(tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let personalizar = boton::contorno_con_icono("personalizar-secciones", i::TUNE_ROUNDED, "Personalizar", tema).on_click(cx.listener(|p, _, _, cx| {
        p.secciones = true;
        cx.notify();
    }));
    div().flex().child(personalizar).into_any_element()
}

/// `SwitchListTile` denso: icono, nombre e interruptor (40 de alto).
fn fila_seccion(id: String, icono: char, nombre: &'static str, valor: bool, tema: &Tema) -> (Div, gpui_kit::Stateful<Div>) {
    let fila = div()
        .h(px(40.0))
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.m3_variante))
        .child(div().w(px(12.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(nombre, tema.texto_fuerte).tam(14.0).una_linea()));
    (fila, interruptor(id, valor, tema))
}

pub fn categorias(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let secciones: Vec<(Seccion, bool)> = espacio.secciones_ocultables().into_iter().map(|s| (s, espacio.seccion_visible(s))).collect();
    let club = espacio.club_lectura_visible();
    let mut columna = div().flex().flex_col();
    for (seccion, visible) in secciones {
        let (icono, nombre) = destino(seccion);
        let (f, interruptor) = fila_seccion(format!("categoria-{}", seccion.texto()), icono, nombre, visible, tema);
        let interruptor = interruptor.on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.poner_seccion_visible(seccion, !visible))));
        columna = columna.child(f.child(interruptor));
        // El club de lectura vive dentro de Biblioteca: su interruptor va debajo.
        if seccion == Seccion::Biblioteca {
            let (f, interruptor) = fila_seccion("categoria-club".into(), i::GROUPS_OUTLINED, "Club de lectura", club, tema);
            let interruptor = interruptor.on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.poner_club_lectura_visible(!club))));
            columna = columna.child(f.child(interruptor));
        }
    }
    columna.into_any_element()
}

pub fn completadas(tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let abrir = boton::relleno_con_icono("abrir-completadas", i::DONE_ALL_ROUNDED, "Abrir tareas completadas", tema)
        .on_click(cx.listener(|p, _, _, cx| p.cambiar(cx, |e| e.poner_seccion(Seccion::Completadas))));
    div().flex().child(abrir).into_any_element()
}

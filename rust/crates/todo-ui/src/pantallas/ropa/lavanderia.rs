//! Pestaña Lavandería (`_WardrobeLaundryTab`): un grupo plegable por estado
//! con sus prendas y el menú para cambiarlas de estado.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, AnyElement, Context, Div};
use todo_dominio::ropa::{EstadoLavado, Prenda};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::menu::{Menu, Opcion};
use todo_ui_kit::{boton, iconos as i, Tema};

use super::armario::aviso_vacio;

/// `Icons.expand_less_rounded` (no está en la lista generada de iconos usados).
const EXPAND_LESS_ROUNDED: char = '\u{f71f}';
use super::PantallaRopa;

pub(super) fn vista(p: &PantallaRopa, tema: &Tema, cx: &Context<PantallaRopa>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    if espacio.estado.prendas.is_empty() {
        return aviso_vacio(i::LOCAL_LAUNDRY_SERVICE_OUTLINED, "No hay prendas", "Las prendas aparecerán aquí para gestionar su lavado.", tema)
            .into_any_element();
    }
    let grupos = espacio.lavanderia().into_iter().map(|(estado, prendas)| grupo(p, estado, &prendas, tema, cx));
    div().id("lavanderia").size_full().overflow_y_scroll().child(div().flex().flex_col().children(grupos)).into_any_element()
}

/// `ExpansionTile`: abierto al principio salvo «Disponible».
fn grupo(p: &PantallaRopa, estado: EstadoLavado, prendas: &[&Prenda], tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let abierto = p.lavado_abierto(estado);
    let color = if abierto { tema.m3_primario } else { tema.m3_variante };
    // Abierto, Flutter gira la flecha media vuelta: es el dibujo de `expand_less_rounded`.
    let flecha = Icono::new(if abierto { EXPAND_LESS_ROUNDED } else { i::EXPAND_MORE_ROUNDED }, color);
    let cabecera = div()
        .id(format!("grupo-{}", estado.etiqueta()))
        .cursor_pointer()
        .hover({
            let velo = tema.velo_raton();
            move |s| s.bg(velo)
        })
        .child(Fila::new(estado.etiqueta()).subtitulo(format!("{} prendas", prendas.len())).fin(flecha).dibujar(tema))
        .on_click(cx.listener(move |p, _, _, cx| {
            let abierto = p.lavado_abierto(estado);
            p.lavado_abiertos.insert(estado.texto().to_owned(), !abierto);
            cx.notify();
        }));
    let filas = abierto.then(|| prendas.iter().map(|x| fila(p, x, tema, cx)).collect::<Vec<_>>()).unwrap_or_default();
    div().flex().flex_col().child(cabecera).children(filas)
}

fn fila(p: &PantallaRopa, prenda: &Prenda, tema: &Tema, cx: &Context<PantallaRopa>) -> AnyElement {
    let id = prenda.id.clone();
    let medida = p.medidas_lavado.borrow_mut().entry(id.clone()).or_default().clone();
    let boton = div()
        .relative()
        .child(boton::de_icono(format!("estado-{id}"), i::MORE_VERT_ROUNDED, tema.m3_variante).on_click(cx.listener(move |p, _, _, cx| {
            p.menu_lavado = Some(id.clone());
            cx.notify();
        })))
        .child(medida.capa());
    Fila::new(prenda.nombre.clone()).subtitulo(prenda.categoria.clone()).fin(boton).dibujar(tema).into_any_element()
}

/// Menú «Cambiar estado» de la prenda pulsada.
pub(super) fn menu(p: &PantallaRopa, cx: &Context<PantallaRopa>) -> Option<Menu> {
    let id = p.menu_lavado.clone()?;
    let ancla = p.medidas_lavado.borrow().get(&id)?.ancla();
    let yo = cx.weak_entity();
    let opciones = EstadoLavado::TODOS
        .iter()
        .map(|&estado| {
            let (yo, id) = (yo.clone(), id.clone());
            Opcion::new(estado.etiqueta(), move |_, cx| {
                let _ = yo.update(cx, |p, cx| {
                    p.menu_lavado = None;
                    p.cambiar(cx, |e| e.poner_lavado(&id, estado));
                });
            })
        })
        .collect();
    let cerrar = Rc::new(move |_: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        let _ = yo.update(cx, |p, cx| {
            p.menu_lavado = None;
            cx.notify();
        });
    });
    Some(Menu::new(opciones, ancla, move |w, cx| cerrar(w, cx)))
}

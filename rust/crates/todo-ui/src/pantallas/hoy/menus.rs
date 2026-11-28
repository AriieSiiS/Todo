//! Menús de Hoy: Filtrar, Ordenar y el de cada tarea («…» o botón derecho).

use gpui_kit::{div, prelude::*, App, Context, Div, Stateful, Window};
use todo_dominio::enumerados::{EstadoTarea, OrdenHoy, Seccion};
use todo_dominio::tarea::Tarea;
use todo_ui_kit::menu::{Ancla, Medida, Menu, Opcion};

use super::{accion, PantallaHoy, Vista};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuHoy {
    Filtrar,
    Ordenar,
    /// Botón «…» o botón derecho sobre la tarea.
    Tarea(String),
    /// Botón «…» de una nota del panel «Nota rápida».
    Nota(String),
}

fn cerrar(cx: &Context<PantallaHoy>) -> impl Fn(&mut Window, &mut App) + 'static {
    accion(cx, |p, cx| {
        p.menu = None;
        cx.notify();
    })
}

/// Botón que abre `menu` colgado de él.
pub fn boton(boton: Stateful<Div>, menu: MenuHoy, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let medida = Medida::default();
    let capa = medida.capa();
    let abrir = cx.listener(move |p, _, _, cx| {
        cx.stop_propagation();
        p.abrir_menu(menu.clone(), medida.ancla(), cx);
    });
    div().relative().child(boton.on_click(abrir)).child(capa)
}

/// El menú abierto, dibujado en la raíz de la pantalla.
pub fn abierto(v: &Vista, cx: &Context<PantallaHoy>) -> Option<Menu> {
    let (cual, ancla) = v.pantalla.menu.as_ref()?;
    Some(match cual {
        MenuHoy::Filtrar => filtrar(v, *ancla, cx),
        MenuHoy::Ordenar => ordenar(v, *ancla, cx),
        MenuHoy::Tarea(id) => tarea(v, v.espacio.estado.tarea(id)?, *ancla, cx),
        MenuHoy::Nota(id) => nota(id, *ancla, cx),
    })
}

/// Menú de una nota (`_ReferenceInboxNoteRow`).
fn nota(id: &str, ancla: Ancla, cx: &Context<PantallaHoy>) -> Menu {
    let abrir = accion(cx, |p, cx| p.cambiar(cx, |e| e.poner_seccion(Seccion::Notas)));
    let editada = id.to_owned();
    let editar = accion(cx, move |p, cx| p.pedir_nota(Some(editada.clone()), cx));
    let id = id.to_owned();
    let opciones = vec![
        Opcion::new("Abrir en Notas", abrir),
        Opcion::new("Editar nota", editar),
        Opcion::new("Archivar", accion(cx, move |p, cx| p.cambiar(cx, |e| e.archivar_nota(&id)))),
    ];
    Menu::new(opciones, ancla, cerrar(cx))
}

fn filtrar(v: &Vista, ancla: Ancla, cx: &Context<PantallaHoy>) -> Menu {
    let actual = v.pantalla.filtro.clone();
    let mut opciones = vec![Opcion::new("Todas las categorías", accion(cx, |p, cx| p.poner_filtro(None, cx))).marcada(actual.is_none())];
    let mut elegida = 0;
    for categoria in v.espacio.estado.categorias.iter().filter(|c| c.activa) {
        let id = categoria.id.clone();
        let marcada = actual.as_deref() == Some(id.as_str());
        if marcada {
            elegida = opciones.len();
        }
        opciones.push(Opcion::new(categoria.nombre.clone(), accion(cx, move |p, cx| p.poner_filtro(Some(id.clone()), cx))).marcada(marcada));
    }
    Menu::new(opciones, ancla, cerrar(cx)).desplazado(8.0, Some(elegida))
}

fn ordenar(v: &Vista, ancla: Ancla, cx: &Context<PantallaHoy>) -> Menu {
    let actual = v.espacio.estado.orden_hoy;
    let ordenes = [
        (OrdenHoy::Manual, "Manual"),
        (OrdenHoy::Prioridad, "Prioridad"),
        (OrdenHoy::Hora, "Hora"),
        (OrdenHoy::Categoria, "Categoría"),
        (OrdenHoy::Proyecto, "Proyecto"),
    ];
    let mut opciones: Vec<Opcion> = ordenes
        .iter()
        .map(|&(orden, texto)| Opcion::new(texto, accion(cx, move |p, cx| p.cambiar(cx, |e| e.poner_orden_hoy(orden)))).marcada(orden == actual))
        .collect();
    opciones.push(Opcion::new("Reorganizar por prioridad", accion(cx, |p, cx| p.cambiar(cx, |e| e.reorganizar_dia()))).con_separador());
    let elegida = ordenes.iter().position(|(o, _)| *o == actual);
    Menu::new(opciones, ancla, cerrar(cx)).desplazado(8.0, elegida)
}

/// `_taskActionItems`.
fn tarea(v: &Vista, t: &Tarea, ancla: Ancla, cx: &Context<PantallaHoy>) -> Menu {
    let id = t.id.clone();
    let con_id = |f: fn(&mut PantallaHoy, &str, &mut Context<PantallaHoy>)| {
        let id = id.clone();
        accion(cx, move |p, cx| f(p, &id, cx))
    };
    let mut opciones = vec![Opcion::new("Editar", con_id(PantallaHoy::editar))];
    if !t.es_subtarea() {
        opciones.push(Opcion::new("Crear subtarea", con_id(PantallaHoy::crear_subtarea)));
    }
    if !t.es_subtarea() && t.recurrencia.es_recurrente() && t.estado == EstadoTarea::Activa {
        opciones.push(Opcion::new("Pausar rutina", con_id(|p, id, cx| p.cambiar(cx, |e| e.pausar_rutina(id, true)))));
    }
    if v.espacio.puede_saltar(t) {
        opciones.push(Opcion::new("Saltar este día", con_id(|p, id, cx| p.cambiar(cx, |e| e.saltar_hoy(id)))));
    }
    opciones.push(Opcion::new("Mover a mañana", con_id(|p, id, cx| p.cambiar(cx, |e| e.mover_a_manana(&[id.to_owned()])))));
    opciones.push(Opcion::new("Borrar", con_id(PantallaHoy::pedir_borrar)).con_separador());
    Menu::new(opciones, ancla, cerrar(cx))
}

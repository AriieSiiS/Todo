//! Menús y confirmaciones de Colecciones: el de la tarjeta de una saga
//! (`_menuColeccion`), borrarla (`_borrarColeccion`), los de la saga
//! abierta (Ver y los estados), el de una portada (`_menuObra`) y
//! «Marcar N como…» (`_enBloque`).

use std::rc::Rc;

use gpui_kit::{prelude::*, AnyElement, App, Context, Pixels, Point, WeakEntity, Window};
use todo_aplicacion::biblioteca::colecciones::{
    clave_obra, clave_orden, clave_orden_apartados, es_tomo, estado_en_plural, estado_obra, obra_en_biblioteca, Catalogo,
};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::{boton, iconos as i, Tema};

use super::super::PantallaBiblioteca;
use super::detalle::{self, Detalle, MenuDetalle, Vista};
use super::{catalogo, obra, portada};

/// Confirmaciones, por encima de la saga abierta y de la ficha de la obra.
const PRIORIDAD: usize = 9;

type Yo = WeakEntity<PantallaBiblioteca>;

/// Lo que se pinta encima de la pestaña: menús, confirmaciones, la saga
/// abierta y la ficha de su obra.
pub fn capas(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let yo = cx.weak_entity();
    let mut capas = Vec::new();
    if let Some((id, tipo, ancla)) = &p.colecciones.menu {
        capas.push(menu_coleccion(id, *tipo, *ancla, &yo));
    }
    capas.extend(p.colecciones.borrar.as_deref().and_then(|id| confirmar_borrado(p, id, &yo, cx)));
    capas.extend(portada::dialogo(p, window, cx));
    capas.extend(detalle::dialogo(p, window, cx));
    if let Some(d) = &p.colecciones.detalle {
        if let Some((menu, ancla)) = &d.menu {
            capas.extend(menu_detalle(p, d, (menu, *ancla), &yo, cx));
        }
        if let Some((obras, estado)) = &d.en_bloque {
            capas.push(confirmar_bloque(obras, *estado, p, &yo, cx));
        }
        capas.extend(obra::dialogo(p, window, cx));
        capas.extend(obra::capas(p, cx));
    }
    capas
}

fn cerrar(yo: &Yo, cambio: impl Fn(&mut PantallaBiblioteca) + 'static) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = yo.clone();
    move |_, cx| {
        let _ = yo.update(cx, |p, cx| {
            cambio(p);
            cx.notify();
        });
    }
}

/// Opción que primero cierra el menú de la saga abierta.
fn opcion_detalle(
    yo: &Yo,
    texto: impl Into<gpui_kit::SharedString>,
    accion: impl Fn(&mut PantallaBiblioteca, &mut Window, &mut Context<PantallaBiblioteca>) + 'static,
) -> Opcion {
    let yo = yo.clone();
    Opcion::new(texto, move |window, cx| {
        let _ = yo.update(cx, |p, cx| {
            p.con_detalle(cx, |d| d.menu = None);
            accion(p, window, cx);
        });
    })
}

/// Abrir, Cambiar portada y Borrar colección.
fn menu_coleccion(id: &str, tipo: Option<TipoBiblioteca>, ancla: Ancla, yo: &Yo) -> AnyElement {
    let opcion =
        |texto: &str, icono: char, accion: fn(&mut PantallaBiblioteca, &str, Option<TipoBiblioteca>, &mut Window, &mut Context<PantallaBiblioteca>)| {
            let (yo, id) = (yo.clone(), id.to_owned());
            Opcion::new(texto.to_owned(), move |window, cx| {
                let _ = yo.update(cx, |p, cx| {
                    p.colecciones.menu = None;
                    accion(p, &id, tipo, window, cx);
                    cx.notify();
                });
            })
            .con_icono(icono)
        };
    let opciones = vec![
        opcion("Abrir", i::COLLECTIONS_BOOKMARK_OUTLINED, |p, id, tipo, _, cx| p.abrir_saga(id, tipo, cx)),
        opcion("Cambiar portada", i::IMAGE_OUTLINED, |p, id, _, window, cx| p.elegir_portada_coleccion(id, window, cx)),
        opcion("Borrar colección", i::DELETE_OUTLINE_ROUNDED, |p, id, _, _, _| p.colecciones.borrar = Some(id.to_owned())),
    ];
    Menu::new(opciones, ancla, cerrar(yo, |p| p.colecciones.menu = None)).into_any_element()
}

fn confirmar_borrado(p: &PantallaBiblioteca, id: &str, yo: &Yo, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    let c = catalogo().por_id(id)?;
    let tema = Tema::actual(cx);
    let fichas = Catalogo::fichas_de(&p.datos.read(cx).espacio, c);
    let texto = match fichas {
        0 => "Desaparecerá de la pestaña Colecciones.".to_owned(),
        1 => "Desaparecerá de la pestaña Colecciones y 1 ficha perderá esa saga o ese universo.".to_owned(),
        n => format!("Desaparecerá de la pestaña Colecciones y {n} fichas perderán esa saga o ese universo."),
    };
    let cancelar = boton::texto("coleccion-borrar-cancelar", "Cancelar", &tema).on_click({
        let cerrar = cerrar(yo, |p| p.colecciones.borrar = None);
        move |_, window, cx| cerrar(window, cx)
    });
    let id = id.to_owned();
    let borrar =
        boton::relleno("coleccion-borrar-aceptar", &tema).child(boton::etiqueta("Borrar", tema.m3_sobre_primario)).on_click(cx.listener(move |p, _, _, cx| {
            p.colecciones.borrar = None;
            if let Some(c) = catalogo().por_id(&id) {
                p.cambiar(cx, |e| catalogo().borrar(e, c));
            }
        }));
    let titulo = format!("Borrar la colección «{}»", c.nombre);
    let dialogo = Dialogo::new(titulo, dialogo::texto(texto, &tema), cerrar(yo, |p| p.colecciones.borrar = None));
    Some(dialogo.accion(cancelar).accion(borrar).prioridad(PRIORIDAD).into_any_element())
}

/// Ver (orden y filtro), los estados de «Añadir…» o el de una portada.
fn menu_detalle(p: &PantallaBiblioteca, d: &Detalle, (menu, ancla): (&MenuDetalle, Ancla), yo: &Yo, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    let e = &p.datos.read(cx).espacio;
    let v = Vista::new(d, e)?;
    let opciones = match menu {
        MenuDetalle::Ver => opciones_ver(d, &v, p, yo, cx),
        MenuDetalle::Estados(seleccion) => opciones_estados((d, &v), *seleccion, p, yo, cx),
        MenuDetalle::Obra(obra) => opciones_obra(obra, &v, p, yo, cx),
    };
    let alto = match ancla {
        Ancla::Boton(b) => f32::from(b.size.height),
        Ancla::Raton(_) => 0.0,
    };
    let menu = Menu::new(
        opciones,
        ancla,
        cerrar(yo, |p| {
            if let Some(d) = &mut p.colecciones.detalle {
                d.menu = None;
            }
        }),
    );
    let menu = if matches!(ancla, Ancla::Boton(_)) { menu.desplazado(alto, None) } else { menu };
    Some(menu.sobre(detalle::PRIORIDAD + 1).into_any_element())
}

/// Ordenar por año, ocultar las que ya tengo y, si se reordenó a mano,
/// volver al orden original.
fn opciones_ver(d: &Detalle, v: &Vista, p: &PantallaBiblioteca, yo: &Yo, cx: &Context<PantallaBiblioteca>) -> Vec<Opcion> {
    let e = &p.datos.read(cx).espacio;
    let c = v.c;
    let propio = c.grupos.iter().any(|g| e.orden_coleccion(&clave_orden(c, &g.nombre)).is_some()) || e.orden_coleccion(&clave_orden_apartados(c)).is_some();
    let mut lista = vec![
        opcion_detalle(yo, "Ordenar por año", |p, _, cx| p.con_detalle(cx, |d| d.por_anio = !d.por_anio)).marcada(d.por_anio),
        opcion_detalle(yo, "Ocultar las que ya tengo", |p, _, cx| p.con_detalle(cx, |d| d.ocultar_tengo = !d.ocultar_tengo)).marcada(d.ocultar_tengo),
    ];
    if propio {
        let c = c.clone();
        let original = opcion_detalle(yo, "Volver al orden original", move |p, _, cx| {
            p.cambiar(cx, |e| {
                for g in &c.grupos {
                    e.poner_orden_coleccion(&clave_orden(&c, &g.nombre), &[]);
                }
                e.poner_orden_coleccion(&clave_orden_apartados(&c), &[]);
            });
        });
        lista.push(original.con_icono(i::RESTART_ALT_ROUNDED));
    }
    lista
}

/// «Como pendientes», «Como en curso» y «Como completadas» (o leídos…).
fn opciones_estados((d, v): (&Detalle, &Vista), seleccion: bool, p: &PantallaBiblioteca, yo: &Yo, cx: &Context<PantallaBiblioteca>) -> Vec<Opcion> {
    let e = &p.datos.read(cx).espacio;
    let todas = v.en_orden();
    let tomos = !seleccion && !todas.is_empty() && todas.iter().all(es_tomo);
    let obras: Rc<Vec<ElementoBiblioteca>> = Rc::new(if seleccion {
        todas.into_iter().filter(|o| d.seleccion.contains(&o.id)).collect()
    } else {
        todas.into_iter().filter(|o| es_tomo(o) || obra_en_biblioteca(e, o).is_none()).collect()
    });
    EstadoBiblioteca::TODOS
        .iter()
        .map(|&s| {
            let obras = obras.clone();
            opcion_detalle(yo, format!("Como {}", estado_en_plural(s, tomos)), move |p, _, cx| {
                if !obras.is_empty() {
                    let obras = obras.to_vec();
                    p.con_detalle(cx, |d| d.en_bloque = Some((obras, s)));
                }
            })
        })
        .collect()
}

/// La obra que no está en Biblioteca (o un tomo): añadirla o marcarla, y
/// editar, restaurar y quitar.
fn opciones_obra(obra: &ElementoBiblioteca, v: &Vista, p: &PantallaBiblioteca, yo: &Yo, cx: &Context<PantallaBiblioteca>) -> Vec<Opcion> {
    let e = &p.datos.read(cx).espacio;
    let clave = clave_obra(v.c, obra);
    let mut lista = if es_tomo(obra) {
        opciones_tomo(obra, (estado_obra(e, obra), obra_en_biblioteca(e, obra).map(|i| i.id.clone())), yo)
    } else {
        vec![
            opcion_estado(yo, obra, ("Añadir como pendiente", i::BOOKMARK_OUTLINE_ROUNDED), EstadoBiblioteca::Pendiente),
            opcion_estado(yo, obra, ("Añadir como en curso", i::PLAY_ARROW_ROUNDED), EstadoBiblioteca::EnCurso),
            opcion_estado(yo, obra, ("Añadir como completado", i::CHECK_CIRCLE_OUTLINE_ROUNDED), EstadoBiblioteca::Completado),
        ]
    };
    let editar = obra.clone();
    let editar = opcion_detalle(yo, "Editar portada y datos", move |p, window, cx| p.editar_obra_coleccion(&editar, window, cx));
    lista.push(editar.con_icono(i::EDIT_OUTLINED).con_separador());
    if e.edicion_coleccion(&clave).is_some() {
        let clave = clave.clone();
        let restaurar = opcion_detalle(yo, "Volver a los datos originales", move |p, _, cx| p.cambiar(cx, |e| e.poner_edicion_coleccion(&clave, None)));
        lista.push(restaurar.con_icono(i::RESTART_ALT_ROUNDED));
    }
    let texto = if e.coleccion_oculta(&clave) { "Recuperar en la colección" } else { "Quitar de la colección" };
    let quitar = obra.clone();
    lista.push(opcion_detalle(yo, texto, move |p, _, cx| p.alternar_obra(&quitar, cx)).con_icono(i::CLOSE_ROUNDED));
    lista
}

/// Un tomo: leído, leyendo o sin leer (sin repetir el que tiene) y la
/// ficha del manga, si está en Biblioteca.
fn opciones_tomo(obra: &ElementoBiblioteca, (actual, item): (Option<EstadoBiblioteca>, Option<String>), yo: &Yo) -> Vec<Opcion> {
    let mut lista = Vec::new();
    if actual != Some(EstadoBiblioteca::Completado) {
        lista.push(opcion_estado(yo, obra, ("Marcar como leído", i::CHECK_CIRCLE_OUTLINE_ROUNDED), EstadoBiblioteca::Completado));
    }
    if actual != Some(EstadoBiblioteca::EnCurso) {
        lista.push(opcion_estado(yo, obra, ("Marcar como leyendo", i::PLAY_ARROW_ROUNDED), EstadoBiblioteca::EnCurso));
    }
    if actual.is_some() {
        lista.push(opcion_estado(yo, obra, ("Marcar como sin leer", i::BOOKMARK_OUTLINE_ROUNDED), EstadoBiblioteca::Pendiente));
    }
    if let Some(id) = item {
        let ver = opcion_detalle(yo, "Ver el tomo en Biblioteca", move |p, window, cx| p.abrir_ficha(&id, Rc::from([id.clone()]), window, cx));
        lista.push(ver.con_icono(i::LOCAL_LIBRARY_ROUNDED));
    }
    lista
}

fn opcion_estado(yo: &Yo, obra: &ElementoBiblioteca, (texto, icono): (&str, char), estado: EstadoBiblioteca) -> Opcion {
    let obra = obra.clone();
    opcion_detalle(yo, texto.to_owned(), move |p, window, cx| p.estado_obra_coleccion(&obra, (estado, true), window, cx)).con_icono(icono)
}

/// `_enBloque`: «Marcar 4 como pendientes» con lo que va a pasar.
fn confirmar_bloque(obras: &[ElementoBiblioteca], estado: EstadoBiblioteca, p: &PantallaBiblioteca, yo: &Yo, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let e = &p.datos.read(cx).espacio;
    let tomos = obras.iter().all(es_tomo);
    let nuevas = obras.iter().filter(|o| obra_en_biblioteca(e, o).is_none()).count();
    let cambian = obras.len() - nuevas;
    let texto = if tomos {
        "Todos los tomos comparten la ficha del manga en tu Biblioteca.".to_owned()
    } else {
        let mut partes = Vec::new();
        if nuevas > 0 {
            partes.push(format!("Se añadirán {nuevas} a tu Biblioteca."));
        }
        if cambian > 0 {
            partes.push(format!("Se cambiará el estado de {cambian} que ya están en tu Biblioteca."));
        }
        partes.join(" ")
    };
    let quitar = |p: &mut PantallaBiblioteca| {
        if let Some(d) = &mut p.colecciones.detalle {
            d.en_bloque = None;
        }
    };
    let cancelar = boton::texto("coleccion-bloque-cancelar", "Cancelar", &tema).on_click({
        let cerrar = cerrar(yo, quitar);
        move |_, window, cx| cerrar(window, cx)
    });
    let aceptar =
        boton::relleno("coleccion-bloque-aceptar", &tema).child(boton::etiqueta("Aceptar", tema.m3_sobre_primario)).on_click(cx.listener(|p, _, _, cx| {
            let Some((obras, estado)) = p.colecciones.detalle.as_mut().and_then(|d| d.en_bloque.take()) else { return };
            p.poner_estado_obras(&obras, estado, cx);
            p.terminar_seleccion(cx);
        }));
    let titulo = format!("Marcar {} como {}", obras.len(), estado_en_plural(estado, tomos));
    Dialogo::new(titulo, dialogo::texto(texto, &tema), cerrar(yo, quitar)).accion(cancelar).accion(aceptar).prioridad(PRIORIDAD).into_any_element()
}

impl PantallaBiblioteca {
    /// Clic derecho sobre una portada: el menú de Biblioteca si la obra ya
    /// está en ella (sin las opciones de añadir); si no, el de la saga.
    pub(super) fn menu_obra_coleccion(&mut self, obra: &ElementoBiblioteca, raton: Point<Pixels>, cx: &mut Context<Self>) {
        let item = obra_en_biblioteca(&self.datos.read(cx).espacio, obra).map(|i| i.id.clone());
        match item {
            Some(id) => self.abrir_menu_obra(&id, raton, cx),
            None => {
                let menu = MenuDetalle::Obra(Box::new(obra.clone()));
                self.con_detalle(cx, |d| d.menu = Some((menu, Ancla::Raton(raton))));
            }
        }
    }
}

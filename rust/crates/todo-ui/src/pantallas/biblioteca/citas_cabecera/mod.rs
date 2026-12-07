//! «Citas de tus libros» de la cabecera (`LibraryQuotesDialog`): todas las
//! citas, buscables por cita, libro o autor, con editar, borrar y copiar.
//!
//! - `por_libro`: la vista «Por libro» (libros a la izquierda, citas a la derecha).
//! - `tarjeta`: la tarjeta de una cita.

mod por_libro;
mod tarjeta;

use std::rc::Rc;

use gpui_kit::{div, point, prelude::*, px, AnyElement, AppContext, Context, Div, Entity, ScrollHandle, Stateful, Window};
use todo_aplicacion::biblioteca::citas::{self, OrdenTodas};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, fuentes, iconos as i, marco, Tema};

use super::ficha_citas::{self, EstadoCitas};
use super::PantallaBiblioteca;

const PRIORIDAD: usize = 8;

/// El diálogo abierto: su búsqueda, su scroll y las citas que se tocan.
pub struct CitasCabecera {
    busqueda: Entity<Campo>,
    desplazamiento: ScrollHandle,
    libros: ScrollHandle,
    por_libro: bool,
    libro: Option<String>,
    con_nota: bool,
    por_fecha: bool,
    orden_todas: OrdenTodas,
    menu_orden: Option<Ancla>,
    pub estado: EstadoCitas,
}

impl CitasCabecera {
    fn volver_al_inicio(&self) {
        self.desplazamiento.set_offset(point(px(0.0), px(0.0)));
    }

    fn restablecer_listas(&self) {
        self.volver_al_inicio();
        self.libros.set_offset(point(px(0.0), px(0.0)));
    }
}

impl PantallaBiblioteca {
    pub(super) fn abrir_citas(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let busqueda = cx.new(|cx| Campo::new("", estilo, window, cx).pista("Buscar citas, libros o autores"));
        cx.subscribe(&busqueda, |p, _, _: &EventoCampo, cx| {
            if let Some(c) = &p.citas_cabecera {
                c.restablecer_listas();
            }
            cx.notify();
        })
        .detach();
        self.citas_cabecera = Some(CitasCabecera {
            busqueda,
            desplazamiento: ScrollHandle::new(),
            libros: ScrollHandle::new(),
            por_libro: true,
            libro: None,
            con_nota: false,
            por_fecha: false,
            orden_todas: OrdenTodas::default(),
            menu_orden: None,
            estado: EstadoCitas::default(),
        });
        cx.notify();
    }

    fn cerrar_citas(&mut self, cx: &mut Context<Self>) {
        self.citas_cabecera = None;
        cx.notify();
    }

    /// Cambia algo del diálogo abierto y lo redibuja.
    fn tocar_citas(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut CitasCabecera)) {
        if let Some(c) = &mut self.citas_cabecera {
            cambio(c);
        }
        cx.notify();
    }
}

/// Las tarjetas que coinciden con la búsqueda, o el aviso de que no hay.
fn lista(p: &PantallaBiblioteca, c: &CitasCabecera, tema: &Tema, ancho: f32, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let todas = citas::de_todos(&espacio.estado.biblioteca);
    let hay_citas = !todas.is_empty();
    let orden = c.por_libro.then(|| citas::orden_libros(espacio, &todas));
    let consulta = c.busqueda.read(cx).texto().to_owned();
    let mut encontradas: Vec<_> =
        todas.into_iter().filter(|(e, cita)| (!c.con_nota || !cita.nota.trim().is_empty()) && citas::coincide(e, cita, &consulta)).collect();
    if !c.por_libro {
        citas::ordenar_todas(&mut encontradas, c.orden_todas);
    }
    if encontradas.is_empty() {
        let texto = if hay_citas { "No hay citas que coincidan" } else { "Todavía no hay citas en tus libros" };
        return div().size_full().flex().items_center().justify_center().child(cuerpo_grande(texto, tema.m3_variante).centrado()).into_any_element();
    }
    match orden {
        Some(orden) => por_libro::vista(&encontradas, &orden, c, (tema, ancho), cx),
        None => tarjeta::tarjetas(&encontradas, c, tema, cx).into_any_element(),
    }
}

/// El diálogo y, encima, los de editar, borrar o leer una cita.
pub fn capas(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(c) = &p.citas_cabecera else { return Vec::new() };
    let tema = Tema::actual(cx);
    let ventana = window.viewport_size();
    let hueco = (1120f32.min(f32::from(ventana.width) - 48.0), 800f32.min(f32::from(ventana.height) - 48.0));
    let contenido = div()
        .size_full()
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(cabecera(&tema, cx))
        .child(div().h(px(16.0)))
        .child(busqueda(c, &tema, window, cx))
        .child(pestanas(c, &tema, cx))
        .child(div().flex_1().min_h_0().child(lista(p, c, &tema, hueco.0 - 48.0, cx)));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_citas(cx));
    });
    let mut capas = vec![dialogo::libre("citas-biblioteca", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx)];
    capas.extend(ficha_citas::capas(&c.estado, window, cx));
    capas.extend(c.menu_orden.map(|ancla| menu_orden(c, ancla, cx)));
    capas
}

/// Campo de búsqueda y filtro «Con nota».
fn busqueda(c: &CitasCabecera, tema: &Tema, window: &Window, cx: &Context<PantallaBiblioteca>) -> Div {
    let enfocado = c.busqueda.read(cx).enfocado(window);
    let filtro = control("citas-con-nota", "Con nota", i::NOTES_OUTLINED, c.con_nota, tema).on_click(cx.listener(|p, _, _, cx| {
        p.tocar_citas(cx, |c| {
            c.con_nota = !c.con_nota;
            c.restablecer_listas();
        });
    }));
    div()
        .flex()
        .gap(px(12.0))
        .items_center()
        .child(div().flex_1().min_w_0().child(marco::campo(tema, enfocado, Some(i::SEARCH_ROUNDED), c.busqueda.clone(), None)))
        .child(filtro)
}

/// «Todas» y «Por libro».
fn pestanas(c: &CitasCabecera, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let pestana = |id, texto, icono, por_libro| {
        control(id, texto, icono, c.por_libro == por_libro, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.tocar_citas(cx, |c| {
                c.por_libro = por_libro;
                c.restablecer_listas();
            });
        }))
    };
    div()
        .py(px(14.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(pestana("todas-las-citas", "Todas", i::FORMAT_LIST_BULLETED_ROUNDED, false))
        .child(pestana("citas-por-libro", "Por libro", i::MENU_BOOK_OUTLINED, true))
        .when(!c.por_libro, |fila| fila.child(div().flex_1()).child(por_libro::selector_orden(c, tema, cx)))
}

/// Lo que se elige en el menú de orden: en «Por libro», por página o por
/// fecha; en «Todas», uno de `OrdenTodas`.
#[derive(Clone, Copy)]
enum Eleccion {
    PorFecha(bool),
    Todas(OrdenTodas),
}

impl Eleccion {
    fn aplicar(self, c: &mut CitasCabecera) {
        match self {
            Self::PorFecha(por_fecha) => c.por_fecha = por_fecha,
            Self::Todas(orden) => c.orden_todas = orden,
        }
        c.volver_al_inicio();
    }
}

fn elecciones(c: &CitasCabecera) -> Vec<(&'static str, Eleccion, bool)> {
    if c.por_libro {
        vec![("Por página", Eleccion::PorFecha(false), !c.por_fecha), ("Más recientes", Eleccion::PorFecha(true), c.por_fecha)]
    } else {
        OrdenTodas::TODOS.iter().map(|&o| (o.nombre(), Eleccion::Todas(o), o == c.orden_todas)).collect()
    }
}

/// El menú de orden: el de las citas de un libro o el de «Todas».
fn menu_orden(c: &CitasCabecera, ancla: Ancla, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let yo = cx.weak_entity();
    let cambiar = move |eleccion: Option<Eleccion>| {
        let yo = yo.clone();
        move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |p, cx| {
                p.tocar_citas(cx, |c| {
                    c.menu_orden = None;
                    if let Some(eleccion) = eleccion {
                        eleccion.aplicar(c);
                    }
                });
            });
        }
    };
    let opciones = elecciones(c).into_iter().map(|(texto, eleccion, marcada)| Opcion::new(texto, cambiar(Some(eleccion))).marcada(marcada)).collect();
    let alto = match ancla {
        Ancla::Boton(b) => f32::from(b.size.height),
        Ancla::Raton(_) => 0.0,
    };
    Menu::new(opciones, ancla, cambiar(None)).sobre(PRIORIDAD + 1).desplazado(alto + 4.0, None).into_any_element()
}

fn control(id: &'static str, texto: &'static str, icono: char, activo: bool, tema: &Tema) -> Stateful<Div> {
    if activo {
        boton::relleno_con_icono(id, icono, texto, tema)
    } else {
        boton::contorno_con_icono(id, icono, texto, tema)
    }
}

/// `bodyLarge`: 16 con altura 1,5.
fn cuerpo_grande(texto: impl Into<gpui_kit::SharedString>, color: gpui_kit::Rgba) -> Texto {
    Texto::new(texto, color).familia(fuentes::SANS).tam(16.0).alto(1.5).espaciado(0.5)
}

fn cabecera(tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let cerrar = boton::de_icono("cerrar-citas", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_citas(cx)));
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::FORMAT_QUOTE_ROUNDED, tema.m3_primario).tam(24.0))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::titulo_grande("Citas de tus libros", tema.m3_sobre_menu).peso(700)))
        .child(cerrar)
}

//! Diálogos del calendario (`_showCalendarEventEditor` y
//! `_showReserveTaskBlock`).
//!
//! - `evento`: «Nuevo evento» o «Editar evento», con «¿Borrar el evento?».
//! - `bloque`: «Reservar tiempo para una tarea».
//!
//! Flutter abre aquí los selectores de fecha y hora de Material; en Rust se
//! usan los de Todo, los mismos que el editor de tareas.

mod bloque;
mod evento;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use gpui_kit::{div, prelude::*, px, App, Context, Div, Entity, EventEmitter, Stateful, Window};
use todo_aplicacion::Espacio;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::selector_hora::{EventoHora, SelectorHora};
use todo_ui_kit::tema::argb;
use todo_ui_kit::{boton, marco, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;

/// Dibujo: el diálogo en 10, sus menús en 12, la confirmación en 20 y los
/// selectores (que se dibujan en 30) encima de todo.
const PRIORIDAD_MENU: usize = 12;
const PRIORIDAD_CONFIRMAR: usize = 20;

enum Forma {
    Evento(evento::Evento),
    Bloque(bloque::Bloque),
}

/// Qué cambia el selector de fecha u hora abierto.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Objetivo {
    Dia,
    UltimoDia,
    Desde,
    Hasta,
}

pub(super) struct Dialogo {
    datos: Entity<Datos>,
    forma: Forma,
    selector_fecha: Option<Entity<SelectorFecha>>,
    selector_hora: Option<Entity<SelectorHora>>,
}

impl EventEmitter<Cerrar> for Dialogo {}

impl Dialogo {
    /// Editor de un evento (`id`) o uno nuevo en `dia`.
    pub fn evento(datos: Entity<Datos>, id: Option<String>, dia: NaiveDate, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let forma = Forma::Evento(evento::Evento::new(&datos, id, dia, window, cx));
        Self { datos, forma, selector_fecha: None, selector_hora: None }
    }

    /// «Reservar tiempo para una tarea» desde `inicio`.
    pub fn bloque(datos: Entity<Datos>, inicio: NaiveDateTime, cx: &mut Context<Self>) -> Self {
        let forma = Forma::Bloque(bloque::Bloque::new(&datos.read(cx).espacio, inicio));
        Self { datos, forma, selector_fecha: None, selector_hora: None }
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        cx.emit(Cerrar);
    }

    /// Aplica un cambio a los datos y cierra.
    fn guardar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
        self.cerrar(cx);
    }

    fn abrir_fecha(&mut self, objetivo: Objetivo, inicial: NaiveDate, primera: NaiveDate, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let ultima = NaiveDate::from_ymd_opt(2100, 1, 1).unwrap_or(inicial);
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe(&selector, move |d, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                d.poner_fecha(objetivo, *dia);
            }
            d.selector_fecha = None;
            cx.notify();
        })
        .detach();
        self.selector_fecha = Some(selector);
        cx.notify();
    }

    fn abrir_hora(&mut self, objetivo: Objetivo, inicial: NaiveTime, cx: &mut Context<Self>) {
        let ahora = self.datos.read(cx).espacio.ahora();
        let selector = cx.new(|_| SelectorHora::new(Some(inicial), ahora));
        cx.subscribe(&selector, move |d, _, evento: &EventoHora, cx| {
            if let EventoHora::Elegida(Some(hora)) = evento {
                d.poner_hora(objetivo, *hora);
            }
            d.selector_hora = None;
            cx.notify();
        })
        .detach();
        self.selector_hora = Some(selector);
        cx.notify();
    }

    fn poner_fecha(&mut self, objetivo: Objetivo, dia: NaiveDate) {
        match &mut self.forma {
            Forma::Evento(e) => e.poner_fecha(objetivo, dia),
            Forma::Bloque(b) => b.inicio = dia.and_time(b.inicio.time()),
        }
    }

    fn poner_hora(&mut self, objetivo: Objetivo, hora: NaiveTime) {
        match &mut self.forma {
            Forma::Evento(e) => e.poner_hora(objetivo, hora),
            Forma::Bloque(b) => b.inicio = b.inicio.date().and_time(hora),
        }
    }

    /// Cierre del diálogo para los marcos del kit.
    fn al_cerrar(cx: &Context<Self>) -> impl Fn(&mut Window, &mut App) + 'static {
        let dialogo = cx.weak_entity();
        move |_, cx| {
            let _ = dialogo.update(cx, |d, cx| d.cerrar(cx));
        }
    }
}

impl Render for Dialogo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let contenido = match &self.forma {
            Forma::Evento(e) => evento::dibujar(e, &tema, window, cx).into_any_element(),
            Forma::Bloque(b) => bloque::dibujar(b, &self.datos, &tema, cx).into_any_element(),
        };
        div().absolute().child(contenido).children(self.selector_fecha.clone()).children(self.selector_hora.clone())
    }
}

/// `OutlinedButton.icon` de las fechas y horas.
fn boton_con_icono(id: &'static str, icono: char, texto: String, tema: &Tema) -> Stateful<Div> {
    let tinta = tema.texto_fuerte;
    boton::contorno(id, tema).child(Icono::new(icono, tinta).tam(18.0)).child(div().w(px(8.0))).child(boton::etiqueta(texto, tinta))
}

/// Un desplegable con `labelText`: la etiqueta siempre va sobre el borde.
fn con_etiqueta(campo: impl IntoElement, etiqueta: &'static str, tema: &Tema) -> Div {
    div().relative().w_full().child(campo).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}

/// Texto del botón relleno de los diálogos.
fn tinta_rellena(tema: &Tema) -> gpui_kit::Rgba {
    if tema.oscuro {
        tema.m3_sobre_primario
    } else {
        argb(0xFFFF_FFFF)
    }
}

/// `d/m/aaaa`.
fn fecha_corta(dia: NaiveDate) -> String {
    dia.format("%-d/%-m/%Y").to_string()
}

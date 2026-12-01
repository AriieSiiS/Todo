//! «Reservar tiempo para una tarea» (`_showReserveTaskBlock`).

use std::rc::Rc;

use chrono::{Duration, NaiveDateTime};
use gpui_kit::{div, prelude::*, px, App, Context, Div, Entity, Window};
use todo_aplicacion::Espacio;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::dialogo::Dialogo as Marco;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{boton_con_icono, con_etiqueta, fecha_corta, tinta_rellena, Dialogo, Forma, Objetivo, PRIORIDAD_MENU};
use crate::datos::Datos;
use crate::pantallas::calendario::piezas::NARANJA;

/// Duraciones que se ofrecen (más la de la tarea, si es otra).
const DURACIONES: [i64; 9] = [15, 30, 45, 60, 90, 120, 180, 240, 480];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lista {
    Tareas,
    Duracion,
}

pub(super) struct Bloque {
    /// Tareas principales y activas: id y título.
    tareas: Vec<(String, String)>,
    elegida: usize,
    pub inicio: NaiveDateTime,
    minutos: i64,
    menu: Option<Lista>,
    medida_tarea: Medida,
    medida_duracion: Medida,
}

impl Bloque {
    /// Empieza con la primera tarea: su bloque o `propuesto` (a las 10 si es
    /// medianoche).
    pub fn new(espacio: &Espacio, propuesto: NaiveDateTime) -> Self {
        let tareas = espacio.tareas_reservables();
        let (inicio, minutos) = tareas.first().map_or((propuesto, 60), |(id, _)| espacio.propuesta_bloque(id, propuesto));
        Self { tareas, elegida: 0, inicio, minutos, menu: None, medida_tarea: Medida::default(), medida_duracion: Medida::default() }
    }

    fn id(&self) -> &str {
        self.tareas.get(self.elegida).map_or("", |(id, _)| id.as_str())
    }

    /// Otra tarea trae su duración y, si ya tiene bloque, su hora.
    fn elegir_tarea(&mut self, n: usize, espacio: &Espacio) {
        self.elegida = n.min(self.tareas.len().saturating_sub(1));
        let (inicio, minutos) = espacio.propuesta_bloque(self.id(), self.inicio);
        self.inicio = inicio;
        self.minutos = minutos;
    }

    fn duraciones(&self) -> Vec<i64> {
        let mut todas: Vec<i64> = DURACIONES.to_vec();
        if !todas.contains(&self.minutos) {
            todas.push(self.minutos);
            todas.sort_unstable();
        }
        todas
    }
}

fn con_bloque(d: &mut Dialogo, f: impl FnOnce(&mut Bloque)) {
    if let Forma::Bloque(b) = &mut d.forma {
        f(b);
    }
}

pub(super) fn dibujar(b: &Bloque, datos: &Entity<Datos>, tema: &Tema, cx: &mut Context<Dialogo>) -> Div {
    let fin = b.inicio + Duration::minutes(b.minutos);
    let espacio = &datos.read(cx).espacio;
    let (solapes, tiene_bloque) = (espacio.solapes(b.inicio, fin, Some(b.id()), None), espacio.tiene_bloque(b.id()));
    let abrir = |lista: Lista| {
        cx.listener(move |d, _, _, cx| {
            con_bloque(d, |b| b.menu = Some(lista));
            cx.notify();
        })
    };
    let titulo = b.tareas.get(b.elegida).map_or(String::new(), |(_, t)| t.clone());
    let tarea = desplegable::campo("tarea-bloque", &Opcion::texto(titulo).fuerte(), None, &b.medida_tarea, tema).on_click(abrir(Lista::Tareas));
    let duracion = desplegable::campo("duracion-bloque", &Opcion::texto(format!("{} minutos", b.minutos)).fuerte(), None, &b.medida_duracion, tema)
        .on_click(abrir(Lista::Duracion));
    let (dia, hora) = (b.inicio.date(), b.inicio.time());
    let fecha = boton_con_icono("dia-bloque", i::CALENDAR_TODAY_OUTLINED, fecha_corta(dia), tema)
        .flex_1()
        .on_click(cx.listener(move |d, _, _, cx| d.abrir_fecha(Objetivo::Dia, dia, chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap_or(dia), cx)));
    let reloj = boton_con_icono("hora-bloque", i::SCHEDULE, hora.format("%H:%M").to_string(), tema)
        .on_click(cx.listener(move |d, _, _, cx| d.abrir_hora(Objetivo::Desde, hora, cx)));
    let aviso = (!solapes.is_empty()).then(|| {
        let texto = format!("Se solapa con {}. Puedes ajustar la hora o guardar igualmente.", solapes.join(", "));
        div().pt(px(10.0)).flex().justify_center().child(Texto::cuerpo(texto, argb(NARANJA)))
    });
    let contenido = div()
        .w(px(480.0))
        .flex()
        .flex_col()
        .child(con_etiqueta(tarea, "Tarea", tema))
        .child(div().h(px(12.0)))
        .child(div().flex().child(fecha).child(div().w(px(8.0)).flex_none()).child(reloj))
        .child(div().h(px(12.0)))
        .child(con_etiqueta(duracion, "Duración", tema))
        .child(div().h(px(12.0)))
        .child(div().flex().justify_center().child(Texto::cuerpo(format!("Hasta las {}", fin.format("%H:%M")), tema.texto_fuerte)))
        .children(aviso);
    let marco_ = acciones(Marco::new("Reservar tiempo para una tarea", contenido, Dialogo::al_cerrar(cx)), tiene_bloque, tema, cx);
    div().child(marco_).children(menu(b, cx))
}

/// «Quitar bloque» (si ya lo hay), «Cancelar» y «Reservar».
fn acciones(mut marco_: Marco, tiene_bloque: bool, tema: &Tema, cx: &mut Context<Dialogo>) -> Marco {
    if tiene_bloque {
        marco_ = marco_.accion(boton::texto("quitar-bloque", "Quitar bloque", tema).on_click(cx.listener(|d, _, _, cx| {
            let Forma::Bloque(b) = &d.forma else { return };
            let id = b.id().to_owned();
            d.guardar(cx, move |e| e.quitar_bloque(&id));
        })));
    }
    marco_.accion(boton::texto("cancelar-bloque", "Cancelar", tema).on_click(cx.listener(|d, _, _, cx| d.cerrar(cx)))).accion(
        boton::relleno_de_color("reservar-bloque", "Reservar", tema.acento, tinta_rellena(tema)).on_click(cx.listener(|d, _, _, cx| {
            let Forma::Bloque(b) = &d.forma else { return };
            let (id, inicio, minutos) = (b.id().to_owned(), b.inicio, b.minutos);
            d.guardar(cx, move |e| e.reservar_bloque(&id, inicio, minutos));
        })),
    )
}

/// La lista abierta de «Tarea» o «Duración».
fn menu(b: &Bloque, cx: &mut Context<Dialogo>) -> Option<impl IntoElement> {
    let lista = b.menu?;
    let dialogo = cx.weak_entity();
    let cerrar = {
        let dialogo = dialogo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = dialogo.update(cx, |d, cx| {
                con_bloque(d, |b| b.menu = None);
                cx.notify();
            });
        })
    };
    let duraciones = b.duraciones();
    let (opciones, elegida, medida) = match lista {
        Lista::Tareas => (b.tareas.iter().map(|(_, t)| Opcion::texto(t.clone()).fuerte()).collect(), b.elegida, &b.medida_tarea),
        Lista::Duracion => {
            let opciones = duraciones.iter().map(|m| Opcion::texto(format!("{m} minutos")).fuerte()).collect();
            (opciones, duraciones.iter().position(|m| *m == b.minutos).unwrap_or(0), &b.medida_duracion)
        }
    };
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = dialogo.update(cx, |d, cx| {
            let datos = d.datos.clone();
            if let Forma::Bloque(b) = &mut d.forma {
                match lista {
                    Lista::Tareas => b.elegir_tarea(n, &datos.read(cx).espacio),
                    Lista::Duracion => b.minutos = duraciones.get(n).copied().unwrap_or(b.minutos),
                }
                b.menu = None;
            }
            cx.notify();
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, medida.limites(), al_elegir, cerrar).prioridad(PRIORIDAD_MENU))
}

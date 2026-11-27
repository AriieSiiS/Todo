//! Pantalla Hoy (`today_page.dart`).
//!
//! - `cabecera`: título, fecha y botones de arriba.
//! - `tablero`: tarjeta de tareas del día y tarjeta de completadas.
//! - `fila`: fila de tarea, de subtarea y de completada.
//! - `lateral`: semana activa y resumen.
//! - `nota_rapida`: panel de notas de la bandeja.

mod cabecera;
mod fila;
mod lateral;
mod nota_rapida;
mod tablero;

use std::collections::BTreeSet;
use std::time::Duration;

use chrono::NaiveDate;
use gpui_kit::{div, prelude::*, px, Context, Entity, Window};
use todo_aplicacion::Espacio;
use todo_dominio::tarea::Tarea;
use todo_ui_kit::Tema;

use crate::datos::Datos;

pub struct PantallaHoy {
    datos: Entity<Datos>,
    dia: NaiveDate,
    filtro: Option<String>,
    ver_completadas: bool,
    subtareas_abiertas: bool,
    seleccionando: bool,
    elegidas: BTreeSet<String>,
    /// Tareas que se están completando: se ven marcadas un momento antes de irse.
    fantasmas: Vec<Tarea>,
    desvaneciendo: BTreeSet<String>,
}

/// Lo que necesitan las partes de la pantalla para dibujarse.
pub(super) struct Vista<'a> {
    pub espacio: &'a Espacio,
    pub pantalla: &'a PantallaHoy,
    pub tema: Tema,
    pub hoy: NaiveDate,
}

impl PantallaHoy {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let dia = datos.read(cx).espacio.dia_logico();
        Self {
            datos,
            dia,
            filtro: None,
            ver_completadas: false,
            subtareas_abiertas: true,
            seleccionando: false,
            elegidas: BTreeSet::new(),
            fantasmas: Vec::new(),
            desvaneciendo: BTreeSet::new(),
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// Vuelve al estado limpio al cambiar de día o de filtro.
    fn reiniciar(&mut self) {
        self.ver_completadas = false;
        self.seleccionando = false;
        self.elegidas.clear();
        self.fantasmas.clear();
        self.desvaneciendo.clear();
    }

    fn elegir_dia(&mut self, dia: NaiveDate, cx: &mut Context<Self>) {
        if dia != self.dia {
            self.dia = dia;
            self.reiniciar();
            cx.notify();
        }
    }

    fn mover_dia(&mut self, adelante: bool, cx: &mut Context<Self>) {
        self.cambiar(cx, |e| if adelante { e.avanzar_dia() } else { e.retroceder_dia() });
        self.dia = self.datos.read(cx).espacio.dia_logico();
        self.reiniciar();
        cx.notify();
    }

    fn poner_filtro(&mut self, filtro: Option<String>, cx: &mut Context<Self>) {
        if filtro != self.filtro {
            self.filtro = filtro;
            self.reiniciar();
            cx.notify();
        }
    }

    fn alternar_eleccion(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.elegidas.remove(id) {
            self.elegidas.insert(id.to_owned());
        }
        cx.notify();
    }

    fn alternar_modo_seleccion(&mut self, cx: &mut Context<Self>) {
        self.seleccionando = !self.seleccionando;
        if !self.seleccionando {
            self.elegidas.clear();
        }
        cx.notify();
    }

    /// Marca la tarea, espera un poco y la completa (`_toggleTaskCompletion`).
    fn completar(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.fantasmas.iter().any(|t| t.id == id) {
            return;
        }
        let espacio = &self.datos.read(cx).espacio;
        let Some(tarea) = espacio.estado.tarea(id) else { return };
        if tarea.es_subtarea() || espacio.completada_en_dia(tarea, self.dia) {
            self.cambiar(cx, |e| e.alternar_tarea(id));
            return;
        }
        self.fantasmas.push(tarea.clone());
        cx.notify();
        let id = id.to_owned();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(Duration::from_millis(900)).await;
            let _ = pantalla.update(cx, |p, cx| {
                p.cambiar(cx, |e| e.alternar_tarea(&id));
                p.desvaneciendo.insert(id.clone());
                cx.notify();
            });
            cx.background_executor().timer(Duration::from_millis(650)).await;
            let _ = pantalla.update(cx, |p, cx| {
                p.fantasmas.retain(|t| t.id != id);
                p.desvaneciendo.remove(&id);
                cx.notify();
            });
        })
        .detach();
    }

    fn marcada(&self, id: &str) -> bool {
        self.fantasmas.iter().any(|t| t.id == id)
    }
}

impl<'a> Vista<'a> {
    /// Tareas del tablero: las del día, filtradas, más las que se están completando.
    pub fn tareas(&self) -> Vec<&'a Tarea> {
        let filtro = self.pantalla.filtro.as_deref();
        let pasa = |t: &Tarea| filtro.is_none_or(|f| t.categorias.iter().any(|c| c == f));
        let mut lista: Vec<&Tarea> = self.espacio.tareas_del_dia(self.pantalla.dia).into_iter().filter(|t| pasa(t)).collect();
        if self.pantalla.fantasmas.is_empty() {
            return lista;
        }
        for fantasma in &self.pantalla.fantasmas {
            if !lista.iter().any(|t| t.id == fantasma.id) && pasa(fantasma) {
                lista.push(fantasma);
            }
        }
        lista.sort_by(|a, b| a.orden_manual.total_cmp(&b.orden_manual));
        lista
    }

    pub fn es_hoy(&self) -> bool {
        self.pantalla.dia == self.hoy
    }
}

impl Render for PantallaHoy {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let datos = self.datos.read(cx);
        let espacio = &datos.espacio;
        let vista = Vista { espacio, pantalla: self, tema: Tema::actual(cx), hoy: espacio.dia_logico() };
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera::cabecera(&vista, cx))
            .child(div().h(px(14.0)).flex_none())
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(tablero::columna(&vista, cx))
                    .child(div().w(px(16.0)).flex_none())
                    .child(lateral::columna(&vista, cx)),
            )
    }
}

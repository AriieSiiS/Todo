//! El Wrapped de un tipo y un año a pantalla completa (`_PantallaWrapped`):
//! calcula el resumen en segundo plano, monta las diapositivas y guarda la
//! música elegida.

use std::rc::Rc;

use chrono::{Datelike, NaiveDateTime};
use gpui_kit::{deferred, div, prelude::*, px, AppContext, Context, Entity, EventEmitter, Render, Subscription, Task, Window};
use todo_aplicacion::biblioteca::colecciones::Catalogo;
use todo_aplicacion::wrapped::juegos::DatosSteam;
use todo_aplicacion::wrapped::textos::fecha_larga;
use todo_aplicacion::wrapped::{Ajustes, EstadoWrapped, Tipo};
use todo_ui_kit::dialogo;
use todo_ui_kit::progreso;

use super::calculado::{Calculado, Fuente};
use super::diapositivas::{diapositivas_de, portadas_de};
use super::lienzo::{blanco, color, BLANCO};
use super::piezas::precargar_colores;
use super::reproductor::{Arranque, EventoReproductor, Reproductor};
use crate::datos::Datos;

const AJUSTES: &str = "ajustes.json";
const ESTADO: &str = "estado.json";

pub enum EventoWrapped {
    Cerrar,
}

pub struct PantallaWrapped {
    tipo: Tipo,
    anio: i32,
    datos: Entity<Datos>,
    catalogo: &'static Catalogo,
    ajustes: Ajustes,
    reproductor: Option<Entity<Reproductor>>,
    /// Diapositiva por la que seguir al recalcular.
    indice: usize,
    _calculo: Option<Task<()>>,
    _eventos: Option<Subscription>,
}

impl EventEmitter<EventoWrapped> for PantallaWrapped {}

/// Ajustes guardados (los de Flutter si aún no hay de Rust).
pub fn leer_ajustes() -> Ajustes {
    todo_almacen::wrapped::leer_archivo(AJUSTES).map(|v| Ajustes::desde_json(&v)).unwrap_or_default()
}

fn guardar_ajustes(ajustes: &Ajustes) {
    let previo = todo_almacen::wrapped::leer_archivo(AJUSTES);
    let _ = todo_almacen::wrapped::escribir(AJUSTES, &ajustes.sobre_archivo(previo.as_ref()));
}

impl PantallaWrapped {
    pub fn new(tipo: Tipo, anio: i32, datos: Entity<Datos>, catalogo: &'static Catalogo, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut p = PantallaWrapped { tipo, anio, datos, catalogo, ajustes: leer_ajustes(), reproductor: None, indice: 0, _calculo: None, _eventos: None };
        p.marcar_visto(cx);
        p.calcular(window, cx);
        p
    }

    fn ahora(&self, cx: &gpui_kit::App) -> NaiveDateTime {
        self.datos.read(cx).espacio.ahora()
    }

    /// Al abrir uno ya publicado, deja de avisar de él.
    fn marcar_visto(&self, cx: &gpui_kit::App) {
        let ahora = self.ahora(cx);
        if ahora < self.ajustes.publicacion(self.anio) {
            return;
        }
        let mut estado = todo_almacen::wrapped::leer_archivo(ESTADO).map(|v| EstadoWrapped::desde_json(&v)).unwrap_or_default();
        estado.marcar_visto(self.tipo, self.anio, ahora);
        let _ = todo_almacen::wrapped::escribir(ESTADO, &estado.json());
    }

    fn vista_previa(&self, cx: &gpui_kit::App) -> Option<String> {
        let fecha = self.ajustes.publicacion(self.anio);
        if self.ahora(cx) >= fecha {
            return None;
        }
        let otro = if fecha.year() == self.anio { String::new() } else { format!(" de {}", fecha.year()) };
        Some(format!(
            "Vista previa. Tu Wrapped de {} se publica el {}{otro}; hasta entonces se va completando con lo que leas.",
            self.anio,
            fecha_larga(fecha.date(), false)
        ))
    }

    fn calcular(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let estado = &self.datos.read(cx).espacio.estado;
        let (biblioteca, propositos) = (estado.biblioteca.clone(), estado.propositos.clone());
        let (tipo, anio, catalogo, ajustes) = (self.tipo, self.anio, self.catalogo, self.ajustes.clone());
        let fondo = cx.background_executor().spawn(async move {
            let steam = if matches!(tipo, Tipo::Juegos | Tipo::General) {
                let (logros, minutos) = todo_almacen::wrapped::datos_steam();
                DatosSteam { logros, minutos }
            } else {
                DatosSteam::default()
            };
            let calc = Calculado::calcular(Fuente { tipo, anio, biblioteca, propositos, catalogo, steam, ajustes });
            precargar_colores(portadas_de(calc.resumen()));
            calc
        });
        self._calculo = Some(cx.spawn_in(window, async move |p, cx| {
            let calc = fondo.await;
            let _ = p.update_in(cx, |p, window, cx| p.mostrar(calc, window, cx));
        }));
    }

    fn mostrar(&mut self, calc: Calculado, window: &mut Window, cx: &mut Context<Self>) {
        let calc = Rc::new(calc);
        let diapositivas = diapositivas_de(&calc);
        let propios = self.ajustes.para(self.tipo, self.anio);
        let arranque = Arranque {
            tipo: self.tipo,
            diapositivas,
            segundos: propios.segundos(),
            musica: propios.musica.clone(),
            vista_previa: self.vista_previa(cx),
            indice: self.indice,
        };
        let reproductor = cx.new(|cx| Reproductor::new(arranque, window, cx));
        self._eventos = Some(cx.subscribe_in(&reproductor, window, Self::evento));
        self.reproductor = Some(reproductor);
        cx.notify();
    }

    fn evento(&mut self, r: &Entity<Reproductor>, e: &EventoReproductor, _: &mut Window, cx: &mut Context<Self>) {
        match e {
            EventoReproductor::Cerrar => cx.emit(EventoWrapped::Cerrar),
            EventoReproductor::Musica(valor) => self.guardar_musica(valor),
            EventoReproductor::Personalizar(indice) => {
                self.indice = *indice;
                r.update(cx, |r, cx| r.avisar("Personalizar llega en el siguiente paso.", cx));
            }
        }
    }

    /// Guarda la pista elegida en el reproductor sin reiniciarlo.
    fn guardar_musica(&mut self, valor: &str) {
        let mut propio = self.ajustes.por_clave.get(&todo_aplicacion::wrapped::modelo::clave_de(self.tipo, self.anio)).cloned().unwrap_or_default();
        propio.musica = Some(valor.to_owned());
        self.ajustes.con_tipo(self.tipo, self.anio, propio, false);
        guardar_ajustes(&self.ajustes);
    }
}

impl Render for PantallaWrapped {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(r) = &self.reproductor {
            return r.clone().into_any_element();
        }
        let ventana = window.viewport_size();
        let yo = cx.entity().downgrade();
        let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoWrapped::Cerrar));
        });
        let carga = div()
            .w(ventana.width)
            .h(ventana.height)
            .bg(color(0xFF05_0508))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(dialogo::escape_de(40, cerrar))
            .child(progreso::circular(30.0, 2.5, 0.25, blanco(0.0), BLANCO));
        deferred(gpui_kit::anchored().position(gpui_kit::point(px(0.0), px(0.0))).child(carga)).with_priority(40).into_any_element()
    }
}

//! Reproductor a pantalla completa, común a todos los Wrapped
//! (`ReproductorWrapped`): avanza solo, se pausa con Espacio, se mueve con
//! las flechas y suena con música.

use std::path::PathBuf;
use std::time::Instant;

use gpui_kit::{Context, EventEmitter, FocusHandle, KeyDownEvent, Task, Window};
use todo_aplicacion::wrapped::modelo::{musica, pista, Tipo};

use super::descargas::Tarea;
use super::diapositiva::{duraciones, Diapositiva};
use super::musica::{ruta_de, Musica};

pub enum EventoReproductor {
    Cerrar,
    /// Abrir «Personalizar» desde la diapositiva actual.
    Personalizar(usize),
    /// Se eligió otra pista (para guardarla en los ajustes).
    Musica(String),
}

pub struct Reproductor {
    pub(super) tipo: Tipo,
    pub(super) anio: i32,
    pub(super) diapositivas: Vec<Diapositiva>,
    pub(super) duraciones: Vec<f32>,
    pub(super) indice: usize,
    /// Avance guardado al pausar o al cambiar de diapositiva.
    avance: f32,
    /// Desde cuándo corre el reloj (`None` en pausa).
    desde: Option<Instant>,
    pub(super) terminado: bool,
    musica: Musica,
    pub(super) valor_musica: Option<String>,
    pub(super) musica_activa: bool,
    pub(super) hay_musica: bool,
    pub(super) vista_previa: Option<String>,
    pub(super) menu_musica: bool,
    pub(super) aviso: Option<String>,
    /// Carpeta que abre «Abrir carpeta» en el aviso.
    pub(super) carpeta_aviso: Option<PathBuf>,
    /// Descarga en marcha y su trabajo.
    pub(super) tarea: Option<Tarea>,
    pub(super) _trabajo: Option<Task<()>>,
    pub(super) foco: FocusHandle,
}

impl EventEmitter<EventoReproductor> for Reproductor {}

/// Lo que necesita el reproductor para empezar.
pub struct Arranque {
    pub tipo: Tipo,
    pub anio: i32,
    pub diapositivas: Vec<Diapositiva>,
    pub segundos: i64,
    pub musica: Option<String>,
    pub vista_previa: Option<String>,
    pub indice: usize,
}

impl Reproductor {
    pub fn new(a: Arranque, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        let mut r = Reproductor {
            tipo: a.tipo,
            anio: a.anio,
            duraciones: duraciones(&a.diapositivas, a.segundos),
            indice: a.indice.min(a.diapositivas.len().saturating_sub(1)),
            diapositivas: a.diapositivas,
            avance: 0.0,
            desde: Some(Instant::now()),
            terminado: false,
            musica: Musica::nueva(),
            valor_musica: a.musica,
            musica_activa: true,
            hay_musica: false,
            vista_previa: a.vista_previa,
            menu_musica: false,
            aviso: None,
            carpeta_aviso: None,
            tarea: None,
            _trabajo: None,
            foco,
        };
        r.iniciar_musica();
        r
    }

    fn iniciar_musica(&mut self) {
        let ruta = ruta_de(&musica(self.valor_musica.as_deref(), self.tipo));
        self.hay_musica = ruta.is_some();
        match ruta {
            Some(r) => {
                self.musica.sonar(r);
                if !self.musica_activa || self.desde.is_none() {
                    self.musica.pausar();
                }
            }
            None => self.musica.parar(),
        }
    }

    /// Avance de la diapositiva actual (0 → 1).
    pub fn t(&self) -> f32 {
        let corriendo = self.desde.map_or(0.0, |d| d.elapsed().as_secs_f32() / self.duraciones[self.indice].max(0.1));
        (self.avance + corriendo).min(1.0)
    }

    pub fn pausado(&self) -> bool {
        self.desde.is_none()
    }

    /// Pasa sola a la siguiente al acabar; devuelve si sigue animándose.
    pub(super) fn avanzar_solo(&mut self, cx: &mut Context<Self>) -> bool {
        if self.pausado() || self.terminado {
            return false;
        }
        if self.t() >= 1.0 {
            if self.indice + 1 >= self.diapositivas.len() {
                self.avance = 1.0;
                self.desde = None;
                self.terminado = true;
                cx.notify();
                return false;
            }
            self.ir(self.indice + 1, cx);
        }
        true
    }

    pub(super) fn ir(&mut self, nuevo: usize, cx: &mut Context<Self>) {
        if self.tarea.is_some() {
            return;
        }
        if nuevo >= self.diapositivas.len() {
            self.terminado = true;
            self.avance = 1.0;
            self.desde = None;
        } else {
            let seguia = !self.pausado() || self.terminado;
            self.indice = nuevo;
            self.terminado = false;
            self.avance = 0.0;
            self.desde = seguia.then(Instant::now);
        }
        cx.notify();
    }

    pub(super) fn siguiente(&mut self, cx: &mut Context<Self>) {
        self.ir(self.indice + 1, cx);
    }

    pub(super) fn anterior(&mut self, cx: &mut Context<Self>) {
        if self.indice > 0 {
            self.ir(self.indice - 1, cx);
        }
    }

    pub(super) fn alternar_pausa(&mut self, cx: &mut Context<Self>) {
        if self.terminado {
            self.ir(0, cx);
            self.reanudar();
            return;
        }
        if self.pausado() {
            self.reanudar();
        } else {
            self.avance = self.t();
            self.desde = None;
            self.musica.pausar();
        }
        cx.notify();
    }

    /// Para el reloj y la música (para una descarga); devuelve si ya estaba en pausa.
    pub(super) fn detener(&mut self) -> bool {
        let estaba = self.pausado();
        if !estaba {
            self.avance = self.t();
            self.desde = None;
        }
        self.musica.pausar();
        estaba
    }

    pub(super) fn reanudar(&mut self) {
        self.desde = Some(Instant::now());
        if self.musica_activa {
            self.musica.seguir();
        }
    }

    pub(super) fn alternar_musica(&mut self, cx: &mut Context<Self>) {
        self.musica_activa = !self.musica_activa;
        if self.musica_activa && !self.pausado() {
            self.musica.seguir();
        } else {
            self.musica.pausar();
        }
        cx.notify();
    }

    /// Cambia de pista al momento y la guarda en los ajustes.
    pub(super) fn elegir_musica(&mut self, valor: String, cx: &mut Context<Self>) {
        self.musica_activa = valor != "ninguna";
        self.valor_musica = Some(valor.clone());
        self.menu_musica = false;
        self.iniciar_musica();
        cx.emit(EventoReproductor::Musica(valor));
        cx.notify();
    }

    /// Pista marcada en el menú: una del catálogo, «propia» o «ninguna».
    pub(super) fn pista_actual(&self) -> String {
        let valor = self.valor_musica.as_deref().map(str::trim).unwrap_or_default();
        match pista(Some(valor)) {
            Some(p) => p.id.to_owned(),
            None if valor.is_empty() => self.tipo.pista().to_owned(),
            None if valor.eq_ignore_ascii_case("ninguna") => "ninguna".to_owned(),
            None => "propia".to_owned(),
        }
    }

    pub(super) fn tecla(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.tarea.is_some() {
            return;
        }
        match e.keystroke.key.as_str() {
            "space" => self.alternar_pausa(cx),
            "right" => self.siguiente(cx),
            "left" => self.anterior(cx),
            "m" => self.alternar_musica(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    pub(super) fn cerrar(&mut self, cx: &mut Context<Self>) {
        self.musica.parar();
        cx.emit(EventoReproductor::Cerrar);
    }

    pub(super) fn avisar(&mut self, texto: &str, cx: &mut Context<Self>) {
        self.carpeta_aviso = None;
        self.aviso = Some(texto.to_owned());
        cx.notify();
    }
}

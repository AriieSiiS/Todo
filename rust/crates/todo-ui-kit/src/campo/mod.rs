//! Campo de texto (`TextField` de Flutter) con el espaciado entre letras
//! que GPUI no tiene.
//!
//! - `edicion`: límites de letra y palabra, sin GPUI.
//! - `forma`: líneas y posiciones de las letras.
//! - `acciones`: teclas y ratón.
//! - `entrada`: conexión con el sistema (acentos, IME, pegar).
//! - `elemento`: dibuja texto, selección y cursor.
//!
//! El borde y el relleno los pone quien lo usa: aquí solo va el texto.

mod acciones;
mod edicion;
mod elemento;
mod entrada;
mod forma;

use std::ops::Range;
use std::time::Duration;

use gpui_kit::{
    div, prelude::*, App, Bounds, Context, CursorStyle, EventEmitter, FocusHandle, Focusable, MouseButton, Pixels, Rgba, SharedString, Task, Window,
};

use crate::tema::con_alfa;
use crate::{fuentes, Tema};

pub use acciones::registrar_teclas;
use elemento::ElementoCampo;
use forma::Forma;

/// Aspecto del texto. Por defecto, `bodyLarge` de Material 3 (lo que usa
/// `TextField`): 16 px, altura 1,5 y 0,5 de espaciado.
#[derive(Clone, Copy, Debug)]
pub struct Estilo {
    pub familia: &'static str,
    pub tam: f32,
    pub alto: f32,
    pub espaciado: f32,
    pub peso: u16,
    pub color: Rgba,
    pub pista: Rgba,
    pub cursor: Rgba,
    pub seleccion: Rgba,
}

impl Estilo {
    pub fn campo(tema: &Tema) -> Self {
        Self {
            familia: fuentes::SANS,
            tam: 16.0,
            alto: 1.5,
            espaciado: 0.5,
            peso: 400,
            color: tema.m3_sobre_menu,
            pista: tema.m3_variante,
            cursor: tema.m3_primario,
            seleccion: con_alfa(tema.m3_primario, 0.4),
        }
    }
}

/// Lo que avisa el campo a quien lo usa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventoCampo {
    Cambio,
    /// Intro en un campo de una línea.
    Enviar,
}

/// Estado guardado para deshacer.
#[derive(Clone, Debug)]
struct Instantanea {
    texto: String,
    seleccion: Range<usize>,
}

pub struct Campo {
    foco: FocusHandle,
    texto: String,
    seleccion: Range<usize>,
    invertida: bool,
    marcado: Option<Range<usize>>,
    pista: SharedString,
    /// `labelText`: vacío y sin foco se ve dentro, en lugar de la pista.
    etiqueta: SharedString,
    estilo: Estilo,
    min_lineas: usize,
    /// `None`: crece sin límite; `Some(1)`: una línea que no se corta.
    max_lineas: Option<usize>,
    forma: Option<Forma>,
    limites: Option<Bounds<Pixels>>,
    desplazamiento: (f32, f32),
    seleccionando: bool,
    deshacer: Vec<Instantanea>,
    rehacer: Vec<Instantanea>,
    cursor_visible: bool,
    parpadeo: Option<Task<()>>,
}

impl EventEmitter<EventoCampo> for Campo {}

impl Focusable for Campo {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.foco.clone()
    }
}

impl Campo {
    pub fn new(texto: impl Into<String>, estilo: Estilo, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let foco = cx.focus_handle();
        cx.on_focus(&foco, window, |c, _, cx| {
            c.reiniciar_parpadeo(cx);
            cx.notify();
        })
        .detach();
        cx.on_blur(&foco, window, |c, _, cx| {
            c.parpadeo = None;
            c.seleccionando = false;
            cx.notify();
        })
        .detach();
        let texto = texto.into();
        let fin = texto.len();
        Self {
            foco,
            texto,
            seleccion: fin..fin,
            invertida: false,
            marcado: None,
            pista: SharedString::default(),
            etiqueta: SharedString::default(),
            estilo,
            min_lineas: 1,
            max_lineas: Some(1),
            forma: None,
            limites: None,
            desplazamiento: (0.0, 0.0),
            seleccionando: false,
            deshacer: Vec::new(),
            rehacer: Vec::new(),
            cursor_visible: true,
            parpadeo: None,
        }
    }

    pub fn pista(mut self, pista: impl Into<SharedString>) -> Self {
        self.pista = pista.into();
        self
    }

    /// Etiqueta de `InputDecoration`; quien dibuja el marco la sube al borde
    /// con `etiqueta_arriba`.
    pub fn etiqueta(mut self, etiqueta: impl Into<SharedString>) -> Self {
        self.etiqueta = etiqueta.into();
        self
    }

    /// La etiqueta va sobre el borde si hay texto o foco (como en Flutter).
    pub fn etiqueta_arriba(&self, window: &Window) -> bool {
        !self.texto.is_empty() || self.enfocado(window)
    }

    pub fn texto_etiqueta(&self) -> &SharedString {
        &self.etiqueta
    }

    fn pista_visible(&self, window: &Window) -> &SharedString {
        if self.etiqueta.is_empty() || self.etiqueta_arriba(window) {
            &self.pista
        } else {
            &self.etiqueta
        }
    }

    /// `minLines` y `maxLines` de Flutter.
    pub fn lineas(mut self, min: usize, max: Option<usize>) -> Self {
        self.min_lineas = min.max(1);
        self.max_lineas = max;
        self
    }

    pub fn texto(&self) -> &str {
        &self.texto
    }

    pub fn poner_texto(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        self.texto = texto.into();
        let fin = self.texto.len();
        self.seleccion = fin..fin;
        self.marcado = None;
        cx.notify();
    }

    /// Elige todo el texto (como al enfocar un campo con `autofocus`).
    pub fn elegir_todo(&mut self, cx: &mut Context<Self>) {
        self.seleccion = 0..self.texto.len();
        self.invertida = false;
        cx.notify();
    }

    pub fn enfocado(&self, window: &Window) -> bool {
        self.foco.is_focused(window)
    }

    pub fn enfocar(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.foco, cx);
    }

    fn una_linea(&self) -> bool {
        self.max_lineas == Some(1)
    }

    fn cursor(&self) -> usize {
        if self.invertida {
            self.seleccion.start
        } else {
            self.seleccion.end
        }
    }

    /// El cursor se ve fijo al escribir y luego parpadea cada medio segundo.
    fn reiniciar_parpadeo(&mut self, cx: &mut Context<Self>) {
        self.cursor_visible = true;
        self.parpadeo = Some(cx.spawn(async move |campo, cx| loop {
            cx.background_executor().timer(Duration::from_millis(500)).await;
            let sigue = campo.update(cx, |c, cx| {
                c.cursor_visible = !c.cursor_visible;
                cx.notify();
            });
            if sigue.is_err() {
                break;
            }
        }));
    }
}

impl Render for Campo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let raiz = div()
            .id("campo")
            .key_context("Campo")
            .track_focus(&self.foco)
            .cursor(CursorStyle::IBeam)
            .w_full()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::raton_abajo))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::raton_arriba))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::raton_arriba))
            .on_mouse_move(cx.listener(Self::raton_mueve));
        acciones::con_acciones(raiz, cx).child(ElementoCampo::new(cx.entity()))
    }
}

//! Campo de texto (`TextField` de Flutter) con el espaciado entre letras
//! que GPUI no tiene.
//!
//! - `edicion`: límites de letra y palabra, sin GPUI.
//! - `forma`: líneas y posiciones de las letras.
//! - `acciones`: teclas y ratón.
//! - `entrada`: conexión con el sistema (acentos, IME, pegar).
//! - `elemento`: dibuja texto, selección y cursor.
//! - `marcas` y `formato`: negrita, cursiva… dentro del texto (notas).
//!
//! El borde y el relleno los pone quien lo usa: aquí solo va el texto.

mod acciones;
mod edicion;
mod elemento;
mod entrada;
mod forma;
mod formato;
pub mod marcas;

use std::ops::Range;
use std::time::Duration;

use gpui_kit::{
    div, prelude::*, App, Bounds, Context, CursorStyle, EventEmitter, FocusHandle, Focusable, MouseButton, Pixels, Rgba, SharedString, Task, Window,
};

use crate::tema::con_alfa;
use crate::{fuentes, Tema};

pub use acciones::{registrar_teclas, Abajo, Arriba, Intro};
use elemento::ElementoCampo;
use forma::Forma;
use marcas::{Formato, Tramo};

/// Aspecto del texto. Por defecto, `bodyLarge` de Material 3 (lo que usa
/// `TextField`): 16 px, altura 1,5 y 0,5 de espaciado.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// Peso de la negrita de los tramos.
    pub peso_negrita: u16,
    pub enlace: Rgba,
    pub codigo: Rgba,
    pub fondo_codigo: Rgba,
    /// Todo el texto tachado (tareas hechas de las notas).
    pub tachado: bool,
    /// Peso de la pista si no es el del texto (`hintStyle`).
    pub peso_pista: Option<u16>,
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
            peso_negrita: 700,
            // `Colors.lightBlue`, `Colors.red` y el fondo del código de
            // `appflowy_editor`.
            enlace: gpui_kit::rgba(0x03A9_F4FF),
            codigo: gpui_kit::rgba(0xF443_36FF),
            fondo_codigo: gpui_kit::rgba(0x00C3_FF62),
            tachado: false,
            peso_pista: None,
        }
    }

    /// Cómo se pinta la pista.
    pub fn de_pista(&self) -> Self {
        Self { color: self.pista, tachado: false, peso: self.peso_pista.unwrap_or(self.peso), ..*self }
    }
}

/// Lo que avisa el campo a quien lo usa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventoCampo {
    Cambio,
    /// Intro en un campo de una línea.
    Enviar,
    /// En modo bloque: Intro parte el bloque en el cursor.
    Dividir,
    /// En modo bloque: retroceso al principio o suprimir al final.
    UnirAnterior,
    UnirSiguiente,
    /// En modo bloque: el cursor quiere salir por ese borde.
    Salir(Borde),
    /// En modo bloque: se pega texto de varias líneas.
    PegarLineas(String),
    /// En modo bloque: se acaba de escribir «/».
    Barra,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Borde {
    Arriba,
    Abajo,
    Izquierda,
    Derecha,
}

/// Estado guardado para deshacer.
#[derive(Clone, Debug)]
struct Instantanea {
    texto: String,
    seleccion: Range<usize>,
    tramos: Vec<Tramo>,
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
    tramos: Vec<Tramo>,
    /// Formato elegido con el cursor quieto, para lo próximo que se escriba.
    pendiente: Option<Formato>,
    /// Bloque de un editor de notas: Intro, borrar en los bordes, flechas
    /// y pegar varias líneas se avisan en vez de hacerse aquí.
    bloque: bool,
    /// Sin el interlineado de arriba de la primera línea ni el de abajo de la
    /// última (`applyHeightToFirstAscent: false` de Flutter).
    recorte: bool,
    /// Lo que sube el texto por el recorte (se calcula al dibujar).
    ajuste_y: f32,
    /// Puntos en lugar de letras y sin copiar (`obscureText`).
    oculto: bool,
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
            tramos: Vec::new(),
            pendiente: None,
            bloque: false,
            recorte: false,
            ajuste_y: 0.0,
            oculto: false,
        }
    }

    /// Campo de un bloque de notas (crece sin límite y avisa en los bordes).
    pub fn en_bloque(mut self) -> Self {
        self.bloque = true;
        self.max_lineas = None;
        self
    }

    /// Para claves: se ven puntos y no se puede copiar.
    pub fn oculto(mut self) -> Self {
        self.oculto = true;
        self
    }

    pub fn recortado(mut self) -> Self {
        self.recorte = true;
        self
    }

    pub fn pista(mut self, pista: impl Into<SharedString>) -> Self {
        self.pista = pista.into();
        self
    }

    pub fn poner_pista(&mut self, pista: impl Into<SharedString>) {
        self.pista = pista.into();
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
        self.tramos.clear();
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

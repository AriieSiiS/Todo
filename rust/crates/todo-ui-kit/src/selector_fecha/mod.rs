//! Selector de fecha de Material 3 en horizontal (`showDatePicker` en español).
//!
//! - `mod`: estado, marco del diálogo, cabecera y botones.
//! - `calendario`: mes, cuadrícula de días y lista de años.
//! - `escribir`: modo de escribir la fecha (el lápiz de la cabecera).
//!
//! Medidas de la captura de Flutter: 496 × 346 (160 al escribir), cabecera
//! de 152 a la izquierda con «Seleccionar fecha» y la fecha, divisor, y a la
//! derecha el contenido y los botones abajo.

mod calendario;
mod escribir;

use chrono::{Datelike, NaiveDate};
use gpui_kit::{anchored, deferred, div, point, prelude::*, px, BoxShadow, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, Window};

use crate::campo::Campo;
use crate::tema::{argb, con_alfa, hsla};
use crate::texto::Texto;
use crate::{boton, iconos, Tema};

pub enum EventoFecha {
    Elegida(NaiveDate),
    Cerrar,
}

const ANCHO: f32 = 496.0;
const ALTO: f32 = 346.0;
/// `_inputLandscapeDialogSize`.
const ALTO_ESCRIBIR: f32 = 160.0;
const CABECERA: f32 = 152.0;
/// `Icons.calendar_today` (fuente de Flutter, sin variante redondeada).
const CALENDARIO: char = '\u{e122}';

const DIAS: [&str; 7] = ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"];
const MESES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];

pub struct SelectorFecha {
    foco: FocusHandle,
    elegida: NaiveDate,
    /// Primer día del mes que se ve.
    mes: NaiveDate,
    primera: NaiveDate,
    ultima: NaiveDate,
    hoy: NaiveDate,
    anos: bool,
    /// Campo del modo de escribir; `None` con el calendario.
    escribir: Option<Entity<Campo>>,
    error: Option<&'static str>,
    /// Tras un «Aceptar» con error, el error se revisa al escribir.
    validar_siempre: bool,
}

impl EventEmitter<EventoFecha> for SelectorFecha {}

fn primero_de_mes(dia: NaiveDate) -> NaiveDate {
    dia.with_day(1).unwrap_or(dia)
}

impl SelectorFecha {
    pub fn new(inicial: NaiveDate, primera: NaiveDate, ultima: NaiveDate, hoy: NaiveDate, cx: &mut Context<Self>) -> Self {
        Self {
            foco: cx.focus_handle(),
            elegida: inicial,
            mes: primero_de_mes(inicial),
            primera,
            ultima,
            hoy,
            anos: false,
            escribir: None,
            error: None,
            validar_siempre: false,
        }
    }

    fn titular(&self) -> String {
        let d = self.elegida;
        format!("{}, {} {}", DIAS[d.weekday().num_days_from_monday() as usize], d.day(), MESES[d.month0() as usize])
    }

    /// `_handleOk`: al escribir, una fecha no válida deja el diálogo abierto.
    fn aceptar(&mut self, cx: &mut Context<Self>) {
        if self.escribir.is_some() {
            self.error = self.validar(cx);
            if self.error.is_some() {
                self.validar_siempre = true;
                cx.notify();
                return;
            }
        }
        cx.emit(EventoFecha::Elegida(self.elegida));
    }
}

impl Render for SelectorFecha {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let (alto, cuerpo) = cuerpo(self, &tema, window, cx);
        let derecha = div().flex_1().flex().flex_col().child(cuerpo).child(botones(&tema, cx));
        let panel = div()
            .id("selector-fecha")
            .w(px(ANCHO))
            .h(px(alto))
            .flex()
            .bg(tema.m3_dialogo)
            .rounded(px(28.0))
            .shadow(sombra())
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(cabecera(self, &tema, cx))
            .child(div().w(px(1.0)).h_full().bg(tema.m3_divisor))
            .child(derecha);
        let barrera = div()
            .id("barrera-fecha")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    cx.emit(EventoFecha::Cerrar);
                }
            }))
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), 0.54))
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(((f32::from(ventana.height) - alto) / 2.0).round()))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(EventoFecha::Cerrar)))
            .child(panel);
        let barrera = barrera.child(escape(cx));
        deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(30)
    }
}

/// Alto del selector y su cuerpo: el calendario o el campo para escribir.
fn cuerpo(s: &SelectorFecha, tema: &Tema, window: &Window, cx: &mut Context<SelectorFecha>) -> (f32, Div) {
    match s.escribir.clone() {
        Some(campo) => (ALTO_ESCRIBIR, escribir::formulario(s, &campo, tema, window, cx)),
        None => (ALTO, calendario::cuerpo(s, tema, cx)),
    }
}

/// Esc cierra el selector antes que el diálogo de debajo, aunque el foco
/// siga en un campo de ese diálogo.
fn escape(cx: &mut Context<SelectorFecha>) -> impl IntoElement {
    let yo = cx.weak_entity();
    let cerrar: crate::dialogo::Accion = std::rc::Rc::new(move |_, cx| {
        let _ = yo.update(cx, |_, cx| cx.emit(EventoFecha::Cerrar));
    });
    crate::dialogo::escape_de(1000, cerrar)
}

/// «Cancelar» y «ACEPTAR», abajo a la derecha.
fn botones(tema: &Tema, cx: &mut Context<SelectorFecha>) -> Div {
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_end()
        .pr(px(8.0))
        .gap(px(8.0))
        .child(boton::texto("fecha-cancelar", "Cancelar", tema).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoFecha::Cerrar))))
        .child(boton::texto("fecha-aceptar", "ACEPTAR", tema).on_click(cx.listener(|s, _, _, cx| s.aceptar(cx))))
}

/// Cabecera: «Seleccionar fecha» cortado, la fecha y el botón de modo
/// (lápiz para escribir, calendario para volver).
fn cabecera(s: &SelectorFecha, tema: &Tema, cx: &mut Context<SelectorFecha>) -> Div {
    let tinta = tema.m3_variante;
    // Al escribir, la fecha va en `headlineSmall` (24) y en una línea.
    let (titular, arriba) = if s.escribir.is_some() {
        (Texto::new(s.titular(), tinta).tam(24.0).alto(32.0 / 24.0).espaciado(0.0).una_linea(), 52.0)
    } else {
        (Texto::new(s.titular(), tinta).tam(32.0).alto(1.25).espaciado(0.0).max_lineas(2), 50.0)
    };
    let modo = if s.escribir.is_some() {
        boton::de_icono("fecha-calendario", CALENDARIO, tinta).on_click(cx.listener(|s, _, window, cx| s.a_calendario(window, cx)))
    } else {
        boton::de_icono("fecha-escribir", iconos::EDIT_OUTLINED, tinta).on_click(cx.listener(|s, _, window, cx| s.a_escribir(window, cx)))
    };
    div()
        .relative()
        .w(px(CABECERA))
        .h_full()
        .flex_none()
        .child(div().absolute().top(px(16.0)).left(px(16.0)).w(px(CABECERA - 32.0)).child(Texto::boton("Seleccionar fecha", tinta).una_linea()))
        .child(div().absolute().top(px(arriba)).left(px(16.0)).w(px(CABECERA - 24.0)).child(titular))
        .child(div().absolute().left(px(8.0)).bottom(px(6.0)).child(modo))
}

/// Elevación 6.
fn sombra() -> Vec<BoxShadow> {
    vec![
        BoxShadow { color: hsla(argb(0x3300_0000)), offset: point(px(0.0), px(3.0)), blur_radius: px(5.0), spread_radius: px(-1.0), inset: false },
        BoxShadow { color: hsla(argb(0x2400_0000)), offset: point(px(0.0), px(6.0)), blur_radius: px(10.0), spread_radius: px(0.0), inset: false },
        BoxShadow { color: hsla(argb(0x1F00_0000)), offset: point(px(0.0), px(1.0)), blur_radius: px(18.0), spread_radius: px(0.0), inset: false },
    ]
}

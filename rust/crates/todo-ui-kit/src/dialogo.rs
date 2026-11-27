//! Diálogo de Material 3 (`AlertDialog` con `showDialog`).
//!
//! Medido en la captura de Flutter: ancho entre 280 y 560, radio 28,
//! márgenes de 24, título de 24 px, 16 hasta el texto y 24 hasta los botones.
//! Pulsar fuera lo cierra, como en Flutter.

use std::rc::Rc;

use gpui_kit::{anchored, deferred, div, point, prelude::*, px, AnyElement, App, MouseButton, SharedString, Window};

use crate::tema::{argb, con_alfa};
use crate::texto::Texto;
use crate::Tema;

pub type Accion = Rc<dyn Fn(&mut Window, &mut App)>;

/// Velo por defecto de `showDialog` (`Colors.black54`).
pub const VELO: f32 = 138.0 / 255.0;

#[derive(IntoElement)]
pub struct Dialogo {
    titulo: SharedString,
    contenido: AnyElement,
    acciones: Vec<AnyElement>,
    cerrar: Accion,
    /// Opacidad del velo negro de detrás.
    velo: f32,
    /// Ancho máximo del panel (560) o ninguno si el contenido manda.
    ancho_maximo: Option<f32>,
    prioridad: usize,
}

impl Dialogo {
    pub fn new(titulo: impl Into<SharedString>, contenido: impl IntoElement, cerrar: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            titulo: titulo.into(),
            contenido: contenido.into_any_element(),
            acciones: Vec::new(),
            cerrar: Rc::new(cerrar),
            velo: VELO,
            ancho_maximo: Some(560.0),
            prioridad: 10,
        }
    }

    /// `barrierColor` propio (p. ej. negro al 28 % al borrar una categoría).
    pub fn velo(mut self, velo: f32) -> Self {
        self.velo = velo;
        self
    }

    /// Sin el máximo de 560: el contenido fija el ancho (p. ej. «Elegir icono»).
    pub fn sin_ancho_maximo(mut self) -> Self {
        self.ancho_maximo = None;
        self
    }

    /// Para abrirlo encima de otro diálogo.
    pub fn prioridad(mut self, prioridad: usize) -> Self {
        self.prioridad = prioridad;
        self
    }

    pub fn accion(mut self, boton: impl IntoElement) -> Self {
        self.acciones.push(boton.into_any_element());
        self
    }
}

impl RenderOnce for Dialogo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let panel = div()
            .id("dialogo")
            .min_w(px(280.0))
            .when_some(self.ancho_maximo, |d, maximo| d.max_w(px(maximo)))
            .p(px(24.0))
            .bg(tema.m3_dialogo)
            .rounded(px(28.0))
            .occlude()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(Texto::new(self.titulo, tema.m3_sobre_menu).tam(24.0).alto(32.0 / 24.0).espaciado(0.0))
            .child(div().h(px(16.0)))
            .child(self.contenido)
            .child(div().h(px(24.0)))
            .child(div().flex().justify_end().gap(px(8.0)).children(self.acciones));
        let cerrar = self.cerrar.clone();
        let barrera = div()
            .id("barrera-dialogo")
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), self.velo))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, move |_, w, cx| cerrar(w, cx))
            .child(panel);
        deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(self.prioridad)
    }
}

/// Texto del cuerpo de un diálogo.
pub fn texto(contenido: impl Into<SharedString>, tema: &Tema) -> Texto {
    Texto::cuerpo(contenido, tema.texto_fuerte)
}

/// `Dialog` de Material sin título ni botones: el que lo usa pone el panel
/// entero. Radio 28, fondo del diálogo, centrado con márgenes de 40 y 24.
/// Pulsar fuera lo cierra.
pub fn libre(
    id: impl Into<SharedString>,
    (ancho, alto): (f32, f32),
    contenido: impl IntoElement,
    cerrar: Accion,
    prioridad: usize,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let tema = Tema::actual(cx);
    let ventana = window.viewport_size();
    let ancho = ancho.min(f32::from(ventana.width) - 80.0).max(0.0);
    let alto = alto.min(f32::from(ventana.height) - 48.0).max(0.0);
    let panel = div()
        .id(id.into())
        .w(px(ancho))
        .h(px(alto))
        .bg(tema.m3_dialogo)
        .rounded(px(28.0))
        .overflow_hidden()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(contenido);
    let barrera = div()
        .id("barrera-dialogo-libre")
        .w(ventana.width)
        .h(ventana.height)
        .bg(con_alfa(argb(0xFF00_0000), VELO))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(MouseButton::Left, move |_, w, cx| cerrar(w, cx))
        .child(panel);
    deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(prioridad).into_any_element()
}

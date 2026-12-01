//! Diálogo de Material 3 (`AlertDialog` con `showDialog`).
//!
//! Medido en la captura de Flutter: ancho entre 280 y 560, radio 28,
//! márgenes de 24, título de 24 px, 16 hasta el texto y 24 hasta los botones.
//! Pulsar fuera lo cierra, como en Flutter.

use std::rc::Rc;

use gpui_kit::{anchored, canvas, deferred, div, point, prelude::*, px, AnyElement, App, MouseButton, SharedString, Window};

use crate::tema::{argb, con_alfa};
use crate::texto::Texto;
use crate::Tema;

pub type Accion = Rc<dyn Fn(&mut Window, &mut App)>;

/// Velo por defecto de `showDialog` (`Colors.black54`).
pub const VELO: f32 = 138.0 / 255.0;

#[derive(IntoElement)]
pub struct Dialogo {
    titulo: SharedString,
    /// Icono de arriba (`AlertDialog.icon`): centrado, y el título también.
    icono: Option<char>,
    /// Lo que va a la derecha del título en la misma fila (p. ej. flechas).
    junto_al_titulo: Option<AnyElement>,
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
            icono: None,
            junto_al_titulo: None,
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

    /// Icono de 24 en el color primario encima del título, que se centra.
    pub fn icono(mut self, icono: char) -> Self {
        self.icono = Some(icono);
        self
    }

    /// Para abrirlo encima de otro diálogo.
    pub fn prioridad(mut self, prioridad: usize) -> Self {
        self.prioridad = prioridad;
        self
    }

    /// Título en una `Row` con `Expanded` y algo detrás (`title: Row(...)`).
    pub fn junto_al_titulo(mut self, elemento: impl IntoElement) -> Self {
        self.junto_al_titulo = Some(elemento.into_any_element());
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
            .when_some(self.icono, |d, icono| {
                d.child(div().flex().justify_center().pb(px(16.0)).child(crate::icono::Icono::new(icono, tema.m3_primario).tam(24.0)))
            })
            .child(if self.icono.is_some() {
                div().flex().justify_center().child(titulo(self.titulo, None, &tema)).into_any_element()
            } else {
                titulo(self.titulo, self.junto_al_titulo, &tema)
            })
            .child(div().h(px(16.0)))
            .child(self.contenido)
            .child(div().h(px(24.0)))
            .child(div().flex().justify_end().gap(px(8.0)).children(self.acciones));
        let cerrar = self.cerrar.clone();
        registrar_escape(self.prioridad, self.cerrar.clone(), cx);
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

/// Diálogos dibujados en este fotograma, para que Esc cierre el de encima
/// como en Flutter. La raíz lo vacía al empezar a dibujar y cada diálogo se
/// apunta al dibujarse; la raíz recibe Esc aunque el foco esté en un campo.
#[derive(Default)]
pub struct Escapes(Vec<(usize, Accion)>);

impl gpui_kit::Global for Escapes {}

/// Lo llama la raíz antes de dibujar las pantallas.
pub fn olvidar_escapes(cx: &mut App) {
    cx.set_global(Escapes::default());
}

pub(crate) fn registrar_escape(prioridad: usize, cerrar: Accion, cx: &mut App) {
    cx.default_global::<Escapes>().0.push((prioridad, cerrar));
}

/// Elemento vacío que hace que Esc llame a `cerrar` mientras se dibuje
/// (para capas propias que no son un diálogo).
pub fn escape_de(prioridad: usize, cerrar: Accion) -> impl IntoElement {
    canvas(move |_, _, cx| registrar_escape(prioridad, cerrar, cx), |_, _, _, _| {}).absolute().size_0()
}

/// Cierra el diálogo de más prioridad (el último si empatan). `false` si
/// no había ninguno.
pub fn escape(window: &mut Window, cx: &mut App) -> bool {
    let encima = cx.try_global::<Escapes>().and_then(|e| e.0.iter().rev().max_by_key(|(p, _)| *p).map(|(_, a)| a.clone()));
    match encima {
        Some(cerrar) => {
            cerrar(window, cx);
            true
        }
        None => false,
    }
}

/// El título solo, o en una fila con lo que vaya detrás.
fn titulo(texto: SharedString, detras: Option<AnyElement>, tema: &Tema) -> AnyElement {
    let texto = Texto::new(texto, tema.m3_sobre_menu).tam(24.0).alto(32.0 / 24.0).espaciado(0.0);
    match detras {
        None => texto.into_any_element(),
        Some(detras) => div().flex().items_center().child(div().flex_1().min_w_0().child(texto)).child(detras).into_any_element(),
    }
}

/// Texto del cuerpo de un diálogo.
pub fn texto(contenido: impl Into<SharedString>, tema: &Tema) -> Texto {
    Texto::cuerpo(contenido, tema.texto_fuerte)
}

/// Ancho, alto y radio de un diálogo libre; de `(ancho, alto)` sale el
/// radio 28 de Material.
#[derive(Clone, Copy, Debug)]
pub struct Hueco {
    pub ancho: f32,
    pub alto: f32,
    pub radio: f32,
    /// Margen mínimo con la ventana a cada lado (horizontal, vertical).
    pub margen: (f32, f32),
}

impl Hueco {
    /// Con otro margen que el de Material (40 y 24), como `insetPadding`.
    pub fn con_margen(ancho: f32, alto: f32, radio: f32, margen: (f32, f32)) -> Self {
        Self { ancho, alto, radio, margen }
    }
}

impl From<(f32, f32)> for Hueco {
    fn from((ancho, alto): (f32, f32)) -> Self {
        Self { ancho, alto, radio: 28.0, margen: (40.0, 24.0) }
    }
}

impl From<(f32, f32, f32)> for Hueco {
    fn from((ancho, alto, radio): (f32, f32, f32)) -> Self {
        Self { ancho, alto, radio, margen: (40.0, 24.0) }
    }
}

/// `Dialog` de Material sin título ni botones: el que lo usa pone el panel
/// entero. Radio 28 (u otro), fondo del diálogo, centrado con márgenes de 40
/// y 24. Pulsar fuera lo cierra (con `cerrar`, que se dibuja con su
/// `prioridad`).
pub fn libre(id: impl Into<SharedString>, hueco: impl Into<Hueco>, contenido: impl IntoElement, (cerrar, prioridad): (Accion, usize)) -> Libre {
    Libre { id: id.into(), hueco: hueco.into(), contenido: contenido.into_any_element(), cerrar, prioridad }
}

/// Diálogo libre listo para dibujar (ver [`libre`]).
pub struct Libre {
    id: SharedString,
    hueco: Hueco,
    contenido: AnyElement,
    cerrar: Accion,
    prioridad: usize,
}

impl Libre {
    pub fn dibujar(self, window: &Window, cx: &App) -> AnyElement {
        let Self { id, hueco, contenido, cerrar, prioridad } = self;
        let tema = Tema::actual(cx);
        let para_escape = cerrar.clone();
        let apuntar = canvas(move |_, _, cx| registrar_escape(prioridad, para_escape, cx), |_, _, _, _| {}).absolute().size_0();
        let ventana = window.viewport_size();
        let Hueco { ancho, alto, radio, margen } = hueco;
        let ancho = ancho.min(f32::from(ventana.width) - 2.0 * margen.0).max(0.0);
        let alto = alto.min(f32::from(ventana.height) - 2.0 * margen.1).max(0.0);
        let panel = div()
            .id(id)
            .w(px(ancho))
            .h(px(alto))
            .bg(tema.m3_dialogo)
            .rounded(px(radio))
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
            .child(apuntar)
            .child(panel);
        deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(prioridad).into_any_element()
    }
}

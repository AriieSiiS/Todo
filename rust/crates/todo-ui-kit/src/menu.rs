//! Menú emergente de Material 3 (`PopupMenuButton` y `showMenu`).
//!
//! Medidas de las capturas de Flutter: 224 px de ancho (múltiplos de 56),
//! 8 px arriba y abajo, filas de 48, texto `labelLarge` a 12 px del borde.
//! Debajo va una capa transparente que, como la barrera de Flutter, cierra
//! el menú al pulsar fuera sin que el clic llegue a lo de detrás.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{
    anchored, canvas, deferred, div, point, prelude::*, px, Anchor, App, Bounds, BoxShadow, MouseButton, Pixels, Point, SharedString, Size, TextRun, Window,
};

use crate::icono::Icono;
use crate::iconos;
use crate::tema::{argb, hsla};
use crate::texto::Texto;
use crate::{fuentes, Tema};

pub type Accion = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct Opcion {
    texto: SharedString,
    /// `Some` en las opciones con marca (`CheckedPopupMenuItem`).
    marcada: Option<bool>,
    separador_antes: bool,
    /// Icono delante del texto (una `Row` con icono, 10 px y el texto).
    icono: Option<char>,
    /// Tamaño propio del texto (p. ej. 24 para los emojis).
    tam: Option<f32>,
    accion: Accion,
}

impl Opcion {
    pub fn new(texto: impl Into<SharedString>, accion: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { texto: texto.into(), marcada: None, separador_antes: false, icono: None, tam: None, accion: Rc::new(accion) }
    }

    pub fn marcada(mut self, marcada: bool) -> Self {
        self.marcada = Some(marcada);
        self
    }

    pub fn con_icono(mut self, icono: char) -> Self {
        self.icono = Some(icono);
        self
    }

    /// Texto de otro tamaño (`Text(emoji, style: TextStyle(fontSize: 24))`).
    pub fn tam(mut self, tam: f32) -> Self {
        self.tam = Some(tam);
        self
    }

    pub fn con_separador(mut self) -> Self {
        self.separador_antes = true;
        self
    }
}

/// Dónde se abre un menú.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ancla {
    /// Colgado del botón que lo abre (`PopupMenuButton`).
    Boton(Bounds<Pixels>),
    /// Botón derecho: esquina superior izquierda en el ratón (`showMenu`).
    Raton(Point<Pixels>),
}

/// Recuerda dónde se dibujó un botón para colgar de él su menú.
///
/// Los menús se dibujan en la raíz de la pantalla: dentro de una lista con
/// desplazamiento GPUI no les hace llegar los clics.
#[derive(Clone, Default)]
pub struct Medida(Rc<Cell<Bounds<Pixels>>>);

impl Medida {
    /// Capa invisible que se pone como hija del contenedor (relativo) del botón.
    pub fn capa(&self) -> impl IntoElement {
        let celda = self.0.clone();
        canvas(move |limites, _, _| celda.set(limites), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
    }

    /// Como `capa`, pero si cambia el tamaño se vuelve a dibujar la ventana,
    /// para repartir el sitio según el ancho real (`LayoutBuilder`).
    pub fn capa_viva(&self) -> impl IntoElement {
        let celda = self.0.clone();
        let medir = move |limites: Bounds<Pixels>, window: &mut Window, _: &mut App| {
            if celda.get().size != limites.size {
                // `refresh` no hace nada mientras se dibuja: se pide al acabar.
                window.on_next_frame(|window, _| window.refresh());
            }
            celda.set(limites);
        };
        canvas(medir, |_, _, _, _| {}).absolute().top_0().left_0().size_full()
    }

    pub fn ancla(&self) -> Ancla {
        Ancla::Boton(self.0.get())
    }

    pub fn limites(&self) -> Bounds<Pixels> {
        self.0.get()
    }
}

#[derive(IntoElement)]
pub struct Menu {
    opciones: Vec<Opcion>,
    cerrar: Accion,
    ancla: Ancla,
    /// Distancia del borde superior del botón al del menú.
    desplazamiento: f32,
    /// Capa de dibujo: por encima de la de un diálogo si cuelga de él.
    capa: usize,
}

impl Menu {
    pub fn new(opciones: Vec<Opcion>, ancla: Ancla, cerrar: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { opciones, cerrar: Rc::new(cerrar), ancla, desplazamiento: 0.0, capa: 0 }
    }

    /// Para un menú que se abre dentro de un diálogo de esa prioridad.
    pub fn sobre(mut self, prioridad: usize) -> Self {
        self.capa = prioridad;
        self
    }

    /// `offset` de Flutter, menos lo que haga falta para que la opción
    /// elegida quede a la altura del botón (`initialValue`).
    pub fn desplazado(mut self, desplazamiento: f32, elegida: Option<usize>) -> Self {
        let filas_antes: f32 = self.opciones.iter().take(elegida.unwrap_or(0)).map(alto_opcion).sum();
        self.desplazamiento = desplazamiento - filas_antes;
        self
    }

    /// Punto y esquina del panel: alineado a la derecha del botón si este
    /// está en la mitad derecha de la ventana, como hace Flutter.
    fn colocacion(&self, ventana: Size<Pixels>) -> (Point<Pixels>, Anchor) {
        match self.ancla {
            Ancla::Raton(punto) => (punto, Anchor::TopLeft),
            Ancla::Boton(b) => {
                let y = b.top() + px(self.desplazamiento);
                if b.center().x > ventana.width / 2.0 {
                    (point(b.right(), y), Anchor::TopRight)
                } else {
                    (point(b.left(), y), Anchor::TopLeft)
                }
            }
        }
    }
}

fn alto_opcion(o: &Opcion) -> f32 {
    if o.separador_antes {
        64.0
    } else {
        48.0
    }
}

/// Ancho del menú: el texto más largo más márgenes, en pasos de 56 (112–280).
fn ancho(opciones: &[Opcion], window: &Window) -> f32 {
    let mut fuente = fuentes::fuente(fuentes::SANS);
    fuente.weight = gpui_kit::FontWeight(500.0);
    let sistema = window.text_system();
    let mayor = opciones
        .iter()
        .map(|o| {
            let corrida =
                TextRun { len: o.texto.len(), font: fuente.clone(), color: gpui_kit::black(), background_color: None, underline: None, strikethrough: None };
            let linea = sistema.layout_line(o.texto.as_ref(), px(14.0), &[corrida], None);
            let marca = if o.marcada.is_some() {
                36.0
            } else if o.icono.is_some() {
                34.0
            } else {
                0.0
            };
            f32::from(linea.width) + 0.1 * o.texto.chars().count() as f32 + marca + 24.0
        })
        .fold(0.0, f32::max);
    ((mayor / 56.0).ceil() * 56.0).clamp(112.0, 280.0)
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ancho = ancho(&self.opciones, window);
        let ventana = window.viewport_size();
        let (posicion, esquina) = self.colocacion(ventana);
        let cerrar = self.cerrar.clone();
        crate::dialogo::registrar_escape(self.capa + 2, self.cerrar.clone(), cx);
        let barrera = div()
            .id("barrera-menu")
            .w(ventana.width)
            .h(ventana.height)
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, w, cx| cerrar(w, cx))
            .on_mouse_down(MouseButton::Right, {
                let cerrar = self.cerrar.clone();
                move |_, w, cx| cerrar(w, cx)
            });
        let cerrar = self.cerrar.clone();
        let filas = self.opciones.into_iter().enumerate().map(|(n, o)| fila(n, o, cerrar.clone(), &tema));
        let panel = div().id("menu").w(px(ancho)).py(px(8.0)).flex().flex_col().bg(tema.m3_menu).rounded(px(4.0)).occlude().shadow(sombra()).children(filas);
        let barrera = deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(self.capa + 1);
        let panel = anchored().anchor(esquina).position(posicion).snap_to_window_with_margin(px(8.0)).child(panel);
        div().absolute().child(barrera).child(deferred(panel).with_priority(self.capa + 2))
    }
}

fn fila(n: usize, o: Opcion, cerrar: Accion, tema: &Tema) -> impl IntoElement {
    let tinta = tema.m3_sobre_menu;
    let accion = o.accion.clone();
    let mut linea = div()
        .id(n)
        .h(px(48.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover({
            let velo = tema.velo_raton();
            move |s| s.bg(velo)
        })
        .on_click(move |_, w, cx| {
            cerrar(w, cx);
            accion(w, cx);
        });
    if let Some(marcada) = o.marcada {
        let icono = if marcada { Icono::new(iconos::CHECK, tinta).into_any_element() } else { div().size(px(24.0)).into_any_element() };
        linea = linea.child(icono).child(div().w(px(12.0)));
    }
    if let Some(icono) = o.icono {
        linea = linea.child(Icono::new(icono, tema.m3_variante)).child(div().w(px(10.0)));
    }
    let texto = Texto::boton(o.texto, tinta).una_linea();
    let linea = linea.child(match o.tam {
        Some(tam) => texto.tam(tam).alto(1.2),
        None => texto,
    });
    let separador = o.separador_antes.then(|| div().h(px(16.0)).flex().items_center().child(div().w_full().h(px(1.0)).bg(tema.m3_divisor)));
    div().flex().flex_col().children(separador).child(linea)
}

/// Elevación 3 de Material 3.
fn sombra() -> Vec<BoxShadow> {
    vec![
        BoxShadow { color: hsla(argb(0x4D00_0000)), offset: point(px(0.0), px(1.0)), blur_radius: px(3.0), spread_radius: px(0.0), inset: false },
        BoxShadow { color: hsla(argb(0x2600_0000)), offset: point(px(0.0), px(4.0)), blur_radius: px(8.0), spread_radius: px(3.0), inset: false },
    ]
}

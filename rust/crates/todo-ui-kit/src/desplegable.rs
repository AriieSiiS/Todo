//! Desplegable de formulario (`DropdownButtonFormField`).
//!
//! El campo es una caja de `marco` con la flecha `arrow_drop_down` (blanco
//! al 70 % en oscuro). El menú, medido en la captura de Flutter, sobresale
//! 16 px por la izquierda y 24 por la derecha, tiene 8 de relleno arriba y abajo y filas de 48, y
//! se coloca de forma que la opción elegida quede encima del campo.

use std::rc::Rc;

use gpui_kit::{
    anchored, deferred, div, point, prelude::*, px, AnyElement, App, Bounds, BoxShadow, MouseButton, Pixels, Rgba, SharedString,
    Window,
};

use crate::icono::Icono;
use crate::menu::Medida;
use crate::tema::{argb, con_alfa, hsla};
use crate::texto::Texto;
use crate::{marco, Tema};

/// `Icons.arrow_drop_down` (la fuente de Flutter, sin variante redondeada).
const FLECHA: char = '\u{e098}';

pub type AlElegir = Rc<dyn Fn(usize, &mut Window, &mut App)>;
pub type Cerrar = Rc<dyn Fn(&mut Window, &mut App)>;

/// Una opción: icono de color opcional (proyectos) y texto.
#[derive(Clone)]
pub struct Opcion {
    pub icono: Option<(char, Rgba)>,
    pub texto: SharedString,
    /// `titleMedium` (17, peso 700): el estilo por defecto de Flutter cuando
    /// el desplegable no pone el suyo.
    pub fuerte: bool,
}

impl Opcion {
    pub fn texto(texto: impl Into<SharedString>) -> Self {
        Self { icono: None, texto: texto.into(), fuerte: false }
    }

    pub fn con_icono(icono: char, color: Rgba, texto: impl Into<SharedString>) -> Self {
        Self { icono: Some((icono, color)), texto: texto.into(), fuerte: false }
    }

    pub fn fuerte(mut self) -> Self {
        self.fuerte = true;
        self
    }

    /// Texto del campo y de las filas: `bodyMedium` de 15 en `ink`.
    fn dibujar(&self, tema: &Tema) -> AnyElement {
        let texto = if self.fuerte { Texto::titulo_medio(self.texto.clone(), tema.texto_fuerte) } else { Texto::cuerpo(self.texto.clone(), tema.texto_fuerte) };
        let texto = texto.una_linea();
        match self.icono {
            Some((c, color)) => div()
                .flex()
                .items_center()
                .child(Icono::new(c, color).tam(16.0))
                .child(div().w(px(8.0)))
                .child(texto)
                .into_any_element(),
            None => texto.into_any_element(),
        }
    }
}

fn flecha(tema: &Tema) -> AnyElement {
    let color = if tema.oscuro { con_alfa(argb(0xFFFF_FFFF), 0.7) } else { argb(0xFF61_6161) };
    Icono::new(FLECHA, color).into_any_element()
}

/// El campo cerrado. `medida` guarda dónde está para abrir el menú encima.
pub fn campo(
    id: impl Into<SharedString>,
    opcion: &Opcion,
    icono: Option<char>,
    medida: &Medida,
    tema: &Tema,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let contenido = opcion.dibujar(tema);
    div()
        .id(gpui_kit::ElementId::Name(id.into()))
        .relative()
        .w_full()
        .cursor_pointer()
        .child(marco::campo(tema, false, icono, contenido, Some(flecha(tema))))
        .child(medida.capa())
}

#[derive(IntoElement)]
pub struct Menu {
    opciones: Vec<Opcion>,
    elegida: usize,
    campo: Bounds<Pixels>,
    al_elegir: AlElegir,
    cerrar: Cerrar,
    prioridad: usize,
}

impl Menu {
    pub fn new(opciones: Vec<Opcion>, elegida: usize, campo: Bounds<Pixels>, al_elegir: AlElegir, cerrar: Cerrar) -> Self {
        Self { opciones, elegida, campo, al_elegir, cerrar, prioridad: 20 }
    }

    /// Para abrirlo desde algo que ya está por encima del editor (un diálogo).
    pub fn prioridad(mut self, prioridad: usize) -> Self {
        self.prioridad = prioridad;
        self
    }
}

const FILA: f32 = 48.0;

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let cerrar = self.cerrar.clone();
        let barrera = div()
            .id("barrera-desplegable")
            .w(ventana.width)
            .h(ventana.height)
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, w, cx| cerrar(w, cx));
        let elegido = con_alfa(if tema.oscuro { argb(0xFFFF_FFFF) } else { argb(0xFF00_0000) }, 0.12);
        let filas = self.opciones.iter().enumerate().map(|(n, o)| {
            let al_elegir = self.al_elegir.clone();
            let cerrar = self.cerrar.clone();
            div()
                .id(n)
                .h(px(FILA))
                .flex_none()
                .px(px(16.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .when(n == self.elegida, |d| d.bg(elegido))
                .hover({
                    let velo = tema.velo_raton();
                    move |s| s.bg(velo)
                })
                .on_click(move |_, w, cx| {
                    cerrar(w, cx);
                    al_elegir(n, w, cx);
                })
                .child(o.dibujar(&tema))
        });
        let alto_max = f32::from(ventana.height) - 2.0 * FILA;
        let y = self.campo.top() - px(8.0 + FILA * self.elegida as f32);
        let panel = div()
            .id("menu-desplegable")
            .w(self.campo.size.width + px(40.0))
            .max_h(px(alto_max))
            .overflow_y_scroll()
            .py(px(8.0))
            .flex()
            .flex_col()
            .bg(tema.panel)
            .rounded(px(4.0))
            .occlude()
            .shadow(sombra())
            .children(filas);
        let barrera = deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(self.prioridad);
        let panel = anchored().position(point(self.campo.left() - px(16.0), y)).snap_to_window_with_margin(px(8.0)).child(panel);
        div().absolute().child(barrera).child(deferred(panel).with_priority(self.prioridad + 1))
    }
}

/// Elevación 8 de Material.
fn sombra() -> Vec<BoxShadow> {
    vec![
        BoxShadow { color: hsla(argb(0x3300_0000)), offset: point(px(0.0), px(5.0)), blur_radius: px(5.0), spread_radius: px(-3.0), inset: false },
        BoxShadow { color: hsla(argb(0x2400_0000)), offset: point(px(0.0), px(8.0)), blur_radius: px(10.0), spread_radius: px(1.0), inset: false },
        BoxShadow { color: hsla(argb(0x1F00_0000)), offset: point(px(0.0), px(3.0)), blur_radius: px(14.0), spread_radius: px(2.0), inset: false },
    ]
}

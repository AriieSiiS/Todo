//! Pantalla Completadas (`completed_page.dart`).
//!
//! - `resumen`: la cabecera y «Resumen de completadas» (cifras y anillo).
//! - `secciones`: Hoy, Esta semana y Más antiguas, de 10 en 10.
//! - `estadisticas`: «Estadísticas rápidas» y «¿Completaste algo por error?».
//! - `dialogos`: estadísticas, recuperar una tarea, resumen semanal y el
//!   menú «⋮» de cada fila.
//! - `vista`: los datos de la pantalla, copiados del espacio.

mod dialogos;
mod estadisticas;
mod resumen;
mod secciones;
mod vista;

use std::cell::RefCell;
use std::collections::HashMap;

use gpui_kit::{div, prelude::*, px, BoxShadow, Context, Div, Entity, Window};
use todo_aplicacion::Espacio;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa, hsla};
use todo_ui_kit::Tema;

use crate::datos::Datos;
use vista::Vista;

/// Ancho a partir del cual hay columna lateral (`maxWidth >= 1200`).
const ANCHO_DOS_COLUMNAS: f32 = 1200.0;
/// Barra lateral y márgenes de la página en 1080p (con el relleno de 24).
const FUERA_DEL_CONTENIDO: f32 = 318.0;
const HUECO: f32 = 18.0;

/// Diálogo abierto.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Dialogo {
    Estadisticas,
    Recuperar,
    /// Semanas hacia atrás y si se acaba de copiar el texto.
    Resumen {
        semanas_atras: i64,
        copiado: bool,
    },
}

pub struct PantallaCompletadas {
    datos: Entity<Datos>,
    /// Página visible de cada sección.
    paginas: [usize; 3],
    dialogo: Option<Dialogo>,
    /// Fila con el menú «⋮» abierto y dónde está cada botón.
    menu: Option<String>,
    botones: RefCell<HashMap<String, Medida>>,
}

impl PantallaCompletadas {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, paginas: [0; 3], dialogo: None, menu: None, botones: RefCell::new(HashMap::new()) }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// `reopenTask`: vuelve a la lista de pendientes.
    fn reabrir(&mut self, id: String, cx: &mut Context<Self>) {
        self.menu = None;
        self.cambiar(cx, |e| e.reabrir(&id));
    }

    fn abrir(&mut self, dialogo: Dialogo, cx: &mut Context<Self>) {
        self.dialogo = Some(dialogo);
        cx.notify();
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        self.dialogo = None;
        self.menu = None;
        cx.notify();
    }
}

/// `_CompletedCard`: panel de radio 18 con borde al 82 % y, si va elevado,
/// una sombra suave. El borde no ocupa sitio (`DecoratedBox`).
fn tarjeta(tema: &Tema, elevada: bool) -> Div {
    div()
        .relative()
        .bg(tema.panel)
        .rounded(px(18.0))
        .when(elevada, |d| {
            d.shadow(vec![BoxShadow {
                color: hsla(argb(0x0C00_0000)),
                offset: gpui_kit::point(px(0.0), px(8.0)),
                blur_radius: px(16.0),
                spread_radius: px(0.0),
                inset: false,
            }])
        })
        .child(borde_de_color(con_alfa(tema.borde_panel, 0.82), 18.0))
}

impl Render for PantallaCompletadas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ancho = f32::from(window.viewport_size().width) - FUERA_DEL_CONTENIDO;
        let v = vista::vista(&self.datos.read(cx).espacio);
        let cuerpo = if ancho >= ANCHO_DOS_COLUMNAS {
            let principal = (ancho - HUECO) * 0.75;
            let izquierda = div().id("completadas").w(px(principal)).flex_none().h_full().overflow_y_scroll().child(self.principal(&v, principal, &tema, cx));
            let derecha = div().id("completadas-lateral").flex_1().min_w_0().h_full().overflow_y_scroll().child(estadisticas::columna(&v, &tema, cx));
            div().size_full().flex().child(izquierda).child(div().w(px(HUECO)).flex_none()).child(derecha)
        } else {
            let columna = self.principal(&v, ancho, &tema, cx).child(div().h(px(16.0))).child(estadisticas::columna(&v, &tema, cx));
            div().size_full().child(div().id("completadas").size_full().overflow_y_scroll().child(columna))
        };
        div().size_full().p(px(24.0)).child(cuerpo).children(dialogos::menu(self, cx)).children(dialogos::dialogo(self, &v, &tema, cx))
    }
}

impl PantallaCompletadas {
    /// Cabecera, resumen y las tres secciones.
    fn principal(&self, v: &Vista, ancho: f32, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let mut columna = div()
            .flex()
            .flex_col()
            .child(resumen::cabecera(tema, cx))
            .child(div().h(px(18.0)))
            .child(resumen::tarjeta(v, ancho, tema, cx))
            .child(div().h(px(16.0)));
        for seccion in 0..3 {
            columna = columna.child(secciones::tarjeta(self, v, seccion, tema, cx)).child(div().h(px(16.0)));
        }
        columna
    }
}

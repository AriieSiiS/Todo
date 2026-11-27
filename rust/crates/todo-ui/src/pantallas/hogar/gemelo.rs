//! Pestaña «Gemelo 3D» (`HomeTwinPage`): el visor web de la maqueta en un
//! WebView2 hijo de la ventana, servido desde `127.0.0.1` como en Flutter.
//!
//! El WebView es una ventana nativa encima de la app: se coloca cada vez que
//! se pinta la zona y se oculta mientras hay un diálogo abierto.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::{canvas, div, prelude::*, px, Bounds, Context, Div, Pixels, Window};
use todo_almacen::gemelo::{self, Servidor};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

use crate::pantallas::miniaturas::comun::girando;

enum Estado {
    Cargando,
    Error(String),
    /// Aún no hay habitaciones en la maqueta.
    Vacio,
    Listo,
}

pub struct Gemelo {
    estado: Estado,
    servidor: Option<Servidor>,
    contexto: Option<WebContext>,
    vista: Rc<RefCell<Option<WebView>>>,
    /// Zona que ocupaba el visor la última vez (para no recolocarlo de más).
    zona: Rc<Cell<Option<Bounds<Pixels>>>>,
    oculto: bool,
}

impl Gemelo {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut gemelo = Self { estado: Estado::Cargando, servidor: None, contexto: None, vista: Rc::default(), zona: Rc::default(), oculto: false };
        gemelo.cargar(cx);
        gemelo
    }

    /// `_load`: lee la maqueta, arranca el servidor y recarga el visor.
    fn cargar(&mut self, cx: &mut Context<Self>) {
        self.estado = match gemelo::habitaciones() {
            Err(e) => Estado::Error(e),
            Ok(salas) if salas.is_empty() => Estado::Vacio,
            Ok(_) => match self.servidor.as_ref().map_or_else(Servidor::iniciar, |_| Err(String::new())) {
                Ok(servidor) => {
                    self.servidor = Some(servidor);
                    Estado::Listo
                }
                Err(e) if e.is_empty() => Estado::Listo,
                Err(e) => Estado::Error(e),
            },
        };
        if let (Estado::Listo, Some(vista)) = (&self.estado, self.vista.borrow().as_ref()) {
            let revision = chrono::Utc::now().timestamp_micros();
            let _ = vista.load_url(&format!("{}&revision={revision}", self.direccion()));
        }
        if !matches!(self.estado, Estado::Listo) {
            self.vista.replace(None);
        }
        cx.notify();
    }

    fn direccion(&self) -> String {
        self.servidor.as_ref().map(|s| format!("{}?deselect=1", s.url())).unwrap_or_default()
    }

    /// Oculta el visor mientras hay un diálogo encima.
    pub fn ocultar(&mut self, oculto: bool) {
        if self.oculto != oculto {
            self.oculto = oculto;
            if let Some(v) = self.vista.borrow().as_ref() {
                let _ = v.set_visible(!oculto);
            }
        }
    }

    fn ver_casa(&self) {
        if let Some(v) = self.vista.borrow().as_ref() {
            let _ = v.evaluate_script("window.enfocarCasa()");
        }
    }

    /// Crea el WebView la primera vez que hay ventana y servidor.
    fn crear_vista(&mut self, window: &Window) {
        if self.vista.borrow().is_some() || self.servidor.is_none() {
            return;
        }
        let contexto = self.contexto.get_or_insert_with(|| WebContext::new(Some(gemelo::carpeta_navegador())));
        let direccion = self.servidor.as_ref().map(|s| format!("{}?deselect=1", s.url())).unwrap_or_default();
        let creada = WebViewBuilder::new_with_web_context(contexto)
            .with_url(direccion)
            .with_bounds(rectangulo(Bounds::default()))
            .with_visible(false)
            .with_initialization_script(PUENTE)
            .with_ipc_handler(|_| {})
            .build_as_child(window);
        match creada {
            Ok(vista) => {
                self.vista.replace(Some(vista));
                self.zona.set(None);
            }
            Err(e) => self.estado = Estado::Error(e.to_string()),
        }
    }
}

/// Lo mínimo de `flutter_inappwebview` para que el visor pueda llamar a la app.
const PUENTE: &str =
    "window.flutter_inappwebview={callHandler:(n,...a)=>{try{window.ipc.postMessage(JSON.stringify([n,...a]))}catch(e){}return Promise.resolve(null)}};";

fn rectangulo(b: Bounds<Pixels>) -> Rect {
    Rect {
        position: LogicalPosition::new(f64::from(f32::from(b.origin.x)), f64::from(f32::from(b.origin.y))).into(),
        size: LogicalSize::new(f64::from(f32::from(b.size.width)), f64::from(f32::from(b.size.height))).into(),
    }
}

impl Render for Gemelo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        match &self.estado {
            Estado::Cargando => return div().size_full().flex().items_center().justify_center().child(girando(36.0, 4.0, tema.acento)),
            Estado::Error(e) => return error(e.clone(), &tema, cx),
            Estado::Vacio => return vacio(&tema, cx),
            Estado::Listo => {}
        }
        self.crear_vista(window);
        let (vista, zona, oculto) = (self.vista.clone(), self.zona.clone(), self.oculto);
        // Coloca el WebView donde se pintó la zona (y lo muestra la primera vez).
        let colocar = canvas(
            |_, _, _| {},
            move |limites: Bounds<Pixels>, _, _, _| {
                if zona.get() == Some(limites) {
                    return;
                }
                if let Some(v) = vista.borrow().as_ref() {
                    let _ = v.set_bounds(rectangulo(limites));
                    let _ = v.set_visible(!oculto);
                }
                zona.set(Some(limites));
            },
        )
        .size_full();
        let casa = boton::de_icono("ver-casa", i::HOME_OUTLINED, tema.m3_variante).on_click(cx.listener(|g, _, _, _| g.ver_casa()));
        let recargar = boton::de_icono("recargar-gemelo", i::REFRESH_ROUNDED, tema.m3_variante).on_click(cx.listener(|g, _, _, cx| g.cargar(cx)));
        let arriba = div()
            .flex()
            .items_center()
            .child(div().flex_1().min_w_0().child(Texto::new("Arrastra para girar · rueda para acercar", tema.texto_fuerte).una_linea()))
            .child(casa)
            .child(recargar);
        let visor = div().flex_1().min_h_0().rounded(px(18.0)).bg(tema.panel_alt).child(colocar);
        div().size_full().flex().flex_col().child(arriba).child(div().h(px(8.0)).flex_none()).child(visor)
    }
}

fn error(texto: String, tema: &Tema, cx: &Context<Gemelo>) -> Div {
    let reintentar = boton::texto("reintentar-gemelo", "Reintentar", tema).on_click(cx.listener(|g, _, _, cx| g.cargar(cx)));
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Texto::new("No se pudo cargar el gemelo de la casa.", tema.texto_fuerte))
        .child(div().h(px(8.0)))
        .child(Texto::new(texto, tema.texto_suave))
        .child(reintentar);
    div().size_full().flex().items_center().justify_center().child(columna)
}

/// Sin habitaciones todavía.
fn vacio(tema: &Tema, cx: &Context<Gemelo>) -> Div {
    let buscar = boton::contorno_con_icono("buscar-habitaciones", i::REFRESH_ROUNDED, "Buscar habitaciones nuevas", tema)
        .on_click(cx.listener(|g, _, _, cx| g.cargar(cx)));
    let columna = div()
        .max_w(px(420.0))
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::VIEW_IN_AR_ROUNDED, tema.acento).tam(68.0))
        .child(div().h(px(16.0)))
        .child(Texto::new("Tu casa empezará por tu habitación", tema.texto_fuerte).tam(21.0).peso(800).centrado())
        .child(div().h(px(9.0)))
        .child(
            Texto::new(
                "Cuando preparemos la maqueta con tus fotos y medidas, aparecerá aquí. Después añadiremos las demás habitaciones a la misma casa.",
                tema.texto_suave,
            )
            .centrado(),
        )
        .child(div().h(px(15.0)))
        .child(buscar);
    div().size_full().flex().items_center().justify_center().child(columna)
}

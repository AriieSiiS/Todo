//! «Añadir imagen» (`_NoteImageSourceDialog`): pestañas Archivo, URL y
//! Portapapeles. Diferencia: las imágenes de Archivo y Portapapeles se copian
//! a `Todo-rust\notas\imagenes` y la nota guarda la ruta, no el base64.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Entity, EventEmitter, FocusHandle, KeyDownEvent, PathPromptOptions, SharedString, Window};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos, marco, Tema};

use crate::componentes::imagen_nueva::{del_portapapeles, Nueva};

const PESTANAS: [&str; 3] = ["Archivo", "URL", "Portapapeles"];
const EXTENSIONES: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];

pub enum EventoImagen {
    /// Ruta o dirección de la imagen.
    Elegida(String),
    Cerrar,
}

pub struct DialogoImagen {
    foco: FocusHandle,
    pestana: usize,
    url: Entity<Campo>,
    error: Option<String>,
    prioridad: usize,
}

impl EventEmitter<EventoImagen> for DialogoImagen {}

impl DialogoImagen {
    pub fn new(prioridad: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let url = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Dirección de la imagen").pista("https://…"));
        cx.subscribe(&url, |d: &mut Self, _, ev: &EventoCampo, cx| match ev {
            EventoCampo::Enviar => d.usar_url(cx),
            _ => cx.notify(),
        })
        .detach();
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        Self { foco, pestana: 0, url, error: None, prioridad }
    }

    fn elegir_pestana(&mut self, n: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.pestana = n;
        if n == 1 {
            self.url.update(cx, |c, cx| c.enfocar(window, cx));
        } else {
            window.focus(&self.foco, cx);
        }
        cx.notify();
    }

    fn guardar(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        match todo_almacen::imagenes::guardar_de_nota(bytes) {
            Ok(ruta) => cx.emit(EventoImagen::Elegida(ruta)),
            Err(e) => {
                self.error = Some(e);
                cx.notify();
            }
        }
    }

    fn elegir_archivo(&mut self, cx: &mut Context<Self>) {
        let opciones = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let respuesta = cx.prompt_for_paths(opciones);
        cx.spawn(async move |d, cx| {
            let Some(ruta) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
            let bytes = EXTENSIONES.contains(&extension.as_str()).then(|| std::fs::read(&ruta).ok()).flatten();
            let _ = d.update(cx, |d, cx| match bytes {
                Some(bytes) => d.guardar(&bytes, cx),
                None => {
                    d.error = Some("El archivo seleccionado no es una imagen.".into());
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn usar_url(&mut self, cx: &mut Context<Self>) {
        let url = self.url.read(cx).texto().trim().to_owned();
        if !tiene_esquema(&url) {
            self.error = Some("Introduce una dirección web válida.".into());
            cx.notify();
            return;
        }
        cx.emit(EventoImagen::Elegida(url));
    }

    fn pegar(&mut self, cx: &mut Context<Self>) {
        match del_portapapeles(cx) {
            Ok(Nueva { bytes, .. }) => self.guardar(&bytes, cx),
            Err(e) => {
                self.error = Some(e.into());
                cx.notify();
            }
        }
    }

    fn vista(&self, tema: &Tema, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        match self.pestana {
            0 => centrado(
                boton::relleno_con_icono("seleccionar-imagen", iconos::FOLDER_OPEN_ROUNDED, "Seleccionar archivo", tema)
                    .on_click(cx.listener(|d, _, _, cx| d.elegir_archivo(cx))),
            ),
            1 => div()
                .flex()
                .flex_col()
                .pt(px(6.0))
                .child(marco::con_etiqueta(tema, &self.url, None, window, cx))
                .child(div().h(px(16.0)))
                .child(super::relleno("usar-url", "Usar URL", tema).w_full().on_click(cx.listener(|d, _, _, cx| d.usar_url(cx))))
                .into_any_element(),
            _ => centrado(
                boton::relleno_con_icono("pegar-imagen", iconos::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema).on_click(cx.listener(|d, _, _, cx| d.pegar(cx))),
            ),
        }
    }
}

/// `Uri.tryParse(url)?.hasScheme`: letras, cifras, `+`, `-` o `.` y dos puntos.
fn tiene_esquema(url: &str) -> bool {
    let Some((esquema, _)) = url.split_once(':') else { return false };
    esquema.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && esquema.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
}

fn centrado(boton: impl IntoElement) -> AnyElement {
    div().size_full().flex().items_center().justify_center().child(boton).into_any_element()
}

/// `TabBar` de Material 3: tres pestañas iguales de 46 con la raya de 3 bajo
/// el texto de la elegida y la línea gris debajo de todas.
fn pestanas(elegida: usize, tema: &Tema, cx: &mut Context<DialogoImagen>) -> impl IntoElement {
    let pestanas = PESTANAS.iter().enumerate().map(|(n, texto)| {
        let color = if n == elegida { tema.m3_primario } else { tema.m3_variante };
        let raya = div().absolute().left_0().right_0().bottom_0().h(px(3.0)).rounded_t(px(3.0)).when(n == elegida, |d| d.bg(tema.m3_primario));
        let etiqueta = div().relative().h_full().flex().items_center().child(Texto::boton(*texto, color).una_linea()).child(raya);
        div()
            .id(SharedString::from(format!("pestana-imagen-{n}")))
            .flex_1()
            .h(px(46.0))
            .flex()
            .justify_center()
            .cursor_pointer()
            .child(etiqueta)
            .on_click(cx.listener(move |d, _, window, cx| d.elegir_pestana(n, window, cx)))
    });
    div().flex().w_full().border_b_1().border_color(tema.m3_divisor).children(pestanas)
}

impl Render for DialogoImagen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let error = self.error.clone().map(|e| div().pt(px(12.0)).child(Texto::cuerpo(e, tema.peligro)));
        let contenido = div()
            .id("contenido-imagen-nota")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|d, ev: &KeyDownEvent, window, cx| {
                let k = &ev.keystroke;
                if k.key == "v" && k.modifiers.control && !d.url.read(cx).enfocado(window) {
                    d.pegar(cx);
                }
            }))
            .w(px(520.0))
            .h(px(250.0))
            .flex()
            .flex_col()
            .child(pestanas(self.pestana, &tema, cx))
            .child(div().h(px(20.0)).flex_none())
            .child(div().flex_1().min_h_0().child(self.vista(&tema, window, cx)))
            .children(error);
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoImagen::Cerrar));
        };
        let cancelar = boton::texto("cancelar-imagen-nota", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoImagen::Cerrar)));
        Dialogo::new("Añadir imagen", contenido, cerrar).prioridad(self.prioridad).accion(cancelar)
    }
}

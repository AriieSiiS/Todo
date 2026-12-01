//! El viaje abierto (`_TripDetailsDialog`): datos, reservas, documentos y
//! maleta, con «Eliminar», «Archivar» y «Cerrar». Lo que abre (editor,
//! reserva, enlace y confirmación) se dibuja encima.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Div, Entity, EventEmitter, PathPromptOptions, Stateful, Window};
use todo_almacen::imagenes;
use todo_almacen::rutas::archivo_de;
use todo_ui_kit::dialogo::{self, Accion, Dialogo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::{boton, globo, iconos as i, Tema};

use super::editor::EditorViaje;
use super::enlace::EditorEnlace;
use super::reserva::EditorReserva;
use super::{secciones, PRIORIDAD, PRIORIDAD_CONFIRMAR, PRIORIDAD_ENCIMA, SECCION};
use crate::datos::Datos;
use crate::editores::Cerrar;

pub enum EventoDetalle {
    Cerrar,
    /// «Ir a Ropa»: cierra y cambia de sección.
    IrARopa,
    /// Texto de un `SnackBar` de la página.
    Aviso(String),
}

pub struct DetalleViaje {
    pub(super) datos: Entity<Datos>,
    pub(super) id: String,
    editor: Option<Entity<EditorViaje>>,
    reserva: Option<Entity<EditorReserva>>,
    enlace: Option<Entity<EditorEnlace>>,
    confirmar: bool,
    pub(super) menu_maleta: bool,
    pub(super) medida: Medida,
}

impl EventEmitter<EventoDetalle> for DetalleViaje {}

impl DetalleViaje {
    pub fn new(datos: Entity<Datos>, id: String) -> Self {
        Self { datos, id, editor: None, reserva: None, enlace: None, confirmar: false, menu_maleta: false, medida: Medida::default() }
    }

    /// Aplica un cambio a los datos sin cerrar.
    pub(super) fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut todo_aplicacion::Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    fn editar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (datos, id) = (self.datos.clone(), Some(self.id.clone()));
        let editor = cx.new(|cx| EditorViaje::new(datos, id, PRIORIDAD_ENCIMA, window, cx));
        cx.subscribe(&editor, |d, _, _: &Cerrar, cx| {
            d.editor = None;
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }

    /// `_showReservationDialog`: nueva (`None`) o la del id.
    pub(super) fn abrir_reserva(&mut self, reserva: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let (datos, viaje) = (self.datos.clone(), self.id.clone());
        let editor = cx.new(|cx| EditorReserva::new(datos, viaje, reserva, window, cx));
        cx.subscribe(&editor, |d, _, _: &Cerrar, cx| {
            d.reserva = None;
            cx.notify();
        })
        .detach();
        self.reserva = Some(editor);
        cx.notify();
    }

    pub(super) fn abrir_enlace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (datos, viaje) = (self.datos.clone(), self.id.clone());
        let editor = cx.new(|cx| EditorEnlace::new(datos, viaje, window, cx));
        cx.subscribe(&editor, |d, _, _: &Cerrar, cx| {
            d.enlace = None;
            cx.notify();
        })
        .detach();
        self.enlace = Some(editor);
        cx.notify();
    }

    /// `_addPdf`: lo copia a `trips/documents` y lo añade con su nombre.
    pub(super) fn anadir_pdf(&mut self, cx: &mut Context<Self>) {
        let respuesta = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        let viaje = self.id.clone();
        cx.spawn(async move |detalle, cx| {
            let Some(ruta) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            if !ruta.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("pdf")) {
                return;
            }
            let nombre = ruta.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let clave = viaje.clone();
            let copia = cx
                .background_executor()
                .spawn(async move {
                    std::fs::read(&ruta)
                        .map_err(|_| "No se encuentra el documento.".to_owned())
                        .and_then(|b| imagenes::importar_pdf(SECCION, &clave, "documents", &b))
                })
                .await;
            let _ = detalle.update(cx, |d, cx| match copia {
                Ok(relativa) => d.cambiar(cx, |e| e.anadir_pdf_viaje(&viaje, &nombre, &relativa)),
                Err(error) => cx.emit(EventoDetalle::Aviso(format!("No se pudo añadir el PDF: {error}"))),
            });
        })
        .detach();
    }

    /// `_openDocument`: el PDF con su aplicación o el enlace en el navegador.
    pub(super) fn abrir_documento(&mut self, archivo: &str, url: &str, cx: &mut Context<Self>) {
        if !archivo.is_empty() {
            if let Some(ruta) = archivo_de(SECCION, archivo) {
                cx.open_with_system(&ruta);
            }
        } else if !url.trim().is_empty() {
            cx.open_url(url.trim());
        }
    }

    pub(super) fn quitar_documento(&mut self, documento: String, cx: &mut Context<Self>) {
        let viaje = self.id.clone();
        let mut sobran = Vec::new();
        self.cambiar(cx, |e| sobran = e.borrar_documento_viaje(&viaje, &documento));
        sobran.iter().for_each(|r| imagenes::borrar(SECCION, r));
    }

    fn eliminar(&mut self, cx: &mut Context<Self>) {
        let viaje = self.id.clone();
        let mut sobran = Vec::new();
        self.cambiar(cx, |e| sobran = e.borrar_viaje(&viaje));
        sobran.iter().for_each(|r| imagenes::borrar(SECCION, r));
        cx.emit(EventoDetalle::Cerrar);
    }

    /// «Eliminar viaje».
    fn confirmacion(&self, nombre: &str, tema: &Tema, cx: &mut Context<Self>) -> Option<Dialogo> {
        if !self.confirmar {
            return None;
        }
        let yo = cx.weak_entity();
        let no: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |d, cx| {
                d.confirmar = false;
                cx.notify();
            });
        });
        let cancelar = {
            let no = no.clone();
            boton::texto("viaje-cancelar-borrar", "Cancelar", tema).on_click(move |_, w, cx| no(w, cx))
        };
        let eliminar = boton::relleno_de_color("viaje-confirmar-borrar", "Eliminar", tema.acento, boton::tinta_relleno(tema))
            .on_click(cx.listener(|d, _, _, cx| d.eliminar(cx)));
        let texto = dialogo::texto(format!("Se borrará «{nombre}» con sus reservas y documentos. La maleta de Ropa se conserva."), tema);
        Some(Dialogo::new("Eliminar viaje", texto, move |w, cx| no(w, cx)).accion(cancelar).accion(eliminar).prioridad(PRIORIDAD_CONFIRMAR))
    }
}

impl Render for DetalleViaje {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoDetalle::Cerrar));
        });
        let Some(viaje) = self.datos.read(cx).espacio.viaje(&self.id).cloned() else {
            let no = cerrar.clone();
            return div().child(Dialogo::new("", dialogo::texto("El viaje ya no existe.", &tema), move |w, cx| no(w, cx)).prioridad(PRIORIDAD));
        };
        let contenido = div()
            .id("detalle-viaje")
            .w(px(620.0))
            .max_h(px(f32::from(window.viewport_size().height) - 260.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .children(secciones::cuerpo(self, &viaje, &tema, cx));
        let [editar, eliminar, archivar] = botones(viaje.archivado, &tema, cx);
        let no = cerrar.clone();
        let cerrar_boton = boton::relleno_de_color("viaje-cerrar", "Cerrar", tema.acento, boton::tinta_relleno(&tema)).on_click(move |_, w, cx| no(w, cx));
        let marco = Dialogo::new(viaje.nombre.clone(), contenido, move |w, cx| cerrar(w, cx))
            .sin_ancho_maximo()
            .junto_al_titulo(editar)
            .accion(eliminar)
            .accion(archivar)
            .accion(cerrar_boton)
            .prioridad(PRIORIDAD);
        div()
            .child(marco)
            .children(secciones::menu_maleta(self, cx))
            .children(self.editor.clone())
            .children(self.reserva.clone())
            .children(self.enlace.clone())
            .children(self.confirmacion(&viaje.nombre, &tema, cx))
    }
}

/// Editar (junto al título), Eliminar y Archivar o Desarchivar.
fn botones(archivado: bool, tema: &Tema, cx: &mut Context<DetalleViaje>) -> [Stateful<Div>; 3] {
    let editar = boton::de_icono("viaje-editar", i::EDIT_ROUNDED, tema.m3_icono)
        .tooltip(globo::de("Editar viaje"))
        .on_click(cx.listener(|d, _, window, cx| d.editar(window, cx)));
    let eliminar = boton::texto_de_color("viaje-eliminar", "Eliminar", tema.peligro).on_click(cx.listener(|d, _, _, cx| {
        d.confirmar = true;
        cx.notify();
    }));
    let archivar = boton::texto("viaje-archivar", if archivado { "Desarchivar" } else { "Archivar" }, tema).on_click(cx.listener(move |d, _, _, cx| {
        let id = d.id.clone();
        d.cambiar(cx, |e| e.archivar_viaje(&id, !archivado));
    }));
    [editar, eliminar, archivar]
}

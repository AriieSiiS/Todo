//! «Añadir enlace» (`_addLink`): título y dirección; sin dirección no se
//! añade nada.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Entity, EventEmitter, Window};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{Accion, Dialogo};
use todo_ui_kit::{boton, marco, Tema};

use super::PRIORIDAD_ENCIMA;
use crate::datos::Datos;
use crate::editores::Cerrar;

pub struct EditorEnlace {
    datos: Entity<Datos>,
    viaje: String,
    titulo: Entity<Campo>,
    url: Entity<Campo>,
}

impl EventEmitter<Cerrar> for EditorEnlace {}

impl EditorEnlace {
    pub fn new(datos: Entity<Datos>, viaje: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let titulo = cx.new(|cx| Campo::new("", estilo, window, cx).lineas(1, Some(1)).etiqueta("Título"));
        let url = cx.new(|cx| Campo::new("", estilo, window, cx).lineas(1, Some(1)).etiqueta("Dirección web"));
        for campo in [&titulo, &url] {
            cx.subscribe(campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        }
        titulo.update(cx, |c, cx| c.enfocar(window, cx));
        Self { datos, viaje, titulo, url }
    }

    fn anadir(&mut self, cx: &mut Context<Self>) {
        let (titulo, url) = (self.titulo.read(cx).texto().to_owned(), self.url.read(cx).texto().to_owned());
        if !url.trim().is_empty() {
            let viaje = self.viaje.clone();
            self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.anadir_enlace_viaje(&viaje, &titulo, &url)));
        }
        cx.emit(Cerrar);
    }
}

impl Render for EditorEnlace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let contenido = div()
            .w(px(420.0))
            .flex()
            .flex_col()
            .child(marco::con_etiqueta(&tema, &self.titulo, None, window, cx))
            .child(div().h(px(10.0)))
            .child(marco::con_etiqueta(&tema, &self.url, None, window, cx));
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("enlace-cancelar", "Cancelar", &tema).on_click(move |_, w, cx| no(w, cx));
        let anadir =
            boton::relleno_de_color("enlace-anadir", "Añadir", tema.acento, boton::tinta_relleno(&tema)).on_click(cx.listener(|e, _, _, cx| e.anadir(cx)));
        Dialogo::new("Añadir enlace", contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(anadir).prioridad(PRIORIDAD_ENCIMA)
    }
}

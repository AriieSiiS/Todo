//! Diálogos sencillos de Miniaturas: confirmar un borrado
//! (`_confirmarMiniatura`) y pedir un texto (`_pedirTextoMiniatura`).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, Context, Entity, EventEmitter, SharedString, Window};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Accion, Dialogo};
use todo_ui_kit::tema::argb;
use todo_ui_kit::{boton, marco, Tema};

/// Tinta de los botones rellenos sobre el acento.
pub fn tinta_relleno(tema: &Tema) -> gpui_kit::Rgba {
    if tema.oscuro {
        tema.m3_sobre_primario
    } else {
        argb(0xFFFF_FFFF)
    }
}

/// `AlertDialog` con «Cancelar» y la acción en un botón relleno.
pub fn confirmacion(titulo: &'static str, texto: String, accion: &'static str, tema: &Tema, no: Accion, si: Accion) -> Dialogo {
    let cancelar = {
        let no = no.clone();
        boton::texto("cancelar-miniatura", "Cancelar", tema).on_click(move |_, w, cx| no(w, cx))
    };
    let confirmar = boton::relleno_de_color("confirmar-miniatura", accion, tema.acento, tinta_relleno(tema)).on_click(move |_, w, cx| si(w, cx));
    Dialogo::new(titulo, dialogo::texto(texto, tema), move |w, cx| no(w, cx)).accion(cancelar).accion(confirmar).prioridad(20)
}

/// Lo que responde [`PedirTexto`].
pub enum Respuesta {
    Texto(String),
    Cerrar,
}

/// Diálogo con un campo de 420 y «Guardar» (Intro también guarda).
pub struct PedirTexto {
    titulo: SharedString,
    campo: Entity<Campo>,
}

impl EventEmitter<Respuesta> for PedirTexto {}

impl PedirTexto {
    pub fn new(titulo: &'static str, etiqueta: &'static str, inicial: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let campo = cx.new(|cx| Campo::new(inicial, Estilo::campo(&tema), window, cx).etiqueta(etiqueta));
        cx.subscribe(&campo, |p, _, ev: &EventoCampo, cx| match ev {
            EventoCampo::Enviar => p.guardar(cx),
            EventoCampo::Cambio => cx.notify(),
        })
        .detach();
        campo.update(cx, |c, cx| c.enfocar(window, cx));
        Self { titulo: titulo.into(), campo }
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        let texto = self.campo.read(cx).texto().to_owned();
        cx.emit(Respuesta::Texto(texto));
    }
}

impl Render for PedirTexto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Respuesta::Cerrar));
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("cancelar-texto", "Cancelar", &tema).on_click(move |_, w, cx| no(w, cx));
        let guardar = boton::relleno_de_color("guardar-texto", "Guardar", tema.acento, tinta_relleno(&tema)).on_click(cx.listener(|p, _, _, cx| p.guardar(cx)));
        let contenido = div().w(px(420.0)).child(marco::con_etiqueta(&tema, &self.campo, None, window, cx));
        Dialogo::new(self.titulo.clone(), contenido, move |w, cx| cerrar(w, cx)).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(30)
    }
}

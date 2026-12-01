//! Diálogos y acciones de la pantalla Ropa: abrir y cerrar, avisos,
//! confirmaciones de borrado y los renders de los conjuntos.

use gpui_kit::{prelude::*, App, AppContext, Context, Window};
use todo_almacen::ropa_imagenes;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::tema::argb;
use todo_ui_kit::{boton, Tema};

use super::conjuntos::editar::{EditarConjunto, Guardado};
use super::conjuntos::nuevo::NuevoConjunto;
use super::editor::{Borrar, EditorPrenda};
use super::imagen::{self, Nueva};
use super::importar::Importar;
use super::{Confirmar, PantallaRopa};
use crate::editores::Cerrar;

impl PantallaRopa {
    pub(super) fn abrir_detalle(&mut self, id: &str, _: &mut Window, cx: &mut Context<Self>) {
        self.detalle = Some(id.to_owned());
        self.visor = Default::default();
        cx.notify();
    }

    pub(super) fn cerrar_detalle(&mut self, cx: &mut Context<Self>) {
        self.detalle = None;
        cx.notify();
    }

    pub(super) fn ver_conjunto(&mut self, id: &str, cx: &mut Context<Self>) {
        self.conjunto = Some(id.to_owned());
        cx.notify();
    }

    pub(super) fn cerrar_conjunto(&mut self, cx: &mut Context<Self>) {
        self.conjunto = None;
        cx.notify();
    }

    /// `SnackBar` de 4 segundos.
    pub(super) fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Editor de prenda: nueva (`None`) o la que se edita.
    pub(super) fn abrir_editor(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorPrenda::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&editor, |p, _, ev: &Borrar, cx| {
            p.editor = None;
            p.confirmar = Some(Confirmar::Prenda(ev.0.clone()));
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }

    pub(super) fn abrir_importar(&mut self, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let importar = cx.new(|cx| Importar::new(datos, cx));
        cx.subscribe(&importar, |p, _, _: &Cerrar, cx| {
            p.importar = None;
            cx.notify();
        })
        .detach();
        self.importar = Some(importar);
        cx.notify();
    }

    pub(super) fn abrir_nuevo_conjunto(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let nuevo = cx.new(|cx| NuevoConjunto::new(datos, window, cx));
        cx.subscribe(&nuevo, |p, _, _: &Cerrar, cx| {
            p.nuevo_conjunto = None;
            cx.notify();
        })
        .detach();
        self.nuevo_conjunto = Some(nuevo);
        cx.notify();
    }

    pub(super) fn abrir_editar_conjunto(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditarConjunto::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editar_conjunto = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&editor, |p, _, ev: &Guardado, cx| p.avisar(ev.0, cx)).detach();
        self.editar_conjunto = Some(editor);
        cx.notify();
    }

    fn confirmado(&mut self, cx: &mut Context<Self>) {
        let mut rutas = Vec::new();
        match self.confirmar.take() {
            Some(Confirmar::Prenda(id)) => self.cambiar(cx, |e| {
                rutas = e.prenda(&id).map(|p| vec![p.imagen.clone(), p.miniatura.clone()]).unwrap_or_default();
                e.borrar_prenda(&id);
            }),
            Some(Confirmar::Conjunto(id)) => {
                self.cambiar(cx, |e| rutas = e.borrar_conjunto(&id).into_iter().collect());
                self.conjunto = None;
            }
            None => {}
        }
        for ruta in rutas {
            ropa_imagenes::borrar(&ruta);
        }
        cx.notify();
    }

    /// Guarda el render (en segundo plano) y cierra el diálogo del conjunto.
    fn guardar_render(&mut self, id: &str, nueva: Nueva, (hecho, fallo): (&'static str, &'static str), cx: &mut Context<Self>) {
        let id = id.to_owned();
        cx.spawn(async move |pantalla, cx| {
            let clave = id.clone();
            let resultado = cx.background_executor().spawn(async move { ropa_imagenes::importar_render(&clave, &nueva.bytes) }).await;
            let _ = pantalla.update(cx, |p, cx| match resultado {
                Ok(ruta) => {
                    let mut anterior = None;
                    p.cambiar(cx, |e| anterior = e.poner_render(&id, &ruta));
                    anterior.iter().for_each(|r| ropa_imagenes::borrar(r));
                    p.conjunto = None;
                    p.avisar(hecho, cx);
                }
                Err(error) => p.avisar(format!("{fallo}: {error}"), cx),
            });
        })
        .detach();
    }

    pub(super) fn elegir_render(&mut self, id: &str, cx: &mut Context<Self>) {
        let id = id.to_owned();
        cx.spawn(async move |pantalla, cx| {
            let Some(resultado) = imagen::elegir(cx).await else { return };
            let _ = pantalla.update(cx, |p, cx| match resultado {
                Ok(nueva) => p.guardar_render(&id, nueva, ("Render del conjunto actualizado.", "No se pudo importar la imagen"), cx),
                Err(texto) => p.avisar(format!("No se pudo importar la imagen: {texto}"), cx),
            });
        })
        .detach();
    }

    pub(super) fn pegar_render(&mut self, id: &str, cx: &mut Context<Self>) {
        match imagen::del_portapapeles(cx) {
            Ok(nueva) => self.guardar_render(id, nueva, ("Imagen pegada en el conjunto.", "No se pudo pegar la imagen"), cx),
            Err(texto) => self.avisar(texto, cx),
        }
    }

    pub(super) fn quitar_render(&mut self, id: &str, cx: &mut Context<Self>) {
        let id = id.to_owned();
        let mut anterior = None;
        self.cambiar(cx, |e| anterior = e.poner_render(&id, ""));
        anterior.iter().for_each(|r| ropa_imagenes::borrar(r));
        self.conjunto = None;
        cx.notify();
    }
}

/// `_confirm`: «Eliminar prenda» o «Eliminar conjunto».
pub(super) fn confirmacion(que: &Confirmar, tema: &Tema, cx: &Context<PantallaRopa>) -> Dialogo {
    let (titulo, texto) = match que {
        Confirmar::Prenda(_) => ("Eliminar prenda", "Se quitará de conjuntos, planes y maletas. El historial conservará su referencia."),
        Confirmar::Conjunto(_) => ("Eliminar conjunto", "Se eliminará el conjunto y su render. Las prendas seguirán en el armario."),
    };
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.confirmar = None;
            cx.notify();
        });
    };
    let cancelar = boton::texto("cancelar-confirmar-ropa", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| {
        p.confirmar = None;
        cx.notify();
    }));
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let confirmar = boton::relleno_de_color("confirmar-ropa", "Confirmar", tema.acento, tinta).on_click(cx.listener(|p, _, _, cx| p.confirmado(cx)));
    Dialogo::new(titulo, dialogo::texto(texto, tema), cerrar).accion(cancelar).accion(confirmar).prioridad(20)
}

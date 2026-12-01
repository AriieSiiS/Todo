//! Pantalla Miniaturas (`miniatures_page.dart`).
//!
//! - `lista`: cifras, filtros y la rejilla de cajas.
//! - `ficha`: la ficha de una caja con sus pestañas.
//! - `editor`: añadir o editar una caja.
//! - `dialogos`: confirmar y pedir un texto.
//! - `comun`: colores, muestras, chips, anillo, botones de cristal e imágenes.
//!
//! Las imágenes de Flutter se leen de `Documents\Todo\miniatures` sin
//! tocarlas; las nuevas se guardan en `Documents\Todo-rust\miniatures`.

pub(super) mod comun;
mod dialogos;
mod editor;
mod ficha;
mod giro;
mod lista;

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Entity, Pixels, Point, Window};
use todo_almacen::imagenes;
use todo_dominio::miniaturas::EstadoMiniatura;
use todo_ui_kit::dialogo::Accion;
use todo_ui_kit::menu::{Ancla, Medida, Menu, Opcion};
use todo_ui_kit::{boton, iconos as i, pagina, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use comun::SECCION;
use editor::{EditorCaja, Guardada};
use ficha::{EventoFicha, Ficha};

pub struct PantallaMiniaturas {
    datos: Entity<Datos>,
    filtro: Option<EstadoMiniatura>,
    /// Zona de la rejilla (para saber cuántas columnas caben).
    medida: Medida,
    ficha: Option<Entity<Ficha>>,
    editor: Option<Entity<EditorCaja>>,
    /// Caja que se va a borrar si se confirma.
    borrar: Option<String>,
    /// Menú del botón derecho sobre una tarjeta.
    menu: Option<(String, Point<Pixels>)>,
}

impl PantallaMiniaturas {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, filtro: None, medida: Medida::default(), ficha: None, editor: None, borrar: None, menu: None }
    }

    fn abrir(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.datos.read(cx).espacio.caja(id).is_none() {
            return;
        }
        let datos = self.datos.clone();
        let id = id.to_owned();
        let ficha = cx.new(|cx| Ficha::new(datos, id, window, cx));
        cx.subscribe_in(&ficha, window, |p, ficha, ev: &EventoFicha, window, cx| {
            let id = ficha.read(cx).caja().to_owned();
            match ev {
                EventoFicha::Volver => p.ficha = None,
                EventoFicha::Editar => p.abrir_editor(Some(id), window, cx),
                EventoFicha::Eliminar => p.borrar = Some(id),
            }
            cx.notify();
        })
        .detach();
        self.ficha = Some(ficha);
        cx.notify();
    }

    fn abrir_menu(&mut self, id: &str, posicion: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = Some((id.to_owned(), posicion));
        cx.notify();
    }

    /// Editor de caja: nueva (`None`) o la que se edita. Al crear, abre la caja.
    fn abrir_editor(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let nueva = id.is_none();
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorCaja::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&editor, window, move |p, _, ev: &Guardada, window, cx| {
            p.editor = None;
            if nueva {
                p.abrir(&ev.0, window, cx);
            }
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }

    fn borrar_confirmado(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.borrar.take() else { return };
        let mut rutas = Vec::new();
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| rutas = e.borrar_caja(&id)));
        rutas.iter().for_each(|r| imagenes::borrar(SECCION, r));
        if self.ficha.as_ref().is_some_and(|f| f.read(cx).caja() == id) {
            self.ficha = None;
        }
        cx.notify();
    }

    fn menu(&self, cx: &mut Context<Self>) -> Option<Menu> {
        let (id, posicion) = self.menu.clone()?;
        let yo = cx.weak_entity();
        let (editar, eliminar, cerrar) = (yo.clone(), yo.clone(), yo);
        let id2 = id.clone();
        let opciones = vec![
            Opcion::new("Editar", move |window, cx| {
                let _ = editar.update(cx, |p, cx| {
                    p.menu = None;
                    p.abrir_editor(Some(id.clone()), window, cx);
                });
            }),
            Opcion::new("Eliminar", move |_, cx| {
                let _ = eliminar.update(cx, |p, cx| {
                    p.menu = None;
                    p.borrar = Some(id2.clone());
                    cx.notify();
                });
            }),
        ];
        Some(Menu::new(opciones, Ancla::Raton(posicion), move |_, cx| {
            let _ = cerrar.update(cx, |p, cx| {
                p.menu = None;
                cx.notify();
            });
        }))
    }

    fn confirmacion(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<todo_ui_kit::dialogo::Dialogo> {
        let id = self.borrar.as_ref()?;
        let nombre = self.datos.read(cx).espacio.caja(id).map(|c| c.nombre.clone()).unwrap_or_default();
        let (yo, yo2) = (cx.weak_entity(), cx.weak_entity());
        let no: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| {
                p.borrar = None;
                cx.notify();
            });
        });
        let si: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo2.update(cx, |p, cx| p.borrar_confirmado(cx));
        });
        Some(dialogos::confirmacion("Eliminar caja", format!("Se borrará «{nombre}» con su guía y sus fotos."), "Eliminar", tema, (no, si)))
    }
}

impl Render for PantallaMiniaturas {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        if self.ficha.as_ref().is_some_and(|f| self.datos.read(cx).espacio.caja(f.read(cx).caja()).is_none()) {
            self.ficha = None;
        }
        let cuerpo = match &self.ficha {
            Some(ficha) => div().size_full().child(ficha.clone()),
            None => {
                let anadir = boton::accion_cabecera("anadir-caja", i::ADD_ROUNDED, "Añadir caja")
                    .on_click(cx.listener(|p, _, window, cx| p.abrir_editor(None, window, cx)));
                div()
                    .size_full()
                    .pt(px(18.0))
                    .px(px(22.0))
                    .pb(px(20.0))
                    .flex()
                    .flex_col()
                    .child(pagina::cabecera("Miniaturas", anadir, &tema))
                    .child(div().h(px(16.0)).flex_none())
                    .child(lista::vista(self, &tema, cx))
            }
        };
        cuerpo.children(self.menu(cx)).children(self.editor.clone()).children(self.confirmacion(&tema, cx))
    }
}

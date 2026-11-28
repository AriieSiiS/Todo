//! «Categorías de la nota» (`_pickCategories` y `_editNoteCategories`): un
//! `FilterChip` por categoría activa, «Cancelar» y «Aplicar».

use gpui_kit::{div, prelude::*, px, Context, Entity, EventEmitter, SharedString, Window};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Simbolo;
use todo_ui_kit::tema::argb;
use todo_ui_kit::{boton, chip, iconos, Tema};

use crate::datos::Datos;

/// Prioridad de los diálogos que se abren encima del editor de notas.
pub const PRIORIDAD: usize = 20;

pub enum EventoCategorias {
    Aplicar(Vec<String>),
    Cerrar,
}

pub struct DialogoCategorias {
    datos: Entity<Datos>,
    /// En el orden en que se eligieron, como el `Set` de Dart.
    elegidas: Vec<String>,
    prioridad: usize,
}

impl EventEmitter<EventoCategorias> for DialogoCategorias {}

impl DialogoCategorias {
    pub fn new(datos: Entity<Datos>, elegidas: Vec<String>, prioridad: usize) -> Self {
        Self { datos, elegidas, prioridad }
    }

    fn alternar(&mut self, id: &str, cx: &mut Context<Self>) {
        match self.elegidas.iter().position(|e| e == id) {
            Some(i) => {
                self.elegidas.remove(i);
            }
            None => self.elegidas.push(id.to_owned()),
        }
        cx.notify();
    }

    fn chips(&self, tema: &Tema, cx: &Context<Self>) -> gpui_kit::AnyElement {
        let espacio = &self.datos.read(cx).espacio;
        let activas: Vec<_> = espacio.estado.categorias.iter().filter(|c| c.activa).collect();
        if activas.is_empty() {
            return dialogo::texto("Todavía no hay categorías activas. Puedes crearlas desde la sección Categorías.", tema).into_any_element();
        }
        let chips = activas.into_iter().map(|c| {
            let id = c.id.clone();
            let icono = Simbolo::guardado(c.icono, iconos::LABEL_ROUNDED).codigo;
            let elegida = self.elegidas.contains(&c.id);
            chip::filtro_de_color(SharedString::from(format!("cat-nota-{}", c.id)), c.nombre.clone(), (icono, argb(c.color)), elegida, tema)
                .on_click(cx.listener(move |d, _, _, cx| d.alternar(&id, cx)))
        });
        div().flex().flex_wrap().gap(px(10.0)).children(chips).into_any_element()
    }
}

impl Render for DialogoCategorias {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let contenido = div().w(px(480.0)).child(self.chips(&tema, cx));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoCategorias::Cerrar));
        };
        let cancelar = boton::texto("cancelar-categorias-nota", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoCategorias::Cerrar)));
        let aplicar = super::relleno("aplicar-categorias-nota", "Aplicar", &tema)
            .on_click(cx.listener(|d, _, _, cx| cx.emit(EventoCategorias::Aplicar(d.elegidas.clone()))));
        Dialogo::new("Categorías de la nota", contenido, cerrar).prioridad(self.prioridad).accion(cancelar).accion(aplicar)
    }
}

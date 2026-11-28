//! «Notas archivadas» (`_ArchivedNotesDialog`): buscar, restaurar o
//! eliminar definitivamente.

use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Entity, EventEmitter, SharedString, Window};
use todo_aplicacion::busqueda;
use todo_aplicacion::notas::{editada, partes, texto_editada};
use todo_dominio::organizacion::Nota;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use crate::datos::Datos;

const PRIORIDAD: usize = 20;

pub enum EventoArchivadas {
    Restaurada(String),
    Cerrar,
}

pub struct DialogoArchivadas {
    datos: Entity<Datos>,
    busqueda: Entity<Campo>,
    /// Nota que se va a eliminar (pendiente de confirmar).
    borrar: Option<String>,
}

impl EventEmitter<EventoArchivadas> for DialogoArchivadas {}

impl DialogoArchivadas {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).pista("Buscar en archivadas…"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        busqueda.update(cx, |c, cx| c.enfocar(window, cx));
        Self { datos, busqueda, borrar: None }
    }

    fn restaurar(&mut self, id: &str, cx: &mut Context<Self>) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.restaurar_nota(id)));
        cx.emit(EventoArchivadas::Restaurada(id.to_owned()));
    }

    fn eliminar(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.borrar.take() {
            self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.borrar_nota(&id)));
        }
        cx.notify();
    }

    fn no_borrar(&mut self, cx: &mut Context<Self>) {
        self.borrar = None;
        cx.notify();
    }

    fn fila(&self, nota: &Nota, tema: &Tema, cx: &Context<Self>) -> AnyElement {
        let espacio = &self.datos.read(cx).espacio;
        let (titulo, cuerpo) = partes(&nota.contenido);
        let mut subtitulo = texto_editada(editada(nota), espacio.ahora());
        if let Some(c) = cuerpo.filter(|c| !c.is_empty()) {
            subtitulo = format!("{subtitulo} · {}", c.replace('\n', " "));
        }
        let inicio: AnyElement = match nota.emoji.as_deref().filter(|e| !e.is_empty()) {
            Some(e) => Texto::new(e.to_owned(), tema.texto_fuerte).tam(22.0).alto(1.2).into_any_element(),
            None => Icono::new(i::STICKY_NOTE_2_OUTLINED, tema.texto_suave).into_any_element(),
        };
        let botones = self.botones(nota, tema, cx);
        let textos = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(Texto::new(titulo, tema.texto_fuerte).tam(16.0).una_linea())
            .child(Texto::cuerpo(subtitulo, tema.texto_suave).tam(14.0).una_linea());
        div()
            .min_h(px(72.0))
            .px(px(4.0))
            .py(px(8.0))
            .flex()
            .items_center()
            .child(div().w(px(24.0)).flex().justify_center().child(inicio))
            .child(div().w(px(16.0)))
            .child(textos)
            .child(div().w(px(16.0)))
            .child(botones)
            .into_any_element()
    }

    /// «Restaurar» y la papelera de una fila.
    fn botones(&self, nota: &Nota, tema: &Tema, cx: &Context<Self>) -> impl IntoElement {
        let (restaurar, borrar) = (nota.id.clone(), nota.id.clone());
        div()
            .flex()
            .items_center()
            .child(
                boton::texto_con_icono(SharedString::from(format!("restaurar-{}", nota.id)), i::UNARCHIVE_OUTLINED, "Restaurar", tema)
                    .on_click(cx.listener(move |d, _, _, cx| d.restaurar(&restaurar, cx))),
            )
            .child(boton::de_icono(SharedString::from(format!("borrar-archivada-{}", nota.id)), i::DELETE_OUTLINE_ROUNDED, tema.peligro).on_click(cx.listener(
                move |d, _, _, cx| {
                    d.borrar = Some(borrar.clone());
                    cx.notify();
                },
            )))
    }

    fn contenido(&self, tema: &Tema, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let espacio = &self.datos.read(cx).espacio;
        let todas = espacio.notas_archivadas();
        let consulta = self.busqueda.read(cx).texto().to_owned();
        let notas: Vec<&Nota> = todas.iter().copied().filter(|n| busqueda::coincide(&n.contenido, &consulta)).collect();
        let mut caja = div().w(px(512.0)).h(px(460.0)).flex().flex_col();
        if !todas.is_empty() {
            let enfocado = self.busqueda.read(cx).enfocado(window);
            caja = caja.child(marco::campo(tema, enfocado, Some(i::SEARCH_ROUNDED), self.busqueda.clone(), None)).child(div().h(px(12.0)).flex_none());
        }
        if notas.is_empty() {
            let texto = if todas.is_empty() { "No hay notas archivadas." } else { "Ninguna nota archivada coincide con la búsqueda." };
            return caja.child(div().flex_1().flex().items_center().justify_center().child(Texto::cuerpo(texto, tema.texto_suave).centrado()));
        }
        let mut lista = div().flex().flex_col();
        for (n, nota) in notas.iter().enumerate() {
            if n > 0 {
                lista = lista.child(divisor(tema));
            }
            lista = lista.child(self.fila(nota, tema, cx));
        }
        caja.child(div().id("lista-archivadas").flex_1().min_h_0().overflow_y_scroll().child(lista))
    }

    fn confirmar(&self, tema: &Tema, cx: &Context<Self>) -> Option<Dialogo> {
        let nota = self.datos.read(cx).espacio.nota(self.borrar.as_deref()?)?;
        let texto = format!("Se eliminará definitivamente «{}».", partes(&nota.contenido).0);
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |d, cx| d.no_borrar(cx));
        };
        Some(
            Dialogo::new("Eliminar nota", dialogo::texto(texto, tema), cerrar)
                .prioridad(PRIORIDAD + 10)
                .accion(boton::texto("cancelar-borrar-archivada", "Cancelar", tema).on_click(cx.listener(|d, _, _, cx| d.no_borrar(cx))))
                .accion(
                    boton::relleno_de_color("confirmar-borrar-archivada", "Eliminar", tema.peligro, argb(0xFFFF_FFFF))
                        .on_click(cx.listener(|d, _, _, cx| d.eliminar(cx))),
                ),
        )
    }
}

impl Render for DialogoArchivadas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoArchivadas::Cerrar));
        };
        let boton_cerrar = boton::texto("cerrar-archivadas", "Cerrar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoArchivadas::Cerrar)));
        let dialogo = Dialogo::new("Notas archivadas", self.contenido(&tema, window, cx), cerrar).prioridad(PRIORIDAD).accion(boton_cerrar);
        div().absolute().child(dialogo).children(self.confirmar(&tema, cx))
    }
}

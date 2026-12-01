//! Diálogos pequeños de Recetas: «Nueva lista de la compra»
//! (`_showManualShoppingList`) e «Importar receta de internet»
//! (`_importFromUrl`).

use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Div, Entity, Window};
use todo_ui_kit::campo::{Campo, Estilo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, marco, Tema};

use super::{PantallaRecetas, PRIORIDAD};

pub(super) enum Pequeno {
    /// Nombre de la lista y los productos.
    Lista(Entity<Campo>, Entity<Campo>),
    /// Dirección de la receta.
    Direccion(Entity<Campo>),
}

fn campo(etiqueta: &'static str, pista: Option<&'static str>, lineas: (usize, usize), window: &mut Window, cx: &mut Context<PantallaRecetas>) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    cx.new(|cx| {
        let c = Campo::new("", Estilo::campo(&tema), window, cx).etiqueta(etiqueta).lineas(lineas.0, Some(lineas.1));
        match pista {
            Some(p) => c.pista(p),
            None => c,
        }
    })
}

impl PantallaRecetas {
    pub(super) fn abrir_lista(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let nombre = campo("Nombre de la lista", None, (1, 1), window, cx);
        let productos = campo("Productos", Some("Un producto por línea"), (5, 10), window, cx);
        nombre.update(cx, |c, cx| c.enfocar(window, cx));
        self.pequeno = Some(Pequeno::Lista(nombre, productos));
        cx.notify();
    }

    pub(super) fn abrir_direccion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let direccion = campo("Dirección de la receta", Some("https://…"), (1, 1), window, cx);
        direccion.update(cx, |c, cx| c.enfocar(window, cx));
        self.pequeno = Some(Pequeno::Direccion(direccion));
        cx.notify();
    }

    fn cerrar_pequeno(&mut self, cx: &mut Context<Self>) {
        self.pequeno = None;
        cx.notify();
    }

    /// «Crear lista»: la lista con un producto por línea, o el error.
    fn crear_lista(&mut self, cx: &mut Context<Self>) {
        let Some(Pequeno::Lista(nombre, productos)) = self.pequeno.take() else { return };
        let (nombre, productos) = (nombre.read(cx).texto().to_owned(), productos.read(cx).texto().to_owned());
        self.crear_tarea(true, |e| e.lista_a_mano(&nombre, &productos), cx);
        cx.notify();
    }

    /// «Importar»: sin dirección no hace nada.
    fn importar_escrita(&mut self, cx: &mut Context<Self>) {
        let Some(Pequeno::Direccion(campo)) = self.pequeno.take() else { return };
        let url = campo.read(cx).texto().trim().to_owned();
        cx.notify();
        if !url.is_empty() {
            self.importar_direccion(url, cx);
        }
    }
}

pub(super) fn dibujar(p: &PantallaRecetas, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaRecetas>) -> Option<AnyElement> {
    let cancelar = boton::texto("pequeno-cancelar", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| p.cerrar_pequeno(cx)));
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
        let _ = yo.update(cx, |p, cx| p.cerrar_pequeno(cx));
    };
    let dialogo = match p.pequeno.as_ref()? {
        Pequeno::Lista(nombre, productos) => {
            let contenido = div()
                .w(px(460.0))
                .flex()
                .flex_col()
                .child(marco::con_etiqueta(tema, nombre, None, window, cx))
                .child(div().h(px(12.0)))
                .child(marco::con_etiqueta(tema, productos, None, window, cx));
            let crear = boton::relleno("crear-lista", tema)
                .child(boton::etiqueta("Crear lista", boton::tinta_relleno(tema)))
                .on_click(cx.listener(|p, _, _, cx| p.crear_lista(cx)));
            Dialogo::new("Nueva lista de la compra", contenido, cerrar).accion(cancelar).accion(crear)
        }
        Pequeno::Direccion(campo) => {
            // El diálogo no pasa de 560: quedan 512 dentro.
            let contenido = div()
                .w(px(512.0))
                .child(marco::con_etiqueta(tema, campo, None, window, cx))
                .child(ayuda("La página debe publicar datos de receta compatibles con schema.org.", tema));
            let importar = boton::relleno("importar-direccion", tema)
                .child(boton::etiqueta("Importar", boton::tinta_relleno(tema)))
                .on_click(cx.listener(|p, _, _, cx| p.importar_escrita(cx)));
            Dialogo::new("Importar receta de internet", contenido, cerrar).accion(cancelar).accion(importar)
        }
    };
    Some(dialogo.prioridad(PRIORIDAD).into_any_element())
}

/// `helperText`: 12 px en `onSurfaceVariant`, 4 debajo y 16 a los lados.
fn ayuda(texto: &'static str, tema: &Tema) -> Div {
    div().pt(px(4.0)).px(px(16.0)).child(Texto::new(texto, tema.m3_variante).tam(12.0))
}

//! «Elegir colores», «Elegir temporadas» y «Elegir ocasiones»
//! (`_showMultiChoiceDialog`): `FilterChip` de las opciones y «Aplicar».

use gpui_kit::{div, prelude::*, px, Context};
use todo_aplicacion::ropa_taxonomia::{COLORES, OCASIONES, TEMPORADAS};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::tema::argb;
use todo_ui_kit::{boton, chip, Tema};

use super::EditorPrenda;

const PRIORIDAD: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Grupo {
    Colores,
    Temporadas,
    Ocasiones,
}

impl Grupo {
    pub(super) fn etiqueta(self) -> &'static str {
        match self {
            Self::Colores => "Colores",
            Self::Temporadas => "Temporadas",
            Self::Ocasiones => "Ocasiones",
        }
    }

    fn opciones(self) -> &'static [&'static str] {
        match self {
            Self::Colores => &COLORES,
            Self::Temporadas => &TEMPORADAS,
            Self::Ocasiones => &OCASIONES,
        }
    }
}

/// Diálogo abierto con lo elegido hasta ahora (se aplica al pulsar «Aplicar»).
pub(super) struct Eleccion {
    grupo: Grupo,
    borrador: Vec<String>,
}

impl EditorPrenda {
    pub(super) fn lista(&mut self, grupo: Grupo) -> &mut Vec<String> {
        match grupo {
            Grupo::Colores => &mut self.colores,
            Grupo::Temporadas => &mut self.temporadas,
            Grupo::Ocasiones => &mut self.ocasiones,
        }
    }

    pub(super) fn abrir_eleccion(&mut self, grupo: Grupo, cx: &mut Context<Self>) {
        let borrador = self.lista(grupo).clone();
        self.eleccion = Some(Eleccion { grupo, borrador });
        cx.notify();
    }

    fn alternar(&mut self, opcion: &str, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.eleccion {
            match e.borrador.iter().position(|o| o == opcion) {
                Some(i) => {
                    e.borrador.remove(i);
                }
                None => e.borrador.push(opcion.to_owned()),
            }
        }
        cx.notify();
    }

    fn aplicar_eleccion(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = self.eleccion.take() {
            *self.lista(e.grupo) = e.borrador;
        }
        cx.notify();
    }
}

pub(super) fn dialogo(e: &EditorPrenda, tema: &Tema, cx: &Context<EditorPrenda>) -> Option<Dialogo> {
    let eleccion = e.eleccion.as_ref()?;
    let chips = eleccion.grupo.opciones().iter().map(|&opcion| {
        let elegida = eleccion.borrador.iter().any(|o| o == opcion);
        chip::filtro(format!("opcion-{opcion}"), opcion, None, elegida, tema).on_click(cx.listener(move |e, _, _, cx| e.alternar(opcion, cx)))
    });
    let contenido =
        div().id("opciones-eleccion").w(px(520.0)).max_h(px(480.0)).overflow_y_scroll().child(div().flex().flex_wrap().gap(px(7.0)).children(chips));
    let titulo = format!("Elegir {}", eleccion.grupo.etiqueta().to_lowercase());
    let cerrar = {
        let yo = cx.weak_entity();
        move |_: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |e, cx| {
                e.eleccion = None;
                cx.notify();
            });
        }
    };
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let cancelar = boton::texto("cancelar-eleccion", "Cancelar", tema).on_click(cx.listener(|e, _, _, cx| {
        e.eleccion = None;
        cx.notify();
    }));
    let aplicar = boton::relleno_de_color("aplicar-eleccion", "Aplicar", tema.acento, tinta).on_click(cx.listener(|e, _, _, cx| e.aplicar_eleccion(cx)));
    Some(Dialogo::new(titulo, contenido, cerrar).accion(cancelar).accion(aplicar).sin_ancho_maximo().prioridad(PRIORIDAD))
}

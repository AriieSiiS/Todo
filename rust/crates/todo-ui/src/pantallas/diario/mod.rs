//! Pantalla Diario (`journal_page.dart`): una entrada por día con ánimo y
//! foto opcionales.
//!
//! - `lista`: recuerdos de un día como hoy, ánimo de dos semanas y entradas
//!   agrupadas por mes.
//! - `editor`: escribir o editar el día, con su foto y «Eliminar».
//!
//! Las fotos de Flutter se leen de `Documents\Todo\journal` sin tocarlas;
//! las nuevas se guardan en `Documents\Todo-rust\journal`.

mod editor;
mod lista;

use chrono::NaiveDate;
use gpui_kit::{div, prelude::*, px, AppContext, Context, Entity, Rgba, Window};
use todo_ui_kit::{boton, iconos as i, pagina, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use editor::EditorDiario;

pub const SECCION: &str = "journal";

const ICONOS_ANIMO: [char; 5] = [
    i::SENTIMENT_VERY_DISSATISFIED_ROUNDED,
    i::SENTIMENT_DISSATISFIED_ROUNDED,
    i::SENTIMENT_NEUTRAL_ROUNDED,
    i::SENTIMENT_SATISFIED_ROUNDED,
    i::SENTIMENT_VERY_SATISFIED_ROUNDED,
];

const ETIQUETAS_ANIMO: [&str; 5] = ["Muy bajo", "Bajo", "Normal", "Bien", "Muy bien"];

/// Color de un ánimo de 1 a 5.
fn color_animo(animo: usize) -> Rgba {
    const COLORES: [u32; 5] = [0xFFB8_5C5C, 0xFFD0_8A5A, 0xFFB8_A25A, 0xFF8D_AA7F, 0xFF4F_8F6B];
    todo_ui_kit::tema::argb(COLORES[animo.clamp(1, 5) - 1])
}

pub struct PantallaDiario {
    datos: Entity<Datos>,
    editor: Option<Entity<EditorDiario>>,
}

impl PantallaDiario {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, editor: None }
    }

    /// `showJournalEditor`: el editor del día `dia`.
    fn abrir(&mut self, dia: NaiveDate, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorDiario::new(datos, dia, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }
}

impl Render for PantallaDiario {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let espacio = &self.datos.read(cx).espacio;
        let hoy = espacio.dia_logico();
        let (icono, texto) = match espacio.entrada_del_dia(hoy) {
            Some(_) => (i::EDIT_NOTE_ROUNDED, "Editar hoy"),
            None => (i::EDIT_ROUNDED, "Escribir hoy"),
        };
        let escribir = boton::accion_cabecera("diario-escribir-hoy", icono, texto).on_click(cx.listener(move |p, _, window, cx| p.abrir(hoy, window, cx)));
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(pagina::cabecera("Diario", escribir, &tema))
            .child(div().h(px(14.0)).flex_none())
            .child(lista::vista(self, hoy, &tema, cx))
            .children(self.editor.clone())
    }
}

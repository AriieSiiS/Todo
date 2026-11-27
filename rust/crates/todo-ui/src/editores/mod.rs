//! Editores compartidos por varias pantallas (`lib/presentation/shared/editors.dart`).
//!
//! - `tarea`: crear y editar tareas.
//! - `aviso`: diálogo «Recordatorio» de «Personalizar».

pub mod aviso;
pub mod tarea;

use gpui_kit::SharedString;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

/// Etiqueta de sección (`_sectionLabel`): 14 px, peso 600.
pub(crate) fn etiqueta(texto: impl Into<SharedString>, tema: &Tema) -> Texto {
    Texto::cuerpo(texto, tema.texto_fuerte).tam(14.0).peso(600)
}

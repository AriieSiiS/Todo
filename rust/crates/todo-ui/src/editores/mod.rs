//! Editores compartidos por varias pantallas (`lib/presentation/shared/editors.dart`).
//!
//! - `tarea`: crear y editar tareas.
//! - `categoria`: crear y editar categorías.
//! - `proyecto`: crear y editar proyectos.
//! - `nota`: «Nueva nota», «Editar nota» y el panel de edición de Notas.
//! - `aviso`: diálogo «Recordatorio» de «Personalizar».
//! - `selector_color` y `selector_icono`: «Elegir color» y «Elegir icono».
//! - `piezas`: cabecera, cajas y tarjetas que comparten los editores.

pub mod aviso;
pub mod categoria;
pub mod nota;
pub(crate) mod piezas;
pub mod proyecto;
pub mod selector_color;
pub mod selector_icono;
pub mod tarea;

use gpui_kit::SharedString;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

/// Etiqueta de sección (`_sectionLabel`): 14 px, peso 600.
pub(crate) fn etiqueta(texto: impl Into<SharedString>, tema: &Tema) -> Texto {
    Texto::cuerpo(texto, tema.texto_fuerte).tam(14.0).peso(600)
}

/// Un editor avisa de que hay que cerrarlo (guardado o cancelado).
pub struct Cerrar;

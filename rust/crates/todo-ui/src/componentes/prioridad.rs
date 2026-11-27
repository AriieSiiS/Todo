//! Bandera de prioridad de las filas de tarea (`_ReferencePriorityFlag`).

use gpui_kit::Rgba;
use todo_dominio::enumerados::PrioridadTarea;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::tema::argb;

pub fn color(prioridad: PrioridadTarea) -> Rgba {
    argb(match prioridad {
        PrioridadTarea::Urgente => 0xFFE5_4A44,
        PrioridadTarea::Alta => 0xFFF2_A633,
        PrioridadTarea::Media => 0xFFC9_BFB2,
        PrioridadTarea::Baja => 0xFFDC_D6CB,
    })
}

/// Icono de 18 px.
pub fn bandera(prioridad: PrioridadTarea) -> Icono {
    Icono::new(i::FLAG_ROUNDED, color(prioridad)).tam(18.0)
}

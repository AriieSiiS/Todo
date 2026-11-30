//! Avisos del sistema ya calculados (`NotificationPlan` de Dart).

use chrono::NaiveDateTime;

/// Un aviso que debe saltar a una hora concreta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanAviso {
    /// Identificador estable mientras no cambie la tarea ni la hora.
    pub id: u32,
    pub titulo: String,
    pub cuerpo: String,
    /// Hora local a la que salta.
    pub cuando: NaiveDateTime,
    /// Tarea que abre al pulsarlo.
    pub tarea: Option<String>,
    /// Aviso importante: suena como una alarma hasta detenerlo o posponerlo.
    pub importante: bool,
}

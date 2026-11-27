//! Tareas y su regla de recurrencia (mismo JSON que `TaskModel` de Dart).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::enumerados::{EstadoTarea, OrigenTarea, PrioridadTarea, TipoRecurrencia};
use crate::fecha::FechaHora;
use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReglaRecurrencia {
    #[serde(rename = "type", default)]
    pub tipo: TipoRecurrencia,
    #[serde(rename = "interval", default = "uno")]
    pub intervalo: i64,
    #[serde(rename = "weekdays", default)]
    pub dias_semana: Vec<i64>,
    #[serde(rename = "activeMonths", default)]
    pub meses_activos: Vec<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

fn uno() -> i64 {
    1
}

impl Default for ReglaRecurrencia {
    fn default() -> Self {
        Self { tipo: TipoRecurrencia::Ninguna, intervalo: 1, dias_semana: vec![], meses_activos: vec![], extra: Extra::new() }
    }
}

impl ReglaRecurrencia {
    pub fn es_recurrente(&self) -> bool {
        self.tipo != TipoRecurrencia::Ninguna
    }

    /// Intervalo válido (Dart nunca guarda 0, pero se protege la división).
    pub fn intervalo_seguro(&self) -> i64 {
        self.intervalo.max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tarea {
    pub id: String,
    #[serde(rename = "title")]
    pub titulo: String,
    #[serde(rename = "description")]
    pub descripcion: Option<String>,
    #[serde(rename = "categoryIds", default)]
    pub categorias: Vec<String>,
    #[serde(rename = "projectIds", default)]
    pub proyectos: Vec<String>,
    #[serde(rename = "scheduledAt")]
    pub programada: Option<FechaHora>,
    #[serde(rename = "timeBlockMinutes")]
    pub minutos_bloque: Option<i64>,
    #[serde(rename = "priority", default)]
    pub prioridad: PrioridadTarea,
    #[serde(rename = "status", default)]
    pub estado: EstadoTarea,
    #[serde(rename = "routinePaused", default)]
    pub rutina_pausada: bool,
    #[serde(rename = "recurrence", default)]
    pub recurrencia: ReglaRecurrencia,
    #[serde(rename = "subtaskIds", default)]
    pub subtareas: Vec<String>,
    #[serde(rename = "checklist", default)]
    pub lista: Vec<String>,
    #[serde(rename = "materials", default)]
    pub materiales: Vec<String>,
    #[serde(rename = "origin", default)]
    pub origen: OrigenTarea,
    #[serde(rename = "manualOrder", default)]
    pub orden_manual: f64,
    #[serde(rename = "parentTaskId")]
    pub tarea_padre: Option<String>,
    #[serde(rename = "collapsed", default)]
    pub plegada: bool,
    #[serde(rename = "calendarLink")]
    pub enlace_calendario: Option<Value>,
    #[serde(rename = "reminderRules", default)]
    pub avisos: Vec<Value>,
    #[serde(rename = "reminderRule")]
    pub aviso_antiguo: Option<Value>,
    #[serde(rename = "completedAt")]
    pub completada_en: Option<FechaHora>,
    /// Ocurrencias completadas: clave `AAAA-MM-DD` → instante.
    #[serde(rename = "recurrenceCompletions", default)]
    pub ocurrencias_completadas: serde_json::Map<String, Value>,
    #[serde(rename = "skippedRecurrenceOccurrences", default)]
    pub ocurrencias_saltadas: Vec<String>,
    #[serde(rename = "sourcePlantId")]
    pub planta_origen: Option<String>,
    #[serde(rename = "sourcePlantCareRoutineId")]
    pub rutina_planta_origen: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Tarea {
    pub fn es_subtarea(&self) -> bool {
        self.tarea_padre.is_some()
    }

    /// Algún aviso activo (`reminderRules.any((r) => r.enabled)`).
    pub fn tiene_avisos(&self) -> bool {
        self.avisos.iter().any(|a| a.get("enabled").and_then(Value::as_bool).unwrap_or(false))
    }

    /// Tarea nueva con los valores por defecto de Dart (`createTask`).
    pub fn nueva(id: String, titulo: &str, orden_manual: f64) -> Self {
        let json = serde_json::json!({
            "id": id, "title": titulo.trim(), "description": null, "categoryIds": [], "projectIds": [],
            "scheduledAt": null, "timeBlockMinutes": null, "priority": "medium", "status": "active",
            "routinePaused": false, "recurrence": {"type": "none", "interval": 1, "weekdays": [], "activeMonths": []},
            "subtaskIds": [], "checklist": [], "materials": [], "origin": "manual", "manualOrder": orden_manual,
            "parentTaskId": null, "collapsed": false, "calendarLink": null, "reminderRules": [], "reminderRule": null,
            "completedAt": null, "recurrenceCompletions": {}, "skippedRecurrenceOccurrences": [],
            "sourcePlantId": null, "sourcePlantCareRoutineId": null
        });
        serde_json::from_value(json).unwrap_or_else(|_| unreachable!("la plantilla de tarea es válida"))
    }

    pub fn ocurrencia_resuelta(&self, clave: &str) -> bool {
        self.ocurrencias_completadas.contains_key(clave) || self.ocurrencias_saltadas.iter().any(|c| c == clave)
    }
}

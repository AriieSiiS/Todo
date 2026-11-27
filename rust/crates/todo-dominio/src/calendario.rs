//! Eventos del calendario (propios o de Google).

use serde::{Deserialize, Serialize};

use crate::fecha::FechaHora;
use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventoCalendario {
    pub id: String,
    #[serde(rename = "calendarId")]
    pub calendario: Option<String>,
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "startAt")]
    pub inicio: FechaHora,
    #[serde(rename = "endAt")]
    pub fin: Option<FechaHora>,
    #[serde(rename = "description")]
    pub descripcion: Option<String>,
    #[serde(rename = "originTaskId")]
    pub tarea_origen: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

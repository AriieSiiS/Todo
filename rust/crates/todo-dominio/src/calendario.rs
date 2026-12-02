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

/// Un cambio que llega de Google (`CalendarRemoteChange`); sin evento si
/// allí se borró o se canceló.
#[derive(Clone, Debug, PartialEq)]
pub struct CambioRemoto {
    pub google_id: String,
    pub actualizado: Option<chrono::DateTime<chrono::Utc>>,
    pub evento: Option<EventoCalendario>,
}

/// Lo que trae una lectura de Google (`CalendarRemoteDelta`). `completo` si
/// se leyó la ventana entera en vez de solo los cambios.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeltaRemoto {
    pub cambios: Vec<CambioRemoto>,
    pub sync_token: String,
    pub completo: bool,
}

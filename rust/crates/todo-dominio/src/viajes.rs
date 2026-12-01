//! Viajes (`Trip`): fechas, reservas del itinerario, documentos (PDF copiado
//! a la carpeta `trips` o enlace) y la maleta de Ropa asociada.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::fecha::FechaHora;
use crate::Extra;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoReserva {
    Flight,
    Lodging,
    Transport,
    #[default]
    Activity,
    #[serde(other)]
    Other,
}

impl TipoReserva {
    pub const TODOS: [TipoReserva; 5] = [Self::Flight, Self::Lodging, Self::Transport, Self::Activity, Self::Other];

    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Flight => "Vuelo",
            Self::Lodging => "Alojamiento",
            Self::Transport => "Transporte",
            Self::Activity => "Actividad",
            Self::Other => "Otro",
        }
    }
}

/// Reserva o parada del itinerario (`TripReservation`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reserva {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "kind", default = "otro")]
    pub tipo: TipoReserva,
    #[serde(rename = "date", default)]
    pub fecha: Option<FechaHora>,
    #[serde(rename = "confirmation", default)]
    pub localizador: String,
    #[serde(rename = "note", default)]
    pub nota: String,
    #[serde(flatten)]
    pub extra: Extra,
}

fn otro() -> TipoReserva {
    TipoReserva::Other
}

/// Documento del viaje (`TripDocument`): PDF con ruta relativa o enlace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DocumentoViaje {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "filePath", default)]
    pub archivo: String,
    #[serde(default)]
    pub url: String,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Viaje {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "destination", default)]
    pub destino: String,
    #[serde(rename = "startDate")]
    pub inicio: FechaHora,
    #[serde(rename = "endDate")]
    pub fin: FechaHora,
    #[serde(rename = "notes", default)]
    pub notas: String,
    #[serde(rename = "packingListId", default)]
    pub maleta: Option<String>,
    #[serde(rename = "reservations", default)]
    pub reservas: Vec<Reserva>,
    #[serde(rename = "documents", default)]
    pub documentos: Vec<DocumentoViaje>,
    #[serde(rename = "archived", default)]
    pub archivado: bool,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub creado: Option<FechaHora>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub actualizado: Option<FechaHora>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Viaje {
    pub fn ida(&self) -> NaiveDate {
        self.inicio.dia()
    }

    /// La vuelta, nunca antes de la ida (como lo deja Flutter al leer).
    pub fn vuelta(&self) -> NaiveDate {
        self.fin.dia().max(self.ida())
    }

    /// `durationDays`: días que dura contando ida y vuelta.
    pub fn duracion(&self) -> i64 {
        (self.vuelta() - self.ida()).num_days() + 1
    }

    pub fn incluye(&self, dia: NaiveDate) -> bool {
        self.ida() <= dia && dia <= self.vuelta()
    }
}

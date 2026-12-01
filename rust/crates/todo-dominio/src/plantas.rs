//! Plantas (`Plant`): ficha de cuidados, seguridad para gatos, rutinas que
//! generan tareas, foto principal e historial de fotos fechadas. Las rutas
//! de imagen son relativas a la carpeta `plants`.

use serde::{Deserialize, Serialize};

use crate::enumerados::{SeguridadGatos, TipoCuidado};
use crate::fecha::FechaHora;
use crate::tarea::ReglaRecurrencia;
use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuentePlanta {
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(default)]
    pub url: String,
}

/// Rutina de cuidado (`PlantCareRoutine`): cada una mantiene una tarea.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RutinaPlanta {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type", default)]
    pub tipo: TipoCuidado,
    #[serde(rename = "title", default = "titulo_rutina")]
    pub titulo: String,
    #[serde(rename = "instructions", default)]
    pub instrucciones: String,
    #[serde(rename = "firstDueDate", default = "epoca")]
    pub primera: FechaHora,
    #[serde(rename = "recurrence", default)]
    pub recurrencia: ReglaRecurrencia,
    #[serde(rename = "enabled", default = "verdadero")]
    pub activa: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

fn titulo_rutina() -> String {
    "Cuidado de la planta".into()
}

fn epoca() -> FechaHora {
    FechaHora::local(chrono::NaiveDateTime::default())
}

fn verdadero() -> bool {
    true
}

/// Foto fechada del historial (`PlantPhoto`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FotoPlanta {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "takenAt", default = "epoca")]
    pub tomada: FechaHora,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "imageSha256", default)]
    pub sha_imagen: String,
    #[serde(rename = "notes", default)]
    pub notas: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Planta {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "name", default = "sin_nombre")]
    pub nombre: String,
    #[serde(rename = "commonName", default)]
    pub nombre_comun: String,
    #[serde(rename = "scientificName", default)]
    pub nombre_cientifico: String,
    #[serde(default)]
    pub cultivar: String,
    #[serde(rename = "location", default)]
    pub ubicacion: String,
    #[serde(rename = "acquiredAt", default)]
    pub adquirida: Option<FechaHora>,
    #[serde(rename = "description", default)]
    pub descripcion: String,
    #[serde(flatten)]
    pub cuidados: Cuidados,
    #[serde(rename = "catSafety", default)]
    pub seguridad: SeguridadGatos,
    #[serde(rename = "catSafetyNotes", default)]
    pub notas_seguridad: String,
    #[serde(rename = "sources", default)]
    pub fuentes: Vec<FuentePlanta>,
    #[serde(rename = "routines", default)]
    pub rutinas: Vec<RutinaPlanta>,
    #[serde(rename = "tags", default)]
    pub etiquetas: Vec<String>,
    #[serde(rename = "notes", default)]
    pub notas: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "imageSha256", default)]
    pub sha_imagen: String,
    #[serde(rename = "photos", default)]
    pub fotos: Vec<FotoPlanta>,
    #[serde(rename = "archived", default)]
    pub archivada: bool,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub creada: Option<FechaHora>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub actualizada: Option<FechaHora>,
    #[serde(flatten)]
    pub extra: Extra,
}

fn sin_nombre() -> String {
    "Planta sin nombre".into()
}

/// Los textos de cuidados de la ficha, en el orden del editor.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cuidados {
    #[serde(rename = "light", default)]
    pub luz: String,
    #[serde(rename = "watering", default)]
    pub riego: String,
    #[serde(rename = "humidity", default)]
    pub humedad: String,
    #[serde(rename = "temperature", default)]
    pub temperatura: String,
    #[serde(rename = "substrate", default)]
    pub sustrato: String,
    #[serde(rename = "fertilizing", default)]
    pub abonado: String,
    #[serde(rename = "pruning", default)]
    pub poda: String,
    #[serde(rename = "propagation", default)]
    pub propagacion: String,
    #[serde(rename = "repotting", default)]
    pub trasplante: String,
    #[serde(rename = "commonProblems", default)]
    pub problemas: String,
}

impl Planta {
    /// La miniatura si la hay; si no, la imagen.
    pub fn ruta_miniatura(&self) -> &str {
        if self.miniatura.is_empty() {
            &self.imagen
        } else {
            &self.miniatura
        }
    }
}

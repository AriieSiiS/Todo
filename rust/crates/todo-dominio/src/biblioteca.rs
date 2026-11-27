//! Elementos de Biblioteca (juegos, libros, pelis y series) y propósitos.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::enumerados::{EstadoBiblioteca, EstadoProposito, TipoBiblioteca};
use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElementoBiblioteca {
    pub id: String,
    #[serde(rename = "type", default)]
    pub tipo: TipoBiblioteca,
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "status", default)]
    pub estado: EstadoBiblioteca,
    #[serde(rename = "completedDate")]
    pub completado: Option<String>,
    #[serde(rename = "yearGroup")]
    pub anio_grupo: Option<i64>,
    #[serde(rename = "coverUrl")]
    pub portada: Option<String>,
    #[serde(rename = "externalUrl")]
    pub enlace: Option<String>,
    #[serde(rename = "rating")]
    pub valoracion: Option<f64>,
    #[serde(rename = "universeName")]
    pub universo: Option<String>,
    #[serde(rename = "collectionName")]
    pub saga: Option<String>,
    #[serde(rename = "collectionNumber")]
    pub numero_saga: Option<Value>,
    #[serde(rename = "progressCurrent")]
    pub progreso_actual: Option<Value>,
    #[serde(rename = "progressTotal")]
    pub progreso_total: Option<Value>,
    pub reading: Option<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl ElementoBiblioteca {
    /// Campo de texto que no se modela (por ejemplo `author` o `platform`).
    pub fn texto(&self, campo: &str) -> Option<&str> {
        self.extra.get(campo).and_then(Value::as_str).filter(|t| !t.trim().is_empty())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropositoBiblioteca {
    pub id: String,
    #[serde(rename = "type", default)]
    pub tipo: TipoBiblioteca,
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "targetYear")]
    pub anio: Option<i64>,
    #[serde(rename = "status", default)]
    pub estado: EstadoProposito,
    #[serde(rename = "coverUrl")]
    pub portada: Option<String>,
    #[serde(rename = "linkedLibraryItemId")]
    pub elemento: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

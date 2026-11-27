//! Inventario de Hogar.

use serde::{Deserialize, Serialize};

use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjetoHogar {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "category", default)]
    pub categoria: String,
    #[serde(rename = "location")]
    pub ubicacion: Option<String>,
    #[serde(rename = "imagePath")]
    pub imagen: Option<String>,
    #[serde(rename = "thumbnailPath")]
    pub miniatura: Option<String>,
    #[serde(rename = "archived", default)]
    pub archivado: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

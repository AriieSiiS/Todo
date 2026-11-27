//! Prendas y conjuntos de Ropa.

use serde::{Deserialize, Serialize};

use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prenda {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "category", default)]
    pub categoria: String,
    #[serde(rename = "imagePath")]
    pub imagen: Option<String>,
    #[serde(rename = "thumbnailPath")]
    pub miniatura: Option<String>,
    #[serde(rename = "favorite", default)]
    pub favorita: bool,
    #[serde(rename = "archived", default)]
    pub archivada: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Conjunto {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "itemIds", default)]
    pub prendas: Vec<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

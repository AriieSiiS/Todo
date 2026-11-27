//! Cajas de Miniaturas (Warhammer y similares).

use serde::{Deserialize, Serialize};

use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CajaMiniaturas {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "game")]
    pub juego: Option<String>,
    #[serde(rename = "faction")]
    pub faccion: Option<String>,
    #[serde(rename = "coverPath")]
    pub portada: Option<String>,
    #[serde(rename = "thumbnailPath")]
    pub miniatura: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

//! Entradas del diario (`JournalEntry`): una por día, con ánimo y foto
//! opcionales. Las rutas de la foto son relativas a la carpeta `journal`.

use serde::{Deserialize, Serialize};

use crate::fecha::FechaHora;
use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EntradaDiario {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "date")]
    pub fecha: FechaHora,
    #[serde(rename = "text", default)]
    pub texto: String,
    /// De 1 (muy bajo) a 5 (muy bueno); 0 es «sin indicar».
    #[serde(rename = "mood", default)]
    pub animo: i64,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "imageSha256", default)]
    pub sha_imagen: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub creada: Option<FechaHora>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub actualizada: Option<FechaHora>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl EntradaDiario {
    /// Ánimo entre 0 y 5, como lo lee Flutter (`clamp(0, 5)`).
    pub fn animo(&self) -> usize {
        self.animo.clamp(0, 5) as usize
    }

    pub fn tiene_imagen(&self) -> bool {
        !self.imagen.is_empty()
    }

    /// La miniatura si la hay; si no, la imagen.
    pub fn ruta_miniatura(&self) -> &str {
        if self.miniatura.is_empty() {
            &self.imagen
        } else {
            &self.miniatura
        }
    }
}

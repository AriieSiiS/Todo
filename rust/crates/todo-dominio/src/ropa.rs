//! Ropa: prendas, conjuntos, planificación, maletas e importaciones
//! (`wardrobe.dart`). Los campos que no se usan quedan en `extra`.

use serde::{Deserialize, Serialize};

use crate::enumerado_texto;
use crate::fecha::FechaHora;
use crate::Extra;

enumerado_texto!(
    /// `WardrobeLaundryStatus`.
    EstadoLavado por_defecto Disponible {
        Disponible = "available", ParaLavar = "toWash", Lavando = "washing", Secando = "drying",
    }
);

enumerado_texto!(
    /// `WardrobeWeather`.
    Clima por_defecto Templado {
        Calor = "hot", Templado = "mild", Frio = "cold", Lluvia = "rain",
    }
);

enumerado_texto!(
    /// `WardrobeImportStatus`.
    EstadoImportacion por_defecto Pendiente {
        Pendiente = "pending", Aprobada = "approved", Descartada = "discarded", Error = "error",
    }
);

impl EstadoLavado {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Disponible => "Disponible",
            Self::ParaLavar => "Para lavar",
            Self::Lavando => "Lavando",
            Self::Secando => "Secando",
        }
    }
}

impl Clima {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Calor => "Calor",
            Self::Templado => "Templado",
            Self::Frio => "Frío",
            Self::Lluvia => "Lluvia",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Prenda {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "category", default)]
    pub categoria: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "colors", default)]
    pub colores: Vec<String>,
    #[serde(default)]
    pub material: String,
    #[serde(rename = "seasons", default)]
    pub temporadas: Vec<String>,
    #[serde(rename = "occasions", default)]
    pub ocasiones: Vec<String>,
    #[serde(rename = "tags", default)]
    pub etiquetas: Vec<String>,
    #[serde(rename = "favorite", default)]
    pub favorita: bool,
    #[serde(rename = "archived", default)]
    pub archivada: bool,
    #[serde(rename = "laundryStatus", default)]
    pub lavado: EstadoLavado,
    #[serde(rename = "useCount", default)]
    pub usos: i64,
    #[serde(rename = "lastUsedAt", default)]
    pub ultimo_uso: Option<FechaHora>,
    #[serde(rename = "price", default)]
    pub precio: Option<f64>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Prenda {
    /// Texto en el que buscan los filtros (nombre, categoría, material,
    /// colores, etiquetas, temporadas y ocasiones).
    pub fn texto_busqueda(&self) -> String {
        let mut partes = vec![self.nombre.as_str(), self.categoria.as_str(), self.material.as_str()];
        for lista in [&self.colores, &self.etiquetas, &self.temporadas, &self.ocasiones] {
            partes.extend(lista.iter().map(String::as_str));
        }
        partes.join(" ")
    }

    /// Ruta relativa de la imagen pequeña (o la grande si no hay).
    pub fn ruta_miniatura(&self) -> &str {
        if self.miniatura.is_empty() {
            &self.imagen
        } else {
            &self.miniatura
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Conjunto {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "itemIds", default)]
    pub prendas: Vec<String>,
    #[serde(rename = "occasion", default)]
    pub ocasion: String,
    #[serde(rename = "tags", default)]
    pub etiquetas: Vec<String>,
    #[serde(rename = "renderImagePath", default)]
    pub render: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Un día del planificador (`WardrobePlanEntry`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiaPlanificado {
    pub id: String,
    #[serde(rename = "date")]
    pub fecha: FechaHora,
    #[serde(rename = "itemIds", default)]
    pub prendas: Vec<String>,
    #[serde(rename = "outfitId", default)]
    pub conjunto: Option<String>,
    #[serde(rename = "weather", default)]
    pub clima: Clima,
    #[serde(rename = "occasion", default)]
    pub ocasion: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Prenda de una maleta (`WardrobePackingEntry`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnMaleta {
    #[serde(rename = "itemId", default)]
    pub prenda: String,
    #[serde(rename = "quantity", default = "uno")]
    pub cantidad: i64,
    #[serde(rename = "packed", default)]
    pub preparada: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

fn uno() -> i64 {
    1
}

/// `WardrobePackingList`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Maleta {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "startDate")]
    pub inicio: FechaHora,
    #[serde(rename = "endDate")]
    pub fin: FechaHora,
    #[serde(rename = "entries", default)]
    pub prendas: Vec<EnMaleta>,
    #[serde(rename = "discardedItemIds", default)]
    pub descartadas: Vec<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Maleta {
    pub fn incluye(&self, prenda: &str) -> bool {
        self.prendas.iter().any(|e| e.prenda == prenda)
    }

    pub fn preparadas(&self) -> usize {
        self.prendas.iter().filter(|e| e.preparada).count()
    }
}

/// Prenda de un lote por importar (`WardrobeImportItem`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PrendaImportada {
    pub id: String,
    #[serde(rename = "fileName", default)]
    pub archivo: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "category", default)]
    pub categoria: String,
    #[serde(rename = "imageSha256", default)]
    pub sha: String,
    #[serde(rename = "colors", default)]
    pub colores: Vec<String>,
    #[serde(default)]
    pub material: String,
    #[serde(rename = "seasons", default)]
    pub temporadas: Vec<String>,
    #[serde(rename = "occasions", default)]
    pub ocasiones: Vec<String>,
    #[serde(rename = "tags", default)]
    pub etiquetas: Vec<String>,
    #[serde(rename = "errors", default)]
    pub errores: Vec<String>,
    #[serde(rename = "duplicateItemId", default)]
    pub duplicada: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// `WardrobeImportBatch`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LoteImportacion {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "status", default)]
    pub estado: EstadoImportacion,
    #[serde(rename = "items", default)]
    pub prendas: Vec<PrendaImportada>,
    #[serde(flatten)]
    pub extra: Extra,
}

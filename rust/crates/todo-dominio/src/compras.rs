//! Lista de deseos de Compras (`shopping.dart`). Las rutas de imagen son
//! relativas a la carpeta `shopping`.

use serde::{Deserialize, Serialize};

use crate::enumerado_texto;
use crate::fecha::FechaHora;
use crate::Extra;

enumerado_texto!(
    /// `ShoppingStatus`.
    EstadoCompra por_defecto Guardado {
    Guardado = "saved", Comparando = "comparing", Comprado = "purchased",
});

impl EstadoCompra {
    /// `ShoppingStatusLabel.label`.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Guardado => "Guardado",
            Self::Comparando => "En comparación",
            Self::Comprado => "Comprado",
        }
    }
}

/// Una opción de compra (`ShoppingOffer`): nombre del pack y su enlace.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OfertaCompra {
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "sourceUrl", default)]
    pub enlace: String,
}

/// `ShoppingItem`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArticuloCompra {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "name", default = "sin_nombre")]
    pub nombre: String,
    #[serde(rename = "category", default = "sin_categoria")]
    pub categoria: String,
    #[serde(rename = "subcategory", default)]
    pub subcategoria: String,
    #[serde(rename = "sourceUrl", default)]
    pub enlace: String,
    #[serde(rename = "retailer", default)]
    pub tienda: String,
    #[serde(rename = "notes", default)]
    pub notas: String,
    #[serde(rename = "researchNotes", default)]
    pub investigacion: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "imageSha256", default)]
    pub sha_imagen: String,
    #[serde(rename = "referencePrice", default)]
    pub precio_referencia: Option<f64>,
    #[serde(rename = "targetPrice", default)]
    pub precio_objetivo: Option<f64>,
    #[serde(rename = "priority", default)]
    pub prioritaria: bool,
    #[serde(rename = "status", default)]
    pub estado: EstadoCompra,
    #[serde(rename = "archived", default)]
    pub archivado: bool,
    #[serde(rename = "grouped", default = "verdadero")]
    pub agrupado: bool,
    #[serde(rename = "offers", default)]
    pub ofertas: Vec<OfertaCompra>,
    #[serde(rename = "createdAt")]
    pub creado: FechaHora,
    #[serde(rename = "updatedAt")]
    pub actualizado: FechaHora,
    #[serde(flatten)]
    pub extra: Extra,
}

fn sin_nombre() -> String {
    "Compra sin nombre".into()
}

fn sin_categoria() -> String {
    "Sin categoría".into()
}

fn verdadero() -> bool {
    true
}

impl ArticuloCompra {
    pub fn comprado(&self) -> bool {
        self.estado == EstadoCompra::Comprado
    }

    /// Carpeta a la que pertenece: categoría y subcategoría sin espacios.
    pub fn carpeta(&self) -> (String, String) {
        (self.categoria.clone(), self.subcategoria.trim().to_owned())
    }

    /// `shoppingImageAbsolutePath`: la miniatura si la hay.
    pub fn ruta_miniatura(&self) -> &str {
        if self.miniatura.is_empty() {
            &self.imagen
        } else {
            &self.miniatura
        }
    }
}

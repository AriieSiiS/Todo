//! Inventario de Hogar (`household.dart`).

use serde::{Deserialize, Serialize};

use crate::fecha::FechaHora;
use crate::Extra;

/// Un artículo del hogar (`HouseholdItem`). Las rutas son relativas a la
/// carpeta `household`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjetoHogar {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "category", default)]
    pub categoria: String,
    #[serde(rename = "brand", default)]
    pub marca: String,
    #[serde(rename = "model", default)]
    pub modelo: String,
    #[serde(rename = "serialNumber", default)]
    pub serie: String,
    #[serde(rename = "location", default)]
    pub ubicacion: String,
    #[serde(rename = "notes", default)]
    pub notas: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "imageSha256", default)]
    pub sha_imagen: String,
    #[serde(rename = "manualPath", default)]
    pub manual: String,
    #[serde(rename = "manualSourceUrl", default)]
    pub manual_web: String,
    #[serde(rename = "invoicePath", default)]
    pub factura: String,
    #[serde(rename = "retailer", default)]
    pub tienda: String,
    #[serde(rename = "purchaseDate", default)]
    pub compra: Option<FechaHora>,
    #[serde(rename = "warrantyUntil", default)]
    pub garantia: Option<FechaHora>,
    #[serde(rename = "price", default)]
    pub precio: Option<f64>,
    #[serde(rename = "tags", default)]
    pub etiquetas: Vec<String>,
    #[serde(rename = "archived", default)]
    pub archivado: bool,
    #[serde(rename = "createdAt")]
    pub creado: FechaHora,
    #[serde(rename = "updatedAt")]
    pub actualizado: FechaHora,
    #[serde(flatten)]
    pub extra: Extra,
}

impl ObjetoHogar {
    pub fn tiene_manual(&self) -> bool {
        !self.manual.trim().is_empty()
    }

    pub fn tiene_factura(&self) -> bool {
        !self.factura.trim().is_empty()
    }

    /// La miniatura si la hay; si no, la imagen.
    pub fn ruta_miniatura(&self) -> &str {
        if self.miniatura.is_empty() {
            &self.imagen
        } else {
            &self.miniatura
        }
    }

    /// «Marca · Modelo» sin los que faltan.
    pub fn identidad(&self) -> String {
        [self.marca.trim(), self.modelo.trim()].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>().join(" · ")
    }

    /// `_householdWebUri`: el enlace del manual si es http o https.
    pub fn manual_en_la_web(&self) -> Option<&str> {
        let enlace = self.manual_web.trim();
        let esquema = enlace.split_once(':')?.0.to_ascii_lowercase();
        (esquema == "http" || esquema == "https").then_some(enlace)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_y_escribe_igual_que_dart() {
        let json = r#"{"id":"h1","name":"Cafetera","category":"Cocina","brand":"De'Longhi","model":"EC685","serialNumber":"","location":"","notes":"","imagePath":"images/a.png","thumbnailPath":"thumbnails/a.png","imageSha256":"x","manualPath":"manuals/a.pdf","manualSourceUrl":"https://e.com/m.pdf","invoicePath":"","retailer":"","purchaseDate":null,"warrantyUntil":"2027-01-02T00:00:00.000","price":12.5,"tags":["a"],"archived":false,"createdAt":"2026-01-01T10:00:00.000","updatedAt":"2026-01-01T10:00:00.000"}"#;
        let objeto: ObjetoHogar = serde_json::from_str(json).unwrap();
        assert_eq!(objeto.identidad(), "De'Longhi · EC685");
        assert_eq!(objeto.manual_en_la_web(), Some("https://e.com/m.pdf"));
        assert!(objeto.tiene_manual() && !objeto.tiene_factura());
        let vuelta: serde_json::Value = serde_json::to_value(&objeto).unwrap();
        assert_eq!(vuelta, serde_json::from_str::<serde_json::Value>(json).unwrap());
    }
}

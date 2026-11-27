//! Categorías, proyectos y notas rápidas.

use serde::{Deserialize, Serialize};

use crate::enumerados::{EstadoNota, EstadoProyecto};
use crate::fecha::FechaHora;
use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Categoria {
    pub id: String,
    #[serde(rename = "name")]
    pub nombre: String,
    #[serde(rename = "description", default)]
    pub descripcion: String,
    /// Color ARGB de 32 bits, como `Color.toARGB32()` de Flutter.
    #[serde(rename = "colorValue", default = "color_por_defecto")]
    pub color: u32,
    /// Código del icono en la fuente MaterialIcons (o MDI).
    #[serde(rename = "iconCodePoint", default)]
    pub icono: u32,
    #[serde(rename = "active", default = "verdadero")]
    pub activa: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proyecto {
    pub id: String,
    #[serde(rename = "name")]
    pub nombre: String,
    #[serde(rename = "description", default)]
    pub descripcion: String,
    #[serde(rename = "colorValue", default = "color_por_defecto")]
    pub color: u32,
    #[serde(rename = "iconCodePoint", default)]
    pub icono: u32,
    #[serde(rename = "status", default)]
    pub estado: EstadoProyecto,
    #[serde(rename = "categoryIds", default)]
    pub categorias: Vec<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nota {
    pub id: String,
    #[serde(rename = "content", default)]
    pub contenido: String,
    #[serde(rename = "createdAt")]
    pub creada: FechaHora,
    #[serde(rename = "status", default)]
    pub estado: EstadoNota,
    #[serde(rename = "scheduledFor")]
    pub programada: Option<FechaHora>,
    pub emoji: Option<String>,
    #[serde(rename = "colorValue")]
    pub color: Option<u32>,
    #[serde(rename = "isPinned", default)]
    pub fijada: bool,
    #[serde(rename = "updatedAt")]
    pub actualizada: Option<FechaHora>,
    #[serde(rename = "categoryIds", default)]
    pub categorias: Vec<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

fn color_por_defecto() -> u32 {
    0xFF60_7A5A
}

fn verdadero() -> bool {
    true
}

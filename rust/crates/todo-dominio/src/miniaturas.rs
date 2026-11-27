//! Cajas de Miniaturas (`miniature.dart`): figuras con su avance, pinturas,
//! guía de pintura, montaje, giros de 360° y fotos propias.

use serde::{Deserialize, Serialize};

use crate::enumerado_texto;
use crate::fecha::FechaHora;
use crate::Extra;

enumerado_texto!(
    /// `MiniatureStatus`, en el orden en que avanza una figura.
    EstadoMiniatura por_defecto SinMontar {
        SinMontar = "unbuilt", Montada = "built", Imprimada = "primed", Pintando = "painting", Terminada = "painted",
    }
);

impl EstadoMiniatura {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::SinMontar => "Sin montar",
            Self::Montada => "Montada",
            Self::Imprimada => "Imprimada",
            Self::Pintando => "Pintando",
            Self::Terminada => "Terminada",
        }
    }

    /// Para un grupo de figuras.
    pub fn plural(self) -> &'static str {
        match self {
            Self::SinMontar => "Sin montar",
            Self::Montada => "Montadas",
            Self::Imprimada => "Imprimadas",
            Self::Pintando => "Pintando",
            Self::Terminada => "Terminadas",
        }
    }

    pub fn indice(self) -> usize {
        Self::TODOS.iter().position(|e| *e == self).unwrap_or(0)
    }
}

/// Una figura de la caja (`MiniatureModel`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Figura {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "status", default)]
    pub estado: EstadoMiniatura,
}

/// Pintura de la guía (`MiniaturePaint`); `color` es `#RRGGBB`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pintura {
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "kind", default)]
    pub tipo: String,
    #[serde(default)]
    pub color: String,
    #[serde(rename = "owned", default)]
    pub tengo: bool,
}

/// Paso de la guía de pintura (`MiniaturePaintStep`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PasoPintura {
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "description", default)]
    pub descripcion: String,
    #[serde(rename = "paints", default)]
    pub pinturas: Vec<String>,
    /// Fase (Montaje, Imprimación, Armadura…) para el diagrama.
    #[serde(rename = "phase", default)]
    pub fase: String,
    /// Color que deja el paso en cada zona; `*` final = metálico.
    #[serde(rename = "zones", default)]
    pub zonas: serde_json::Map<String, serde_json::Value>,
    #[serde(rename = "done", default)]
    pub hecho: bool,
}

/// Vista de 360° (`MiniatureSpin`): fotos `FF-CC.jpg` dentro de `path`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Giro {
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "path", default)]
    pub ruta: String,
    #[serde(rename = "rows", default = "uno")]
    pub filas: i64,
    #[serde(rename = "cols", default = "doce")]
    pub columnas: i64,
}

fn uno() -> i64 {
    1
}

fn doce() -> i64 {
    12
}

impl Giro {
    pub fn filas(&self) -> usize {
        self.filas.clamp(1, 20) as usize
    }

    pub fn columnas(&self) -> usize {
        self.columnas.clamp(1, 200) as usize
    }

    /// Foto de un ángulo; la `webp` es la misma sin fondo (modo oscuro).
    pub fn foto(&self, fila: usize, columna: usize, extension: &str) -> String {
        format!("{}/{:02}-{:02}.{extension}", self.ruta, fila + 1, columna + 1)
    }
}

/// Paso de montaje (`MiniatureAssemblyStep`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PasoMontaje {
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "description", default)]
    pub descripcion: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "done", default)]
    pub hecho: bool,
}

/// Foto propia (`MiniaturePhoto`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Foto {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "caption", default)]
    pub pie: String,
    #[serde(rename = "createdAt")]
    pub creada: FechaHora,
}

/// Caja o unidad (`MiniatureKit`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CajaMiniaturas {
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "game", default)]
    pub juego: String,
    #[serde(rename = "faction", default)]
    pub faccion: String,
    #[serde(rename = "note", default)]
    pub nota: String,
    #[serde(rename = "externalUrl", default)]
    pub enlace: String,
    /// Imagen de la caja, relativa a la carpeta de miniaturas.
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    /// Foto de la miniatura pintada para la portada.
    #[serde(rename = "coverPath", default)]
    pub portada: String,
    /// Imagen ancha de la cabecera de la ficha.
    #[serde(rename = "heroPath", default)]
    pub cabecera: String,
    #[serde(rename = "gallery", default)]
    pub galeria: Vec<String>,
    #[serde(rename = "spins", default)]
    pub giros: Vec<Giro>,
    #[serde(rename = "assembly", default)]
    pub montaje: Vec<PasoMontaje>,
    #[serde(rename = "models", default)]
    pub figuras: Vec<Figura>,
    #[serde(rename = "paints", default)]
    pub pinturas: Vec<Pintura>,
    #[serde(rename = "guide", default)]
    pub guia: Vec<PasoPintura>,
    #[serde(rename = "photos", default)]
    pub fotos: Vec<Foto>,
    #[serde(rename = "createdAt")]
    pub creada: FechaHora,
    #[serde(rename = "updatedAt")]
    pub actualizada: FechaHora,
    #[serde(flatten)]
    pub extra: Extra,
}

impl CajaMiniaturas {
    /// Portada: la miniatura pintada si existe; si no, la caja.
    pub fn imagen_portada(&self) -> &str {
        [&self.portada, &self.miniatura, &self.imagen].into_iter().find(|r| !r.is_empty()).map_or("", |r| r.as_str())
    }

    pub fn montaje_hecho(&self) -> usize {
        self.montaje.iter().filter(|p| p.hecho).count()
    }

    pub fn guia_hecha(&self) -> usize {
        self.guia.iter().filter(|p| p.hecho).count()
    }

    pub fn pintura(&self, nombre: &str) -> Option<&Pintura> {
        self.pinturas.iter().find(|p| p.nombre == nombre)
    }

    pub fn cuantas(&self, estado: EstadoMiniatura) -> usize {
        self.figuras.iter().filter(|f| f.estado == estado).count()
    }

    pub fn terminadas(&self) -> usize {
        self.cuantas(EstadoMiniatura::Terminada)
    }

    /// El estado más atrasado de sus figuras.
    pub fn estado(&self) -> EstadoMiniatura {
        self.figuras.iter().map(|f| f.estado).min().unwrap_or(EstadoMiniatura::SinMontar)
    }

    /// Avance de 0 a 1: cada figura suma según su estado.
    pub fn avance(&self) -> f64 {
        if self.figuras.is_empty() {
            return 0.0;
        }
        let pasos = (EstadoMiniatura::TODOS.len() - 1) as f64;
        let total: usize = self.figuras.iter().map(|f| f.estado.indice()).sum();
        total as f64 / (pasos * self.figuras.len() as f64)
    }
}

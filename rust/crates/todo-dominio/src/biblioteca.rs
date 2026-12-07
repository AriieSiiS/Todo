//! Elementos de Biblioteca (juegos, libros, pelis y series) y propósitos,
//! como `LibraryItem` y `LibraryGoal` de `todo_core`.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::enumerados::{EstadoBiblioteca, EstadoProposito, EstadoPublicacion, TipoBiblioteca, TipoMedio};
use crate::fecha::FechaHora;
use crate::Extra;

/// Ficha descriptiva común a elementos y propósitos (autor, plataforma…).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ficha {
    pub note: Option<String>,
    pub platform: Option<String>,
    pub developer: Option<String>,
    pub author: Option<String>,
    #[serde(rename = "mediaType")]
    pub medio: Option<TipoMedio>,
    #[serde(rename = "releaseYear", default, deserialize_with = "entero")]
    pub anio_salida: Option<i64>,
    /// Director, creador o, en libros, el formato «Manga».
    #[serde(rename = "creatorOrDirector")]
    pub creador: Option<String>,
    pub genre: Option<String>,
    pub format: Option<String>,
    pub duration: Option<String>,
    pub pages: Option<String>,
    pub country: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ElementoBiblioteca {
    pub id: String,
    #[serde(rename = "type", default)]
    pub tipo: TipoBiblioteca,
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "status", default)]
    pub estado: EstadoBiblioteca,
    #[serde(rename = "completedDate")]
    pub completado: Option<FechaHora>,
    #[serde(rename = "yearGroup", default, deserialize_with = "entero")]
    pub anio_grupo: Option<i64>,
    #[serde(rename = "coverUrl")]
    pub portada: Option<String>,
    #[serde(rename = "externalUrl")]
    pub enlace: Option<String>,
    #[serde(rename = "rating")]
    pub valoracion: Option<f64>,
    #[serde(flatten)]
    pub ficha: Ficha,
    #[serde(rename = "universeName")]
    pub universo: Option<String>,
    #[serde(rename = "collectionName")]
    pub saga: Option<String>,
    #[serde(rename = "collectionNumber", default, deserialize_with = "entero")]
    pub numero_saga: Option<i64>,
    #[serde(rename = "showCollectionNumber", default)]
    pub ver_numero_saga: bool,
    #[serde(rename = "rewatchCount", default, deserialize_with = "entero")]
    pub veces: Option<i64>,
    #[serde(rename = "seasonCount", default, deserialize_with = "entero")]
    pub temporadas: Option<i64>,
    #[serde(rename = "seasonNumber", default, deserialize_with = "entero", skip_serializing_if = "Option::is_none")]
    pub temporada: Option<i64>,
    #[serde(rename = "nextSeasonConfirmed", default)]
    pub nueva_temporada: bool,
    #[serde(rename = "progressCurrent", default, deserialize_with = "entero")]
    pub progreso_actual: Option<i64>,
    #[serde(rename = "progressTotal", default, deserialize_with = "entero")]
    pub progreso_total: Option<i64>,
    #[serde(rename = "progressSeason", default, deserialize_with = "entero")]
    pub progreso_temporada: Option<i64>,
    #[serde(rename = "publicationStatus")]
    pub publicacion: Option<EstadoPublicacion>,
    #[serde(rename = "linkedGoalId")]
    pub proposito: Option<String>,
    /// Lectura de KOReader (se conserva tal cual; ver `Lectura`).
    pub reading: Option<Value>,
    #[serde(rename = "readVolumes", default, skip_serializing_if = "Vec::is_empty")]
    pub tomos_leidos: Vec<i64>,
    #[serde(rename = "currentVolume", default, deserialize_with = "entero", skip_serializing_if = "Option::is_none")]
    pub tomo_actual: Option<i64>,
    #[serde(rename = "catalogKeys", default, skip_serializing_if = "Vec::is_empty")]
    pub claves_catalogo: Vec<String>,
    #[serde(rename = "activityAt", default, skip_serializing_if = "Option::is_none")]
    pub actividad: Option<FechaHora>,
    #[serde(rename = "createdAt")]
    pub creado: Option<FechaHora>,
    #[serde(rename = "updatedAt")]
    pub actualizado: Option<FechaHora>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl ElementoBiblioteca {
    /// Campo de texto que no se modela.
    pub fn texto(&self, campo: &str) -> Option<&str> {
        self.extra.get(campo).and_then(Value::as_str).filter(|t| !t.trim().is_empty())
    }

    /// Veces vista o leída (1 a 99, como `rewatchCount`).
    pub fn veces(&self) -> i64 {
        self.veces.unwrap_or(1).clamp(1, 99)
    }

    /// Año en que se completó (`yearGroup`, que se deriva de la fecha).
    pub fn anio(&self) -> Option<i32> {
        self.completado.as_ref().map(|c| chrono::Datelike::year(&c.dia())).or_else(|| {
            self.temporada.filter(|_| self.estado == EstadoBiblioteca::Completado)?;
            self.anio_grupo.and_then(|a| i32::try_from(a).ok())
        })
    }

    /// Cambia la fecha de finalización y, con ella, `yearGroup`.
    pub fn poner_completado(&mut self, fecha: Option<FechaHora>) {
        self.anio_grupo = fecha.as_ref().map(|c| i64::from(chrono::Datelike::year(&c.dia())));
        self.completado = fecha;
    }

    /// Lectura de KOReader, si la hay.
    pub fn lectura(&self) -> Option<Lectura<'_>> {
        self.reading.as_ref().filter(|v| v.is_object()).map(Lectura)
    }
}

/// Vista de solo lectura de `reading` (`LibraryReading`).
#[derive(Clone, Copy, Debug)]
pub struct Lectura<'a>(pub &'a Value);

impl<'a> Lectura<'a> {
    fn numero(&self, clave: &str) -> f64 {
        self.0.get(clave).and_then(Value::as_f64).unwrap_or(0.0)
    }

    fn cadena(&self, clave: &str) -> &'a str {
        self.0.get(clave).and_then(Value::as_str).unwrap_or("")
    }

    pub fn progreso(&self) -> f64 {
        self.numero("progress")
    }

    /// Porcentaje de 0 a 100 (`percent`).
    pub fn porcentaje(&self) -> i64 {
        ((self.progreso() * 100.0).round() as i64).clamp(0, 100)
    }

    /// Segundos desde 1970 de la última lectura (`observedAt`).
    pub fn observada(&self) -> i64 {
        self.numero("observedAt") as i64
    }

    pub fn pagina(&self) -> &'a str {
        self.cadena("page")
    }

    pub fn posicion(&self) -> &'a str {
        self.cadena("position")
    }

    pub fn capitulo(&self) -> &'a str {
        self.cadena("chapter")
    }

    pub fn paginas_totales(&self) -> i64 {
        self.numero("totalPages") as i64
    }

    pub fn unidad(&self) -> &'a str {
        match self.cadena("pageUnit") {
            "" => "unknown",
            u => u,
        }
    }

    /// `hasReaderPagination`.
    pub fn paginacion_propia(&self) -> bool {
        !self.posicion().is_empty() || matches!(self.unidad(), "screen" | "estimated_page")
    }

    /// Citas no borradas.
    pub fn citas(&self) -> Vec<&'a Value> {
        let borradas: Vec<&str> = self.0.get("deletedQuoteIds").and_then(Value::as_array).map_or(Vec::new(), |l| l.iter().filter_map(Value::as_str).collect());
        let citas = self.0.get("quotes").and_then(Value::as_array);
        citas.map_or(Vec::new(), |l| l.iter().filter(|c| c.get("id").and_then(Value::as_str).is_none_or(|id| !borradas.contains(&id))).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PropositoBiblioteca {
    pub id: String,
    #[serde(rename = "type", default)]
    pub tipo: TipoBiblioteca,
    #[serde(rename = "title", default)]
    pub titulo: String,
    #[serde(rename = "targetYear", default, deserialize_with = "entero")]
    pub anio: Option<i64>,
    #[serde(rename = "status", default)]
    pub estado: EstadoProposito,
    #[serde(rename = "isFavorite", default)]
    pub favorito: bool,
    #[serde(rename = "coverUrl")]
    pub portada: Option<String>,
    #[serde(flatten)]
    pub ficha: Ficha,
    #[serde(rename = "linkedLibraryItemId")]
    pub elemento: Option<String>,
    #[serde(rename = "seasonNumber", default, deserialize_with = "entero", skip_serializing_if = "Option::is_none")]
    pub temporada: Option<i64>,
    #[serde(rename = "createdAt")]
    pub creado: Option<FechaHora>,
    #[serde(rename = "updatedAt")]
    pub actualizado: Option<FechaHora>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Entero de un número JSON cualquiera (Dart hace `(num).toInt()`).
fn entero<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
    let valor = Option::<Value>::deserialize(d)?;
    Ok(valor.and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64))))
}

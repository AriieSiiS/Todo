//! Almacén del snapshot de Todo.
//!
//! - `archivo`: lectura y escritura atómica (temporal + renombrado), con la
//!   misma copia `.previous` que la app Flutter.
//! - `candado`: candado de escritor compatible con `todo_state.json.lock`.
//! - `escritor`: hilo único que serializa todos los guardados.
//! - `comparar`: comparación de JSON para la prueba de ida y vuelta.
//! - `gemelo`: el servidor local del gemelo 3D de la casa y sus persianas.
//! - `imagenes`: imágenes de Hogar y de Miniaturas.
//! - `recetas`: imágenes de Recetas y descargas de internet.
//! - `ropa_imagenes`: imágenes de las prendas y de los conjuntos.
//! - `ropa_lotes`: lotes de ropa que se importan desde una carpeta.
//! - `sistema`: copias, conexión Kindle y Steam, solo para consultarlos.
//! - `steam`: logros de Steam guardados por Flutter (solo lectura).
//! - `wikis`: wikis de Obsidian de las obras de Biblioteca.

pub mod archivo;
pub mod candado;
pub mod comparar;
pub mod copia;
pub mod escritor;
pub mod gemelo;
pub mod google;
pub mod imagenes;
pub mod kindle;
pub mod puente;
pub mod recetas;
pub mod ropa_imagenes;
pub mod ropa_lotes;
pub mod rutas;
pub mod sistema;
pub mod steam;
pub mod steam_red;
pub mod wikis;
pub mod wrapped;

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ErrorAlmacen {
    #[error("No se pudo leer o escribir {ruta}: {fuente}")]
    Archivo { ruta: PathBuf, fuente: std::io::Error },
    #[error("El archivo de datos no es un JSON válido de Todo: {0}")]
    Formato(#[from] serde_json::Error),
    #[error("Otro programa de Todo está escribiendo los datos. Ciérralo o espera un momento.")]
    Ocupado,
}

impl ErrorAlmacen {
    pub fn archivo(ruta: impl Into<PathBuf>, fuente: std::io::Error) -> Self {
        Self::Archivo { ruta: ruta.into(), fuente }
    }
}

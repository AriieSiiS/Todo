//! Carpetas de datos. La app en Rust usa una copia propia hasta el cambio
//! final (`Documents\Todo-rust`), nunca los datos reales de la app Flutter.

use std::path::PathBuf;

/// Carpeta de datos de la app en Rust. Se puede cambiar con `TODO_RUST_DATOS`.
pub fn carpeta_datos() -> PathBuf {
    if let Some(ruta) = std::env::var_os("TODO_RUST_DATOS") {
        return PathBuf::from(ruta);
    }
    documentos().join("Todo-rust")
}

/// La app trabaja ya con los datos reales de `Documents\Todo` (tras el cambio
/// final). Hasta entonces no programa avisos para no duplicar los de Flutter.
pub fn usa_datos_reales() -> bool {
    carpeta_datos() == documentos().join("Todo")
}

pub fn carpeta_runtime() -> PathBuf {
    carpeta_datos().join("runtime")
}

pub fn archivo_estado() -> PathBuf {
    carpeta_runtime().join("todo_state.json")
}

/// Carpeta de datos real de la app Flutter (solo para copiarla, nunca escribirla).
pub fn runtime_flutter() -> PathBuf {
    documentos().join("Todo").join("runtime")
}

/// Imágenes de Ropa que guarda la versión en Rust.
pub fn carpeta_ropa() -> PathBuf {
    carpeta_datos().join("wardrobe")
}

/// Imágenes de Ropa de la app Flutter (solo leer).
pub fn carpeta_ropa_flutter() -> PathBuf {
    documentos().join("Todo").join("wardrobe")
}

/// Ruta de una imagen de Ropa: primero la de Rust y, si no está, la de Flutter.
pub fn imagen_ropa(relativa: &str) -> Option<PathBuf> {
    archivo_de("wardrobe", relativa)
}

/// Carpeta de archivos de una sección en la versión en Rust (`miniatures`,
/// `household`…).
pub fn carpeta_rust(seccion: &str) -> PathBuf {
    carpeta_datos().join(seccion)
}

/// La misma carpeta en la app Flutter (solo leer).
pub fn carpeta_flutter(seccion: &str) -> PathBuf {
    documentos().join("Todo").join(seccion)
}

/// Archivo de una sección: primero el de Rust y, si no está, el de Flutter.
/// Las rutas absolutas o con `..` no valen (`absolutePathSync`).
pub fn archivo_de(seccion: &str, relativa: &str) -> Option<PathBuf> {
    let relativa = relativa.trim().replace('\\', "/");
    if relativa.is_empty() || relativa.starts_with('/') || relativa.contains("../") {
        return None;
    }
    [carpeta_rust(seccion), carpeta_flutter(seccion)].into_iter().map(|c| c.join(&relativa)).find(|r| r.is_file())
}

fn documentos() -> PathBuf {
    let perfil = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).unwrap_or_default();
    PathBuf::from(perfil).join("Documents")
}

/// Archivo de `assets/` del repositorio (catálogo y portadas de
/// Colecciones), como los `rootBundle` de Flutter.
pub fn recurso(relativa: &str) -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("..").join(relativa.trim_start_matches('/'))
}

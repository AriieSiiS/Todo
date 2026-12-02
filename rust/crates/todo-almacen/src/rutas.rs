//! Carpetas de datos. Desde el cambio final (2026-12-01) la app en Rust usa
//! los datos reales de `Documents\Todo`; las pruebas y `--comprobar` usan una
//! copia con `TODO_RUST_DATOS`.

use std::path::PathBuf;

/// Carpeta de datos de la app. Se puede cambiar con `TODO_RUST_DATOS`.
pub fn carpeta_datos() -> PathBuf {
    if let Some(ruta) = std::env::var_os("TODO_RUST_DATOS") {
        return PathBuf::from(ruta);
    }
    documentos().join("Todo")
}

/// La app trabaja con los datos reales de `Documents\Todo`. Con una copia
/// de pruebas no programa avisos ni hace copias completas.
pub fn usa_datos_reales() -> bool {
    carpeta_datos() == documentos().join("Todo")
}

pub fn carpeta_runtime() -> PathBuf {
    carpeta_datos().join("runtime")
}

pub fn archivo_estado() -> PathBuf {
    carpeta_runtime().join("todo_state.json")
}

/// Carpeta `runtime` de los datos reales (para hacer copias de prueba).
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

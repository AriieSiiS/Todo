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

fn documentos() -> PathBuf {
    let perfil = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).unwrap_or_default();
    PathBuf::from(perfil).join("Documents")
}

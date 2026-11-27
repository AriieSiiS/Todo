//! Prepara la copia de datos y carga el estado.

use std::path::PathBuf;

use todo_almacen::{archivo, rutas};
use todo_aplicacion::Espacio;

pub fn preparar() -> Result<(Espacio, PathBuf), String> {
    let ruta = rutas::archivo_estado();
    if !ruta.exists() {
        copiar_datos_flutter(&ruta)?;
    }
    let estado = archivo::leer(&ruta).map_err(|e| e.to_string())?;
    let espacio = match reloj_fijo() {
        Some(ahora) => Espacio::con_reloj(estado, ahora),
        None => Espacio::new(estado),
    };
    Ok((espacio, ruta))
}

/// `TODO_RUST_RELOJ=2026-11-26T20:00:00` fija la hora para comparar capturas.
fn reloj_fijo() -> Option<chrono::NaiveDateTime> {
    let texto = std::env::var("TODO_RUST_RELOJ").ok()?;
    chrono::NaiveDateTime::parse_from_str(&texto, "%Y-%m-%dT%H:%M:%S").ok()
}

fn copiar_datos_flutter(destino: &std::path::Path) -> Result<(), String> {
    let origen = rutas::runtime_flutter().join("todo_state.json");
    if let Some(carpeta) = destino.parent() {
        std::fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
    }
    std::fs::copy(&origen, destino)
        .map(|_| ())
        .map_err(|e| format!("No se pudo copiar {}: {e}", origen.display()))
}

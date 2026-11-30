//! Archivos de Wrapped: `wrapped/ajustes.json` y `wrapped/estado.json`
//! (se leen los de Flutter si la copia de Rust aún no los tiene), y los
//! datos de Steam que usa el resumen de videojuegos.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::rutas;

fn leer(ruta: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(ruta).ok()?).ok().filter(Value::is_object)
}

/// JSON de `wrapped/<nombre>`: el de Rust o, si no está, el de Flutter.
pub fn leer_archivo(nombre: &str) -> Option<Value> {
    rutas::archivo_de("wrapped", nombre).and_then(|r| leer(&r))
}

/// Ruta del archivo de la versión en Rust (donde se escribe).
pub fn ruta(nombre: &str) -> PathBuf {
    rutas::carpeta_rust("wrapped").join(nombre)
}

/// Escribe con un temporal y lo renombra.
pub fn escribir(nombre: &str, datos: &Value) -> std::io::Result<()> {
    let destino = ruta(nombre);
    if let Some(carpeta) = destino.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    let temporal = destino.with_extension("json.tmp");
    std::fs::write(&temporal, serde_json::to_string_pretty(datos).unwrap_or_default())?;
    std::fs::rename(temporal, destino)
}

/// Logros guardados por appid y minutos del plan familiar.
pub fn datos_steam() -> (HashMap<u64, Value>, HashMap<u64, f64>) {
    let mut logros = HashMap::new();
    for carpeta in [rutas::carpeta_flutter("steam_icons"), rutas::carpeta_rust("steam_icons")] {
        let Ok(lista) = std::fs::read_dir(carpeta) else { continue };
        for entrada in lista.flatten() {
            let Some(app) = entrada.file_name().to_str().and_then(|n| n.parse::<u64>().ok()) else { continue };
            if let Some(datos) = leer(&entrada.path().join("logros.json")) {
                logros.insert(app, datos);
            }
        }
    }
    let horas = rutas::archivo_de("steam", "horas_familia.json").and_then(|r| leer(&r));
    let minutos = horas
        .as_ref()
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(id, v)| Some((id.parse().ok()?, v.as_f64()?)))
        .collect();
    (logros, minutos)
}

/// Carpeta donde se guardan las imágenes y el vídeo de un Wrapped.
pub fn carpeta_descargas(anio: i32, nombre: &str) -> PathBuf {
    let perfil = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default());
    let imagenes = perfil.join("Pictures");
    let base = if imagenes.is_dir() { imagenes } else { rutas::carpeta_datos() };
    base.join("Wrapped").join(format!("{anio} · {nombre}"))
}

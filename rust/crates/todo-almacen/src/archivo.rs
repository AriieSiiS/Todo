//! Lectura y escritura atómica del snapshot.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use todo_dominio::Estado;

use crate::ErrorAlmacen;

/// Lee el snapshot. Si el principal falta o está dañado, usa `.previous`.
pub fn leer(ruta: &Path) -> Result<Estado, ErrorAlmacen> {
    match leer_exacto(ruta) {
        Ok(estado) => Ok(estado),
        Err(error) => {
            let previo = con_sufijo(ruta, ".previous");
            if previo.exists() {
                return leer_exacto(&previo);
            }
            Err(error)
        }
    }
}

fn leer_exacto(ruta: &Path) -> Result<Estado, ErrorAlmacen> {
    let texto = fs::read_to_string(ruta).map_err(|e| ErrorAlmacen::archivo(ruta, e))?;
    Ok(serde_json::from_str(&texto)?)
}

/// Convierte el estado al mismo JSON compacto que escribe Dart.
pub fn a_texto(estado: &Estado) -> Result<String, ErrorAlmacen> {
    Ok(serde_json::to_string(estado)?)
}

/// Escribe de forma atómica: temporal con `fsync`, copia `.previous` y renombrado.
pub fn escribir(ruta: &Path, estado: &Estado) -> Result<(), ErrorAlmacen> {
    let texto = a_texto(estado)?;
    escribir_texto(ruta, &texto)
}

pub fn escribir_texto(ruta: &Path, texto: &str) -> Result<(), ErrorAlmacen> {
    if let Some(carpeta) = ruta.parent() {
        fs::create_dir_all(carpeta).map_err(|e| ErrorAlmacen::archivo(carpeta, e))?;
    }
    let temporal = con_sufijo(ruta, ".tmp");
    let previo = con_sufijo(ruta, ".previous");
    con_reintentos(&temporal, || escribir_con_fsync(&temporal, texto))?;
    if ruta.exists() {
        con_reintentos(&previo, || fs::copy(ruta, &previo).map(|_| ()))?;
    }
    con_reintentos(ruta, || fs::rename(&temporal, ruta))?;
    let _ = fs::remove_file(&previo);
    Ok(())
}

fn escribir_con_fsync(ruta: &Path, texto: &str) -> std::io::Result<()> {
    let mut archivo = fs::File::create(ruta)?;
    archivo.write_all(texto.as_bytes())?;
    archivo.sync_all()
}

/// Windows bloquea a veces un archivo unos milisegundos (antivirus, copias).
fn con_reintentos(ruta: &Path, mut accion: impl FnMut() -> std::io::Result<()>) -> Result<(), ErrorAlmacen> {
    let mut ultimo = None;
    for intento in 0..6u64 {
        match accion() {
            Ok(()) => return Ok(()),
            Err(e) => ultimo = Some(e),
        }
        sleep(Duration::from_millis(40 * (intento + 1)));
    }
    let error = ultimo.unwrap_or_else(|| std::io::Error::other("sin detalle"));
    Err(ErrorAlmacen::archivo(ruta, error))
}

pub fn con_sufijo(ruta: &Path, sufijo: &str) -> PathBuf {
    let mut texto = ruta.as_os_str().to_owned();
    texto.push(sufijo);
    PathBuf::from(texto)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn escribe_y_lee_el_mismo_estado() {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join("todo_state.json");
        let estado: Estado = serde_json::from_str(r#"{"tasks":[],"darkMode":true,"otro":{"a":1}}"#).unwrap();
        escribir(&ruta, &estado).unwrap();
        escribir(&ruta, &estado).unwrap();
        assert_eq!(leer(&ruta).unwrap(), estado);
        assert!(!con_sufijo(&ruta, ".tmp").exists());
        assert!(!con_sufijo(&ruta, ".previous").exists());
    }

    #[test]
    fn si_el_principal_esta_danado_usa_el_previo() {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join("todo_state.json");
        fs::write(&ruta, "{roto").unwrap();
        fs::write(con_sufijo(&ruta, ".previous"), r#"{"darkMode":true}"#).unwrap();
        assert!(leer(&ruta).unwrap().modo_oscuro);
    }
}

//! «Crear copia ahora» (`FullBackupService.scheduleAfterAppCloses`).
//!
//! Deja lanzado `tooling/backup_todo_data_full.ps1`, que espera a que se
//! cierre la app, copia y verifica los datos en `Documents\Todo Backups`
//! (y en el disco externo), conserva las dos últimas copias y vuelve a abrir
//! la app. Quien llama guarda antes lo pendiente y cierra la app.

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};
use todo_dominio::fecha::FechaHora;

use crate::{rutas, sistema};

/// Sin ventana de consola (`CREATE_NO_WINDOW`).
#[cfg(windows)]
const SIN_VENTANA: u32 = 0x0800_0000;

pub fn programar_al_cerrar() -> Result<(), String> {
    let origen = rutas::carpeta_datos();
    if !origen.is_dir() {
        return Err(format!("No se encuentra la carpeta de datos: {}", origen.display()));
    }
    let destino = sistema::carpeta_copias();
    let estado = destino.join("last_backup_status.json");
    escribir_estado(&estado, &json!({ "status": "en_curso", "startedAt": ahora() }))?;
    let lanzado = lanzar(&origen, &destino, &estado);
    if lanzado.is_err() {
        let fallo = json!({ "status": "error", "finishedAt": ahora(), "message": "No se pudo iniciar el proceso de copia de seguridad." });
        let _ = escribir_estado(&estado, &fallo);
    }
    lanzado
}

fn lanzar(origen: &Path, destino: &Path, estado: &Path) -> Result<(), String> {
    let programa = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut orden = Command::new("powershell.exe");
    orden
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(rutas::recurso("tooling/backup_todo_data_full.ps1"))
        .arg("-SourceDirectory")
        .arg(origen)
        .arg("-DestinationRoot")
        .arg(destino)
        .args(["-WaitForProcessId", &std::process::id().to_string()])
        .arg("-RelaunchExecutable")
        .arg(programa)
        .arg("-StatusPath")
        .arg(estado);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut orden, SIN_VENTANA);
    orden.spawn().map(drop).map_err(|e| e.to_string())
}

fn ahora() -> String {
    FechaHora::local(chrono::Local::now().naive_local()).texto().to_owned()
}

/// `_writeJsonAtomically`: archivo temporal y cambio de nombre.
fn escribir_estado(ruta: &Path, valor: &Value) -> Result<(), String> {
    let carpeta = ruta.parent().ok_or("Ruta de estado sin carpeta")?;
    std::fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
    let temporal = ruta.with_extension("json.tmp");
    let texto = serde_json::to_string_pretty(valor).map_err(|e| e.to_string())?;
    std::fs::write(&temporal, texto).map_err(|e| e.to_string())?;
    std::fs::rename(&temporal, ruta).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn escribe_el_estado_entero() {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join("copias").join("last_backup_status.json");
        escribir_estado(&ruta, &json!({ "status": "en_curso", "startedAt": ahora() })).unwrap();
        escribir_estado(&ruta, &json!({ "status": "error" })).unwrap();
        let leido: Value = serde_json::from_str(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(leido, json!({ "status": "error" }));
        assert!(!ruta.with_extension("json.tmp").exists());
    }
}

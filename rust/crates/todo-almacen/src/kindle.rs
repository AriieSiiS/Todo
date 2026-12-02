//! Cambios en la conexión Kindle del agente LAN (`lan_sync_desktop_service.dart`):
//! seguir conectado con Todo cerrado, revocar un Kindle e instalar el
//! complemento de KOReader por USB.

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use crate::rutas;

/// Con la marca `kindle_enabled`, el agente atiende al Kindle aunque Todo esté cerrado.
pub fn poner_con_todo_cerrado(carpeta: &Path, activa: bool) -> std::io::Result<()> {
    let marca = carpeta.join("kindle_enabled");
    if activa {
        std::fs::create_dir_all(carpeta)?;
        std::fs::write(marca, "1")
    } else if marca.exists() {
        std::fs::remove_file(marca)
    } else {
        Ok(())
    }
}

/// Quita un dispositivo de `paired_devices.json`: ya no podrá conectarse.
pub fn revocar(carpeta: &Path, id: &str) -> std::io::Result<()> {
    let ruta = carpeta.join("paired_devices.json");
    let datos: Value = std::fs::read_to_string(&ruta).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let quedan: Vec<Value> = datos
        .get("devices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|d| d.is_object() && d.get("id").and_then(Value::as_str) != Some(id))
        .cloned()
        .collect();
    let texto = serde_json::to_string_pretty(&json!({"devices": quedan})).map_err(std::io::Error::other)?;
    std::fs::create_dir_all(carpeta)?;
    let temporal = ruta.with_extension("json.tmp");
    std::fs::write(&temporal, texto)?;
    std::fs::rename(temporal, ruta)
}

/// Copia y verifica el complemento en el Kindle montado en `raiz`
/// (`tooling/install_kindle.ps1`). Tarda: llamar fuera de la interfaz.
pub fn instalar(raiz: &Path, carpeta: &Path) -> Result<(), String> {
    let guion = rutas::recurso("tooling/install_kindle.ps1");
    if !guion.is_file() {
        return Err("Falta el instalador Kindle. Actualiza Todo.".into());
    }
    let mut orden = Command::new("powershell");
    orden.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(&guion).arg("-KindleRoot").arg(raiz).arg("-ConfigDirectory").arg(carpeta);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Sin ventana de consola (CREATE_NO_WINDOW).
        orden.creation_flags(0x0800_0000);
    }
    let salida = orden.output().map_err(|e| format!("No se pudo instalar en el Kindle: {e}"))?;
    if !salida.status.success() {
        let error = String::from_utf8_lossy(&salida.stderr);
        return Err(format!("No se pudo instalar en el Kindle: {}", error.trim()));
    }
    let informe: Value = serde_json::from_slice(&salida.stdout).unwrap_or_default();
    if informe.get("estado").and_then(Value::as_str) != Some("copiado_y_verificado") {
        return Err("La copia USB no quedó verificada.".into());
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn marca_y_revocar() {
        let dir = tempfile::tempdir().unwrap();
        poner_con_todo_cerrado(dir.path(), true).unwrap();
        assert!(dir.path().join("kindle_enabled").exists());
        poner_con_todo_cerrado(dir.path(), false).unwrap();
        assert!(!dir.path().join("kindle_enabled").exists());
        let lista = r#"{"devices":[{"id":"a","name":"Kindle"},{"id":"b","name":"Otro"}]}"#;
        std::fs::write(dir.path().join("paired_devices.json"), lista).unwrap();
        revocar(dir.path(), "a").unwrap();
        let quedan: Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join("paired_devices.json")).unwrap()).unwrap();
        assert_eq!(quedan["devices"], json!([{"id": "b", "name": "Otro"}]));
    }
}

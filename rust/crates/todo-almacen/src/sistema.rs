//! Lo que Ajustes consulta fuera del snapshot, siempre sin escribir nada:
//! las copias completas (`Documents\Todo Backups`), la conexión Kindle del
//! agente (`%LOCALAPPDATA%\Todo\lan_sync`) y el perfil de Steam guardado por
//! la app Flutter en su almacenamiento seguro (DPAPI).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// Carpeta de las copias completas (`FullBackupService.destinationRoot`).
pub fn carpeta_copias() -> PathBuf {
    let perfil = std::env::var_os("USERPROFILE").unwrap_or_default();
    PathBuf::from(perfil).join("Documents").join("Todo Backups")
}

/// La última copia verificada (`FullBackupSummary`).
#[derive(Clone, Debug, PartialEq)]
pub struct Copia {
    /// `createdAt` tal cual (ISO 8601).
    pub creada: String,
    pub archivos: u64,
    pub bytes: u64,
}

/// `FullBackupOverview`: la última copia, si hay error y si está en curso.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResumenCopias {
    pub ultima: Option<Copia>,
    pub error: Option<String>,
    /// `startedAt` de una copia en curso (el que llama decide si caducó).
    pub en_curso_desde: Option<String>,
}

/// Lee un JSON tolerando la marca BOM que añade PowerShell al guardar.
fn leer_json(ruta: &Path) -> Option<Value> {
    let bytes = std::fs::read(ruta).ok()?;
    let sin_bom = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    serde_json::from_slice(sin_bom).ok()
}

fn copia(carpeta: &Path) -> Option<Copia> {
    let manifiesto = leer_json(&carpeta.join("backup_manifest.json"))?;
    if manifiesto.get("format").and_then(Value::as_str) != Some("todo-full-backup-v1") {
        return None;
    }
    Some(Copia {
        creada: manifiesto.get("createdAt")?.as_str()?.to_owned(),
        archivos: manifiesto.get("verifiedFiles").and_then(Value::as_u64).unwrap_or(0),
        bytes: manifiesto.get("totalBytes").and_then(Value::as_u64).unwrap_or(0),
    })
}

/// `loadOverview`. La copia más reciente se elige por la fecha del manifiesto.
pub fn resumen_copias(raiz: &Path) -> ResumenCopias {
    let mut resumen = ResumenCopias::default();
    if let Ok(entradas) = std::fs::read_dir(raiz) {
        for entrada in entradas.flatten() {
            let nombre = entrada.file_name().to_string_lossy().into_owned();
            if !nombre.starts_with("Todo-completo-") || !entrada.path().is_dir() {
                continue;
            }
            if let Some(c) = copia(&entrada.path()) {
                if resumen.ultima.as_ref().is_none_or(|u| u.creada < c.creada) {
                    resumen.ultima = Some(c);
                }
            }
        }
    }
    if let Some(estado) = leer_json(&raiz.join("last_backup_status.json")) {
        match estado.get("status").and_then(Value::as_str) {
            Some("error") => {
                let mensaje = estado.get("message").and_then(Value::as_str).unwrap_or("La última copia no pudo completarse.");
                resumen.error = Some(mensaje.to_owned());
            }
            Some("en_curso") => resumen.en_curso_desde = Some(estado.get("startedAt").and_then(Value::as_str).unwrap_or_default().to_owned()),
            _ => {}
        }
    }
    resumen
}

/// Carpeta de configuración del agente LAN (`_defaultConfigDirectory`).
pub fn carpeta_agente() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(base).join("Todo").join("lan_sync")
}

/// Conexión Kindle: si sigue activa con Todo cerrado y los Kindle emparejados.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kindle {
    pub con_todo_cerrado: bool,
    /// Kindle emparejados: (id, nombre).
    pub dispositivos: Vec<(String, String)>,
}

pub fn kindle(carpeta: &Path) -> Kindle {
    let dispositivos = leer_json(&carpeta.join("paired_devices.json"))
        .and_then(|v| v.get("devices").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .iter()
        .filter(|d| d.get("id").and_then(Value::as_str).is_some_and(|id| !id.is_empty()))
        .filter(|d| d.get("profile").and_then(Value::as_str) == Some("kindle"))
        .map(|d| {
            let texto = |clave: &str, defecto: &str| d.get(clave).and_then(Value::as_str).unwrap_or(defecto).to_owned();
            (texto("id", ""), texto("name", "Android"))
        })
        .collect();
    Kindle { con_todo_cerrado: carpeta.join("kindle_enabled").exists(), dispositivos }
}

/// Lee un valor del almacenamiento seguro de la app Flutter
/// (`flutter_secure_storage.dat`, un JSON cifrado con DPAPI para el usuario).
/// Se descifra con PowerShell para no usar código inseguro; tarda un poco,
/// así que hay que llamarlo fuera del hilo de la interfaz.
pub fn secreto_flutter(clave: &str) -> Option<String> {
    let appdata = std::env::var_os("APPDATA")?;
    let archivo = PathBuf::from(appdata).join("com.example").join("todo").join("flutter_secure_storage.dat");
    if !archivo.is_file() {
        return None;
    }
    let guion = format!(
        "Add-Type -AssemblyName System.Security; $b=[IO.File]::ReadAllBytes('{}'); \
         $p=[Security.Cryptography.ProtectedData]::Unprotect($b,$null,'CurrentUser'); \
         [Console]::OutputEncoding=[Text.Encoding]::UTF8; [Text.Encoding]::UTF8.GetString($p)",
        archivo.display().to_string().replace('\'', "''")
    );
    let mut orden = Command::new("powershell");
    orden.args(["-NoProfile", "-NonInteractive", "-Command", &guion]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Sin ventana de consola (CREATE_NO_WINDOW).
        orden.creation_flags(0x0800_0000);
    }
    let salida = orden.output().ok()?;
    let mapa: Value = serde_json::from_slice(&salida.stdout).ok()?;
    mapa.get(clave)?.as_str().map(str::to_owned)
}

/// SteamID guardado por la app Flutter (`todo.steam.connection.v1`).
pub fn perfil_steam() -> Option<String> {
    let conexion: Value = serde_json::from_str(&secreto_flutter("todo.steam.connection.v1")?).ok()?;
    conexion.get("steamid")?.as_str().map(str::to_owned)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn copias_y_kindle() {
        let dir = tempfile::tempdir().unwrap();
        let vieja = dir.path().join("Todo-completo-1");
        let nueva = dir.path().join("Todo-completo-2");
        std::fs::create_dir_all(&vieja).unwrap();
        std::fs::create_dir_all(&nueva).unwrap();
        let manifiesto = |fecha: &str| format!(r#"{{"format":"todo-full-backup-v1","createdAt":"{fecha}","verifiedFiles":3,"totalBytes":2048}}"#);
        std::fs::write(vieja.join("backup_manifest.json"), manifiesto("2026-11-01T04:00:00Z")).unwrap();
        std::fs::write(nueva.join("backup_manifest.json"), manifiesto("2026-11-22T04:00:00Z")).unwrap();
        std::fs::write(dir.path().join("last_backup_status.json"), "\u{FEFF}{\"status\":\"error\",\"message\":\"Cierra Todo.\"}").unwrap();
        let r = resumen_copias(dir.path());
        assert_eq!(r.ultima.unwrap().creada, "2026-11-22T04:00:00Z");
        assert_eq!(r.error.as_deref(), Some("Cierra Todo."));

        std::fs::write(
            dir.path().join("paired_devices.json"),
            r#"{"devices":[{"id":"a","name":"Kindle KT5","profile":"kindle"},{"id":"b","name":"Móvil"},{"id":"","name":"x","profile":"kindle"}]}"#,
        )
        .unwrap();
        let k = kindle(dir.path());
        assert_eq!(k.dispositivos, vec![("a".to_owned(), "Kindle KT5".to_owned())]);
        assert!(!k.con_todo_cerrado);
    }
}

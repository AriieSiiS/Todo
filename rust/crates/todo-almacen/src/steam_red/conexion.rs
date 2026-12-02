//! La conexión de Steam (`todo.steam.connection.v1`) en el almacenamiento
//! seguro que ya usaba la app Flutter: `flutter_secure_storage.dat`, un JSON
//! cifrado con DPAPI para el usuario de Windows. Se cifra y descifra con
//! PowerShell para no usar código inseguro en Rust.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use base64::Engine;
use serde_json::{Map, Value};

const CLAVE: &str = "todo.steam.connection.v1";

fn archivo() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join("com.example").join("todo").join("flutter_secure_storage.dat"))
}

fn powershell(guion: &str) -> Command {
    let mut orden = Command::new("powershell");
    orden.args(["-NoProfile", "-NonInteractive", "-Command", guion]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Sin ventana de consola (CREATE_NO_WINDOW).
        orden.creation_flags(0x0800_0000);
    }
    orden
}

fn comillas(ruta: &std::path::Path) -> String {
    ruta.display().to_string().replace('\'', "''")
}

/// Todo el almacén descifrado (vacío si aún no existe).
fn almacen() -> Result<Map<String, Value>, String> {
    let Some(ruta) = archivo().filter(|r| r.is_file()) else { return Ok(Map::new()) };
    let guion = format!(
        "Add-Type -AssemblyName System.Security; $b=[IO.File]::ReadAllBytes('{}'); \
         $p=[Security.Cryptography.ProtectedData]::Unprotect($b,$null,'CurrentUser'); [Convert]::ToBase64String($p)",
        comillas(&ruta)
    );
    let error = || "No se pudo leer la conexión de Steam del almacenamiento seguro.".to_owned();
    let salida = powershell(&guion).output().map_err(|_| error())?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(String::from_utf8_lossy(&salida.stdout).trim()).map_err(|_| error())?;
    serde_json::from_slice(&bytes).map_err(|_| error())
}

fn guardar_almacen(mapa: &Map<String, Value>) -> Result<(), String> {
    let error = || "No se pudo guardar la conexión de Steam en el almacenamiento seguro.".to_owned();
    let ruta = archivo().ok_or_else(error)?;
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).map_err(|_| error())?;
    }
    let temporal = ruta.with_extension("dat.tmp");
    let guion = format!(
        "Add-Type -AssemblyName System.Security; $b=[Convert]::FromBase64String([Console]::In.ReadToEnd().Trim()); \
         [IO.File]::WriteAllBytes('{}', [Security.Cryptography.ProtectedData]::Protect($b,$null,'CurrentUser'))",
        comillas(&temporal)
    );
    let texto = serde_json::to_string(mapa).map_err(|_| error())?;
    let mut hijo = powershell(&guion).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().map_err(|_| error())?;
    if let Some(mut entrada) = hijo.stdin.take() {
        use std::io::Write;
        entrada.write_all(base64::engine::general_purpose::STANDARD.encode(texto).as_bytes()).map_err(|_| error())?;
    }
    let bien = hijo.wait().map_err(|_| error())?.success() && temporal.is_file();
    if !bien {
        return Err(error());
    }
    std::fs::rename(&temporal, &ruta).map_err(|_| error())
}

/// Otro secreto del almacén (p. ej. el token de sesión), si lo hay.
pub(super) fn secreto(clave: &str) -> Result<Option<String>, String> {
    Ok(almacen()?.get(clave).and_then(Value::as_str).map(str::to_owned))
}

pub(super) fn poner_secreto(clave: &str, valor: &str) -> Result<(), String> {
    let mut mapa = almacen()?;
    mapa.insert(clave.into(), Value::String(valor.to_owned()));
    guardar_almacen(&mapa)
}

/// La conexión guardada, si la hay.
pub(super) fn leer() -> Result<Option<Value>, String> {
    let Some(texto) = almacen()?.get(CLAVE).and_then(Value::as_str).map(str::to_owned) else { return Ok(None) };
    serde_json::from_str(&texto).map(Some).map_err(|_| "No se pudo leer la conexión de Steam del almacenamiento seguro.".into())
}

pub(super) fn escribir(config: &Value) -> Result<(), String> {
    let mut mapa = almacen()?;
    mapa.insert(CLAVE.into(), Value::String(config.to_string()));
    guardar_almacen(&mapa)
}

/// Borra la conexión de este PC.
pub fn desconectar() -> Result<(), String> {
    super::REVISION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    super::olvidar(None);
    let mut mapa = almacen()?;
    if mapa.remove(CLAVE).is_some() {
        guardar_almacen(&mapa).map_err(|_| "No se pudo eliminar la conexión del almacenamiento seguro.".to_owned())?;
    }
    Ok(())
}

/// SteamID guardado, si hay conexión.
pub fn perfil() -> Result<Option<String>, String> {
    Ok(leer()?.and_then(|c| c.get("steamid").and_then(Value::as_str).map(str::to_owned)))
}

/// SteamID de 17 cifras o enlace `https://steamcommunity.com/profiles/<id>`.
pub fn normalizar_perfil(texto: &str) -> Result<String, String> {
    let mut id = texto.trim();
    if let Some(resto) = id.strip_prefix("https://steamcommunity.com/profiles/") {
        id = resto.strip_suffix('/').unwrap_or(resto);
    }
    let valido = id.len() == 17 && id.starts_with("7656119") && id.chars().all(|c| c.is_ascii_digit());
    if !valido {
        return Err("Introduce el SteamID de 17 cifras o el enlace del perfil con /profiles/.".into());
    }
    Ok(id.to_owned())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn perfiles() {
        assert_eq!(normalizar_perfil(" https://steamcommunity.com/profiles/76561198000000000/ ").unwrap(), "76561198000000000");
        assert!(normalizar_perfil("https://steamcommunity.com/id/alguien").is_err());
        assert!(normalizar_perfil("12345").is_err());
    }
}

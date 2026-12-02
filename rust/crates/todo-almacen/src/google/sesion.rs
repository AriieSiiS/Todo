//! La sesión OAuth (`exportSession` / `restoreSession`): un JSON con
//! `credentials` (texto JSON del paquete `oauth2` de Dart), `email`,
//! `clientId`, `clientSecret` y `calendars`. El token de acceso se renueva
//! solo cuando caduca y la sesión se vuelve a guardar.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Map, Value};

use crate::{archivo, rutas};

/// Una renovación a la vez.
static RENOVANDO: Mutex<()> = Mutex::new(());

fn ruta() -> PathBuf {
    rutas::carpeta_runtime().join("calendar_session.json")
}

pub(super) fn leer() -> Option<Map<String, Value>> {
    let texto = std::fs::read_to_string(ruta()).ok()?;
    serde_json::from_str::<Value>(&texto).ok()?.as_object().cloned()
}

pub(super) fn guardar(sesion: &Map<String, Value>) -> Result<(), String> {
    let texto = Value::Object(sesion.clone()).to_string();
    archivo::escribir_texto(&ruta(), &texto).map_err(|_| "No se pudo guardar la sesión de Google Calendar.".to_owned())
}

pub fn hay_sesion() -> bool {
    leer().is_some()
}

/// Borra la sesión de este PC (`clearCalendarSession`).
pub fn borrar() {
    let base = ruta();
    for extra in ["", ".tmp", ".previous"] {
        let _ = std::fs::remove_file(archivo::con_sufijo(&base, extra));
    }
}

/// Credenciales de la sesión (`oauth2.Credentials`), que van como texto.
pub(super) fn credenciales(sesion: &Map<String, Value>) -> Option<Map<String, Value>> {
    let texto = sesion.get("credentials")?.as_str()?;
    serde_json::from_str::<Value>(texto).ok()?.as_object().cloned()
}

fn ahora_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// Token de acceso vigente; si ha caducado, lo renueva y guarda la sesión.
pub fn token() -> Result<String, String> {
    let _turno = RENOVANDO.lock().map_err(|_| "No se pudo leer la sesión de Google Calendar.".to_owned())?;
    let mut sesion = leer().ok_or("Conecta Google Calendar antes de sincronizar.")?;
    let mut cred = credenciales(&sesion).ok_or("Conecta Google Calendar antes de sincronizar.")?;
    let caduca = cred.get("expiration").and_then(Value::as_i64);
    let acceso = cred.get("accessToken").and_then(Value::as_str).unwrap_or_default().to_owned();
    if caduca.is_none_or(|c| c > ahora_ms()) && !acceso.is_empty() {
        return Ok(acceso);
    }
    let nuevo = renovar(&sesion, &cred)?;
    let acceso = poner_token(&mut cred, &nuevo);
    sesion.insert("credentials".into(), Value::String(Value::Object(cred).to_string()));
    guardar(&sesion)?;
    Ok(acceso)
}

fn renovar(sesion: &Map<String, Value>, cred: &Map<String, Value>) -> Result<Value, String> {
    let texto = |m: &Map<String, Value>, c: &str| m.get(c).and_then(Value::as_str).unwrap_or_default().to_owned();
    let renovacion = texto(cred, "refreshToken");
    if renovacion.is_empty() {
        return Err("Google rechazó la sesión. Desconecta y vuelve a conectar Google Calendar.".into());
    }
    let destino = cred.get("tokenEndpoint").and_then(Value::as_str).unwrap_or("https://oauth2.googleapis.com/token").to_owned();
    let (id, secreto) = (texto(sesion, "clientId"), texto(sesion, "clientSecret"));
    let mut campos = vec![("grant_type", "refresh_token"), ("refresh_token", renovacion.as_str()), ("client_id", id.as_str())];
    if !secreto.is_empty() {
        campos.push(("client_secret", secreto.as_str()));
    }
    pedir_token(&destino, &campos)
}

/// POST al punto de tokens; los errores llevan el código de Google
/// (`invalid_grant`…) para reconocerlos.
pub(super) fn pedir_token(destino: &str, campos: &[(&str, &str)]) -> Result<Value, String> {
    match ureq::post(destino).timeout(Duration::from_secs(20)).send_form(campos) {
        Ok(r) => r.into_json().map_err(|_| "Google devolvió una respuesta que no se pudo interpretar.".to_owned()),
        Err(ureq::Error::Status(_, r)) => {
            let cuerpo: Value = r.into_json().unwrap_or_default();
            let codigo = cuerpo.get("error").and_then(Value::as_str).unwrap_or("error");
            Err(super::texto_error(&format!("Google rechazó la autorización ({codigo}).")))
        }
        Err(_) => Err("No se pudo conectar con Google. Comprueba la conexión y vuelve a intentarlo.".into()),
    }
}

/// Pone en las credenciales la respuesta del punto de tokens.
pub(super) fn poner_token(cred: &mut Map<String, Value>, respuesta: &Value) -> String {
    let acceso = respuesta.get("access_token").and_then(Value::as_str).unwrap_or_default().to_owned();
    cred.insert("accessToken".into(), acceso.clone().into());
    for (de, a) in [("refresh_token", "refreshToken"), ("id_token", "idToken")] {
        if let Some(valor) = respuesta.get(de).filter(|v| v.is_string()) {
            cred.insert(a.into(), valor.clone());
        }
    }
    if let Some(alcance) = respuesta.get("scope").and_then(Value::as_str) {
        cred.insert("scopes".into(), json!(alcance.split(' ').collect::<Vec<_>>()));
    }
    let segundos = respuesta.get("expires_in").and_then(Value::as_i64).unwrap_or(3600);
    // Como `oauth2`: se da por caducado diez segundos antes.
    cred.insert("expiration".into(), json!(ahora_ms() + (segundos - 10) * 1000));
    acceso
}

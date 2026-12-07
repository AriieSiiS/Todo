//! Servidor del puente local (`agent_bridge_service.dart`).
//!
//! Escucha en `127.0.0.1` y deja el puerto y un token en
//! `runtime/agent_bridge_session.json`. El agente Kindle y el adaptador de
//! ChatGPT leen ese archivo y mandan sus órdenes aquí mientras Todo está
//! abierto; cada orden pasa a la app por un canal y se responde con lo que
//! ella diga.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use serde_json::{json, Map, Value};
use tiny_http::{Header, Method, Request, Response, Server};

const LIMITE: usize = 1_048_576;
const LIMITE_CORTO: usize = 65_536;
const ESPERA: Duration = Duration::from_secs(15);

/// Una orden recibida, con el canal por el que se contesta.
pub struct Peticion {
    pub nombre: String,
    pub argumentos: Map<String, Value>,
    pub respuesta: Sender<Salida>,
}

/// Lo que contesta la app: un resultado o un rechazo (HTTP 400).
pub enum Salida {
    Hecho(Value),
    Rechazo(String),
}

pub struct Puente {
    servidor: Arc<Server>,
    sesion: PathBuf,
    token: String,
    _candado: File,
}

impl Puente {
    /// Abre el puente; las órdenes llegan por el `Receiver`.
    pub fn iniciar(runtime: &Path) -> Result<(Self, Receiver<Peticion>), String> {
        std::fs::create_dir_all(runtime).map_err(|e| e.to_string())?;
        let sesion = runtime.join("agent_bridge_session.json");
        let candado = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(runtime.join("agent_bridge_session.json.lock"));
        let candado = candado.map_err(|e| e.to_string())?;
        if candado.try_lock().is_err() || sesion_activa(&sesion) {
            return Err("Ya hay otro Todo con el puente local abierto.".into());
        }
        let token = token()?;
        let servidor = Arc::new(Server::http("127.0.0.1:0").map_err(|e| e.to_string())?);
        let puerto = servidor.server_addr().to_ip().map(|d| d.port()).ok_or("El puente no tiene puerto.")?;
        let (envio, recepcion) = channel();
        let (hilo, clave) = (servidor.clone(), token.clone());
        std::thread::Builder::new().name("puente".into()).spawn(move || atender(&hilo, &clave, &envio)).map_err(|e| e.to_string())?;
        let datos = json!({"version": 1, "port": puerto, "token": token, "pid": std::process::id()});
        std::fs::write(&sesion, datos.to_string()).map_err(|e| e.to_string())?;
        Ok((Self { servidor, sesion, token, _candado: candado }, recepcion))
    }
}

impl Drop for Puente {
    fn drop(&mut self) {
        self.servidor.unblock();
        let nuestra = std::fs::read_to_string(&self.sesion).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
        if nuestra.is_some_and(|s| s.get("token").and_then(Value::as_str) == Some(self.token.as_str())) {
            let _ = std::fs::remove_file(&self.sesion);
        }
    }
}

/// 32 bytes al azar en base64 para URL (44 caracteres, como Dart).
fn token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(base64::engine::general_purpose::URL_SAFE.encode(bytes))
}

/// Si la sesión guardada responde, hay otro Todo con el puente abierto.
fn sesion_activa(sesion: &Path) -> bool {
    let Some(datos) = std::fs::read_to_string(sesion).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return false };
    let (Some(puerto), Some(token)) = (datos.get("port").and_then(Value::as_u64), datos.get("token").and_then(Value::as_str)) else { return false };
    if !escucha(puerto) {
        return false;
    }
    let peticion = ureq::get(&format!("http://127.0.0.1:{puerto}/health")).timeout(Duration::from_secs(1)).set("Authorization", &format!("Bearer {token}"));
    peticion.call().is_ok_and(|r| r.status() == 200)
}

/// En Windows, conectar a un puerto local cerrado tarda unos 2 s en fallar
/// (y la sesión de un Todo cerrado suele quedar en el archivo). Un Todo
/// abierto acepta la conexión al momento.
pub fn escucha(puerto: u64) -> bool {
    let Ok(puerto) = u16::try_from(puerto) else { return false };
    let direccion = std::net::SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, puerto));
    std::net::TcpStream::connect_timeout(&direccion, Duration::from_millis(50)).is_ok()
}

fn cabecera(nombre: &str, valor: &str) -> Option<Header> {
    Header::from_bytes(nombre.as_bytes(), valor.as_bytes()).ok()
}

fn leer_cabecera(peticion: &Request, nombre: &'static str) -> Option<String> {
    peticion.headers().iter().find(|h| h.field.equiv(nombre)).map(|h| h.value.to_string())
}

fn atender(servidor: &Server, token: &str, envio: &Sender<Peticion>) {
    for mut peticion in servidor.incoming_requests() {
        let (codigo, cuerpo) = responder(&mut peticion, token, envio);
        let mut respuesta = Response::from_string(cuerpo.to_string()).with_status_code(codigo);
        for (nombre, valor) in [("Content-Type", "application/json; charset=utf-8"), ("Cache-Control", "no-store"), ("X-Content-Type-Options", "nosniff")] {
            if let Some(c) = cabecera(nombre, valor) {
                respuesta.add_header(c);
            }
        }
        let _ = peticion.respond(respuesta);
    }
}

fn responder(peticion: &mut Request, token: &str, envio: &Sender<Peticion>) -> (u16, Value) {
    // Ni páginas web ni otros equipos: solo quien lea el token del disco.
    let autorizada =
        leer_cabecera(peticion, "Origin").is_none() && leer_cabecera(peticion, "Authorization").as_deref() == Some(format!("Bearer {token}").as_str());
    if !autorizada {
        return (401, json!({"error": "La conexión local no está autorizada."}));
    }
    let ruta = peticion.url().split('?').next().unwrap_or_default().to_owned();
    match (peticion.method(), ruta.as_str()) {
        (Method::Get, "/health") => (200, json!({"ready": true, "version": 1})),
        (Method::Post, "/command") => match leer_orden(peticion) {
            Ok((nombre, argumentos)) => pasar(envio, nombre, argumentos),
            Err(error) => (400, json!({"error": error})),
        },
        _ => (404, json!({"error": "La operación local no existe."})),
    }
}

fn leer_orden(peticion: &mut Request) -> Result<(String, Map<String, Value>), &'static str> {
    if !leer_cabecera(peticion, "Content-Type").is_some_and(|t| t.trim().starts_with("application/json")) {
        return Err("Se requiere una petición JSON.");
    }
    let mut bytes = Vec::new();
    peticion.as_reader().take(LIMITE as u64 + 1).read_to_end(&mut bytes).map_err(|_| "No se pudo leer la petición.")?;
    let datos: Value = serde_json::from_slice(&bytes).map_err(|_| "La petición local no tiene un formato válido.")?;
    let lectura = datos.get("name").and_then(Value::as_str) == Some("sync_kindle_book");
    if bytes.len() > LIMITE || (bytes.len() > LIMITE_CORTO && !lectura) {
        return Err("La petición supera el tamaño permitido.");
    }
    let mapa = datos.as_object().filter(|m| m.keys().all(|k| k == "name" || k == "arguments"));
    match mapa.map(|m| (m.get("name"), m.get("arguments"))) {
        Some((Some(Value::String(nombre)), Some(Value::Object(argumentos)))) => Ok((nombre.clone(), argumentos.clone())),
        _ => Err("La petición local no tiene un formato válido."),
    }
}

/// Pasa la orden a la app y espera su respuesta.
fn pasar(envio: &Sender<Peticion>, nombre: String, argumentos: Map<String, Value>) -> (u16, Value) {
    let (respuesta, recepcion) = channel();
    let fallo = (500, json!({"error": "No se pudo guardar la operación. Reintenta con el mismo request_id."}));
    if envio.send(Peticion { nombre, argumentos, respuesta }).is_err() {
        return fallo;
    }
    match recepcion.recv_timeout(ESPERA) {
        Ok(Salida::Hecho(cuerpo)) => (200, cuerpo),
        Ok(Salida::Rechazo(error)) => (400, json!({"error": error})),
        Err(_) => fallo,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn responde_solo_con_el_token_y_pasa_las_ordenes() {
        let carpeta = tempfile::tempdir().unwrap();
        let (_puente, ordenes) = Puente::iniciar(carpeta.path()).unwrap();
        std::thread::spawn(move || {
            for orden in ordenes {
                let _ = orden.respuesta.send(Salida::Hecho(json!({"name": orden.nombre})));
            }
        });
        let sesion: Value = serde_json::from_str(&std::fs::read_to_string(carpeta.path().join("agent_bridge_session.json")).unwrap()).unwrap();
        let token = sesion["token"].as_str().unwrap();
        assert_eq!(token.len(), 44);
        let url = format!("http://127.0.0.1:{}/command", sesion["port"]);
        let sin_token = ureq::post(&url).send_json(json!({"name": "get_today", "arguments": {}}));
        assert!(matches!(sin_token, Err(ureq::Error::Status(401, _))));
        let bien = ureq::post(&url).set("Authorization", &format!("Bearer {token}")).send_json(json!({"name": "get_today", "arguments": {}})).unwrap();
        assert_eq!(bien.into_json::<Value>().unwrap()["name"], "get_today");
        assert!(Puente::iniciar(carpeta.path()).is_err());
    }
}

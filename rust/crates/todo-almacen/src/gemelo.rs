//! Gemelo 3D de la casa (`home_twin_service.dart` y
//! `home_twin_web_server.dart`): un servidor HTTP en `127.0.0.1` para el
//! visor web y la posición guardada de las persianas.
//!
//! El visor (`index.html` y `scene.js`) sale de `assets/home_twin_web` del
//! repositorio; la maqueta (`house.json` y los modelos) se lee de
//! `household/twin`, primero la de Rust y si no la de Flutter. Las
//! persianas solo se escriben en la carpeta de Rust.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use serde_json::{json, Map, Value};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use crate::rutas::{archivo_de, carpeta_datos, carpeta_rust};

const SECCION: &str = "household";

/// Carpeta del visor web dentro del repositorio.
pub fn carpeta_visor() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/home_twin_web")
}

/// Imágenes que puede pedir el visor.
const IMAGENES: [&str; 16] = [
    "wallpapers/monitor_derecho_dia.png",
    "wallpapers/monitor_derecho_atardecer.png",
    "wallpapers/monitor_derecho_noche.png",
    "wallpapers/monitor_izquierdo.png",
    "weather/despejado.png",
    "weather/nublado.png",
    "weather/lluvia.png",
    "weather/tormenta.png",
    "weather/noche.png",
    "weather/panorama_despejado.png",
    "weather/panorama_nublado.png",
    "weather/panorama_tormenta.png",
    "weather/panorama_noche.png",
    "weather/panorama_madrugada.png",
    "weather/panorama_atardecer.png",
    "weather/panorama_tarde_noche.png",
];
const VIDEOS: [&str; 2] = ["wallpapers/monitor_izquierdo.mp4", "wallpapers/monitor_derecho.mp4"];

/// Servidor del visor; se para al soltarlo.
pub struct Servidor {
    servidor: Arc<Server>,
    puerto: u16,
}

impl Servidor {
    /// Escucha en un puerto libre de `127.0.0.1` con un hilo propio.
    pub fn iniciar() -> Result<Self, String> {
        let servidor = Arc::new(Server::http("127.0.0.1:0").map_err(|e| e.to_string())?);
        let puerto = servidor.server_addr().to_ip().map(|d| d.port()).ok_or("El servidor del gemelo no tiene puerto.")?;
        let hilo = servidor.clone();
        thread::Builder::new()
            .name("gemelo-web".into())
            .spawn(move || {
                for peticion in hilo.incoming_requests() {
                    responder(peticion);
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { servidor, puerto })
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.puerto)
    }
}

impl Drop for Servidor {
    fn drop(&mut self) {
        self.servidor.unblock();
    }
}

fn cabecera(nombre: &str, valor: &str) -> Option<Header> {
    Header::from_bytes(nombre.as_bytes(), valor.as_bytes()).ok()
}

fn responder(peticion: Request) {
    let ruta = peticion.url().split('?').next().unwrap_or("/").to_owned();
    let rango = peticion.headers().iter().find(|h| h.field.equiv("Range")).map(|h| h.value.to_string());
    let respuesta = if *peticion.method() != Method::Get {
        vacia(405)
    } else {
        match ruta.as_str() {
            "/" => archivo(&carpeta_visor().join("index.html"), "text/html; charset=utf-8", None),
            "/scene.js" => archivo(&carpeta_visor().join("scene.js"), "text/javascript; charset=utf-8", None),
            "/audio/catalogo.json" => archivo(&carpeta_visor().join("audio/catalogo.json"), "application/json; charset=utf-8", None),
            "/api/house" => casa(),
            r if es_audio(r) => archivo(&carpeta_visor().join(&r[1..]), "audio/ogg", rango.as_deref()),
            r if IMAGENES.contains(&&r[1..]) => archivo(&carpeta_visor().join(&r[1..]), "image/png", None),
            r if VIDEOS.contains(&&r[1..]) => archivo(&carpeta_visor().join(&r[1..]), "video/mp4", rango.as_deref()),
            r if r.starts_with("/models/") => match modelo(&r[1..]) {
                Some(ruta) => archivo(&ruta, "model/gltf-binary", None),
                None => vacia(404),
            },
            _ => vacia(404),
        }
    };
    let mut respuesta = respuesta;
    let seguridad = "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; connect-src 'self'; img-src 'self' data: blob:; media-src 'self'";
    for (nombre, valor) in [("X-Content-Type-Options", "nosniff"), ("Cache-Control", "no-store"), ("Content-Security-Policy", seguridad)] {
        if let Some(c) = cabecera(nombre, valor) {
            respuesta.add_header(c);
        }
    }
    let _ = peticion.respond(respuesta);
}

type Respuesta = Response<Box<dyn Read + Send>>;

fn vacia(codigo: u16) -> Respuesta {
    Response::new(StatusCode(codigo), Vec::new(), Box::new(std::io::empty()) as Box<dyn Read + Send>, Some(0), None)
}

/// Un archivo entero o el trozo pedido con `Range: bytes=a-b`.
fn archivo(ruta: &Path, tipo: &str, rango: Option<&str>) -> Respuesta {
    let Ok(mut f) = File::open(ruta) else { return vacia(404) };
    let largo = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mut cabeceras: Vec<Header> = [cabecera("Content-Type", tipo), cabecera("Accept-Ranges", "bytes")].into_iter().flatten().collect();
    let Some(rango) = rango else {
        return Response::new(StatusCode(200), cabeceras, Box::new(f) as Box<dyn Read + Send>, Some(largo as usize), None);
    };
    let Some((inicio, fin)) = leer_rango(rango, largo) else {
        cabeceras.extend(cabecera("Content-Range", &format!("bytes */{largo}")));
        return Response::new(StatusCode(416), cabeceras, Box::new(std::io::empty()) as Box<dyn Read + Send>, Some(0), None);
    };
    if f.seek(SeekFrom::Start(inicio)).is_err() {
        return vacia(500);
    }
    cabeceras.extend(cabecera("Content-Range", &format!("bytes {inicio}-{fin}/{largo}")));
    let trozo = fin - inicio + 1;
    Response::new(StatusCode(206), cabeceras, Box::new(f.take(trozo)) as Box<dyn Read + Send>, Some(trozo as usize), None)
}

/// `bytes=a-b`, `bytes=a-` o `bytes=-n`, como el servidor de Flutter.
fn leer_rango(texto: &str, largo: u64) -> Option<(u64, u64)> {
    let (a, b) = texto.strip_prefix("bytes=")?.split_once('-')?;
    if largo == 0 || (a.is_empty() && b.is_empty()) {
        return None;
    }
    let (inicio, fin) = if a.is_empty() {
        (largo.saturating_sub(b.parse::<u64>().ok()?), largo - 1)
    } else {
        let inicio = a.parse::<u64>().ok()?;
        let fin = if b.is_empty() { largo - 1 } else { b.parse::<u64>().ok()?.min(largo - 1) };
        (inicio, fin)
    };
    (inicio < largo && fin >= inicio).then_some((inicio, fin))
}

fn es_audio(ruta: &str) -> bool {
    let partes: Vec<&str> = ruta.trim_start_matches('/').split('/').collect();
    let nombre_valido = |n: &str| n.ends_with(".ogg") && n.chars().all(|c| c.is_ascii_alphanumeric() || "_. -".contains(c));
    match partes.as_slice() {
        ["audio", "sonidos", n] => nombre_valido(n),
        ["audio", "musica", grupo, n] => ["base", "dlc", "dreemeDLC"].contains(grupo) && nombre_valido(n),
        _ => false,
    }
}

/// `modelFile`: solo `models/<nombre>.glb`.
fn modelo(relativa: &str) -> Option<PathBuf> {
    let nombre = relativa.strip_prefix("models/")?.strip_suffix(".glb")?;
    let valido = !nombre.is_empty() && nombre.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    valido.then(|| archivo_de(SECCION, &format!("twin/{relativa}"))).flatten()
}

/// `/api/house`: la maqueta tal cual (o vacía).
fn casa() -> Respuesta {
    let texto = archivo_de(SECCION, "twin/house.json").and_then(|r| fs::read_to_string(r).ok()).unwrap_or_else(|| "{}".into());
    let cuerpo = texto.into_bytes();
    let largo = cuerpo.len();
    let cabeceras = cabecera("Content-Type", "application/json").into_iter().collect();
    Response::new(StatusCode(200), cabeceras, Box::new(std::io::Cursor::new(cuerpo)) as Box<dyn Read + Send>, Some(largo), None)
}

/// Habitaciones de la maqueta (`house.json`): ids y nombres. Vacío si no hay.
pub fn habitaciones() -> Result<Vec<(String, String)>, String> {
    let Some(ruta) = archivo_de(SECCION, "twin/house.json") else { return Ok(Vec::new()) };
    let texto = fs::read_to_string(&ruta).map_err(|e| e.to_string())?;
    let valor: Value = serde_json::from_str(&texto).map_err(|_| "El gemelo de la casa no es válido.".to_owned())?;
    let mut salida = Vec::new();
    for sala in valor.get("rooms").and_then(Value::as_array).into_iter().flatten() {
        let texto = |clave: &str| sala.get(clave).and_then(Value::as_str).unwrap_or_default().to_owned();
        let (id, nombre, modelo_sala) = (texto("id"), texto("name"), texto("modelPath"));
        if id.is_empty() || nombre.is_empty() {
            return Err("Una habitación no tiene identidad válida.".into());
        }
        if modelo(&modelo_sala).is_none() {
            return Err(format!("Falta el modelo de {nombre}."));
        }
        salida.push((id, nombre));
    }
    Ok(salida)
}

fn persianas() -> Map<String, Value> {
    let Some(ruta) = archivo_de(SECCION, "twin/window_state.json") else { return Map::new() };
    let valor: Value = fs::read_to_string(ruta).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    match valor.get("windows").and_then(Value::as_object) {
        Some(ventanas) => ventanas.iter().map(|(k, v)| (k.clone(), Value::Bool(v == &Value::Bool(true)))).collect(),
        None if valor.is_object() => [("dormitorio".to_owned(), Value::Bool(valor.get("open") == Some(&Value::Bool(true))))].into_iter().collect(),
        None => Map::new(),
    }
}

/// `loadWindowOpen`.
pub fn persiana_abierta(sala: &str) -> bool {
    persianas().get(sala) == Some(&Value::Bool(true))
}

/// `saveWindowOpen`: siempre en la carpeta de Rust.
pub fn guardar_persiana(sala: &str, abierta: bool) -> Result<(), String> {
    let mut ventanas = persianas();
    ventanas.insert(sala.to_owned(), Value::Bool(abierta));
    let ruta = carpeta_rust(SECCION).join("twin").join("window_state.json");
    if let Some(carpeta) = ruta.parent() {
        fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
    }
    let temporal = ruta.with_extension("json.tmp");
    fs::write(&temporal, json!({"schemaVersion": 2, "windows": ventanas}).to_string()).map_err(|e| e.to_string())?;
    fs::rename(&temporal, &ruta).map_err(|e| e.to_string())
}

/// Carpeta de datos del navegador del visor. La primera vez se copian de la
/// app Flutter las cookies y el almacenamiento local, que es donde el visor
/// guarda las distribuciones y los nombres; la carpeta de Flutter solo se lee.
pub fn carpeta_navegador() -> PathBuf {
    let destino = carpeta_datos().join("webview2");
    if destino.exists() {
        return destino;
    }
    let origen = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Programs/Todo/todo.exe.WebView2/EBWebView"));
    if let Some(origen) = origen.filter(|o| o.is_dir()) {
        let copia = destino.join("EBWebView");
        let _ = fs::create_dir_all(copia.join("Default"));
        let _ = fs::copy(origen.join("Local State"), copia.join("Local State"));
        for carpeta in ["Default/Network", "Default/Local Storage"] {
            copiar_carpeta(&origen.join(carpeta), &copia.join(carpeta));
        }
    }
    let _ = fs::create_dir_all(&destino);
    destino
}

/// Copia lo que se pueda (los archivos abiertos por Flutter se saltan).
fn copiar_carpeta(origen: &Path, destino: &Path) {
    let Ok(entradas) = fs::read_dir(origen) else { return };
    let _ = fs::create_dir_all(destino);
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let objetivo = destino.join(entrada.file_name());
        if ruta.is_dir() {
            copiar_carpeta(&ruta, &objetivo);
        } else {
            let _ = fs::copy(&ruta, &objetivo);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rangos_como_flutter() {
        assert_eq!(leer_rango("bytes=0-9", 100), Some((0, 9)));
        assert_eq!(leer_rango("bytes=90-", 100), Some((90, 99)));
        assert_eq!(leer_rango("bytes=-10", 100), Some((90, 99)));
        assert_eq!(leer_rango("bytes=0-500", 100), Some((0, 99)));
        assert_eq!(leer_rango("bytes=200-", 100), None);
        assert_eq!(leer_rango("bytes=-", 100), None);
    }

    #[test]
    fn solo_rutas_permitidas() {
        assert!(es_audio("/audio/sonidos/puerta 1.ogg"));
        assert!(es_audio("/audio/musica/dlc/tema.ogg"));
        assert!(!es_audio("/audio/musica/otro/tema.ogg"));
        assert!(!es_audio("/audio/sonidos/../x.ogg"));
        assert_eq!(modelo("models/../x.glb"), None);
    }
}

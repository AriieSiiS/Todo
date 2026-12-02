//! Las órdenes del Kindle: con Todo abierto van a su puente local; con
//! Todo cerrado (y la conexión en segundo plano activada) se hacen aquí,
//! en una transacción breve con el candado de escritor.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Map, Value};
use todo_almacen::archivo;
use todo_almacen::candado::Candado;
use todo_aplicacion::{puente, Espacio};

/// Solo estas órdenes llegan del Kindle.
const PERMITIDAS: [&str; 4] = ["get_kindle_agenda", "complete_kindle_group", "get_kindle_books", "sync_kindle_book"];

#[derive(Debug, PartialEq)]
pub enum Fallo {
    /// La orden no es válida: se contesta 400 con el motivo.
    Rechazada(String),
    /// Todo no está disponible: el Kindle conserva la marca y reintenta.
    NoDisponible,
}

pub struct Ordenes {
    runtime: PathBuf,
    /// Marca `kindle_enabled`: atender con Todo cerrado.
    marca: PathBuf,
    /// Una orden detrás de otra, como `KindleBridgeClient`.
    turno: Mutex<()>,
}

impl Ordenes {
    pub fn new(runtime: PathBuf, marca: PathBuf) -> Self {
        Self { runtime, marca, turno: Mutex::new(()) }
    }

    pub fn ejecutar(&self, nombre: &str, argumentos: Map<String, Value>) -> Result<Value, Fallo> {
        if !PERMITIDAS.contains(&nombre) {
            return Err(Fallo::Rechazada("La operación no está permitida.".into()));
        }
        let _turno = self.turno.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match por_el_puente(&self.runtime, nombre, &argumentos) {
            Err(Fallo::NoDisponible) if self.marca.exists() => en_segundo_plano(&self.runtime, nombre, &argumentos),
            otro => otro,
        }
    }
}

/// Manda la orden a la app abierta (`agent_bridge_session.json`).
fn por_el_puente(runtime: &Path, nombre: &str, argumentos: &Map<String, Value>) -> Result<Value, Fallo> {
    let (puerto, token) = sesion(runtime).ok_or(Fallo::NoDisponible)?;
    // Un puerto cerrado tarda ~2 s en fallar en Windows: antes se comprueba rápido.
    if !todo_almacen::puente::escucha(u64::from(puerto)) {
        return Err(Fallo::NoDisponible);
    }
    let agente = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(2)).timeout(Duration::from_secs(15)).redirects(0).build();
    let peticion = agente.post(&format!("http://127.0.0.1:{puerto}/command")).set("Authorization", &format!("Bearer {token}"));
    match peticion.send_json(json!({"name": nombre, "arguments": argumentos})) {
        Ok(respuesta) => respuesta.into_json::<Value>().map_err(|_| Fallo::NoDisponible),
        Err(ureq::Error::Status(400, respuesta)) => {
            let cuerpo: Value = respuesta.into_json().unwrap_or_default();
            Err(Fallo::Rechazada(cuerpo.get("error").and_then(Value::as_str).unwrap_or("Marca no válida.").to_owned()))
        }
        Err(_) => Err(Fallo::NoDisponible),
    }
}

/// Puerto y token de la sesión del puente, si es válida.
fn sesion(runtime: &Path) -> Option<(u16, String)> {
    let ruta = runtime.join("agent_bridge_session.json");
    if std::fs::metadata(&ruta).ok()?.len() > 4096 {
        return None;
    }
    let datos: Value = serde_json::from_str(&std::fs::read_to_string(ruta).ok()?).ok()?;
    let puerto = u16::try_from(datos.get("port")?.as_u64()?).ok().filter(|p| *p > 0)?;
    let token = datos.get("token")?.as_str().filter(|t| t.len() == 44)?;
    (datos.get("version")?.as_u64()? == 1).then(|| (puerto, token.to_owned()))
}

/// Con Todo cerrado: lee, ejecuta y guarda sin soltar el candado.
pub fn en_segundo_plano(runtime: &Path, nombre: &str, argumentos: &Map<String, Value>) -> Result<Value, Fallo> {
    let _candado = Candado::tomar(runtime, Duration::ZERO).map_err(|_| Fallo::NoDisponible)?;
    let ruta = runtime.join("todo_state.json");
    let estado = archivo::leer(&ruta).map_err(|_| Fallo::NoDisponible)?;
    let mut espacio = Espacio::new(estado);
    let respuesta = puente::ejecutar(&mut espacio, nombre, argumentos).map_err(|r| Fallo::Rechazada(r.0))?;
    if respuesta.guardar {
        archivo::escribir(&ruta, &espacio.estado).map_err(|_| Fallo::NoDisponible)?;
    }
    Ok(respuesta.cuerpo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta_con_datos() -> tempfile::TempDir {
        let carpeta = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let estado = json!({"schemaVersion": 4, "tasks": [], "libraryItems": []});
        std::fs::write(carpeta.path().join("todo_state.json"), estado.to_string()).unwrap_or_else(|e| panic!("{e}"));
        carpeta
    }

    #[test]
    fn sin_app_ni_marca_no_esta_disponible() {
        let carpeta = carpeta_con_datos();
        let ordenes = Ordenes::new(carpeta.path().to_owned(), carpeta.path().join("kindle_enabled"));
        assert_eq!(ordenes.ejecutar("get_kindle_books", Map::new()), Err(Fallo::NoDisponible));
        assert!(matches!(ordenes.ejecutar("delete_task", Map::new()), Err(Fallo::Rechazada(_))));
    }

    #[test]
    fn con_la_marca_atiende_con_todo_cerrado() {
        let carpeta = carpeta_con_datos();
        std::fs::write(carpeta.path().join("kindle_enabled"), "1").unwrap_or_else(|e| panic!("{e}"));
        let ordenes = Ordenes::new(carpeta.path().to_owned(), carpeta.path().join("kindle_enabled"));
        let libros = ordenes.ejecutar("get_kindle_books", Map::new());
        assert!(libros.is_ok(), "{libros:?}");
    }

    #[test]
    fn no_escribe_si_otro_tiene_el_candado() {
        let carpeta = carpeta_con_datos();
        let _app = Candado::tomar(carpeta.path(), Duration::ZERO).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(en_segundo_plano(carpeta.path(), "get_kindle_books", &Map::new()), Err(Fallo::NoDisponible));
    }
}

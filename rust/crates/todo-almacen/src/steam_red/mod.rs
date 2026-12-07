//! Steam por red (`steam_service.dart`): la conexión con la clave de la API,
//! la lista de juegos, los logros (que se guardan en `steam_icons\<appid>`
//! para mostrarlos sin red) y los enlaces entre fichas y juegos.
//!
//! Todo bloquea: se llama desde segundo plano, nunca desde la interfaz.

pub mod agente;
mod api;
mod conexion;
pub mod deseados;
mod logros;
pub mod vista;

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

pub use conexion::{desconectar, normalizar_perfil, perfil};
pub use logros::logros;

/// Las consultas se reutilizan diez minutos (`_ttl`).
const VIGENCIA: Duration = Duration::from_secs(600);

static CACHE: Mutex<Option<HashMap<String, (Instant, Value)>>> = Mutex::new(None);
/// Sube al conectar o desconectar: una consulta empezada antes no se guarda.
static REVISION: AtomicU64 = AtomicU64::new(0);

fn guardado(clave: &str, refrescar: bool) -> Option<Value> {
    let cache = CACHE.lock().ok()?;
    let (momento, valor) = cache.as_ref()?.get(clave)?;
    (!refrescar && momento.elapsed() < VIGENCIA).then(|| valor.clone())
}

fn guardar(clave: &str, valor: &Value) {
    if let Ok(mut cache) = CACHE.lock() {
        cache.get_or_insert_with(HashMap::new).insert(clave.to_owned(), (Instant::now(), valor.clone()));
    }
}

fn olvidar(clave: Option<&str>) {
    if let Ok(mut cache) = CACHE.lock() {
        match (cache.as_mut(), clave) {
            (Some(mapa), Some(clave)) => {
                mapa.remove(clave);
            }
            (Some(mapa), None) => mapa.clear(),
            _ => {}
        }
    }
}

fn comprobar_revision(revision: u64) -> Result<(), String> {
    if REVISION.load(Ordering::SeqCst) == revision {
        Ok(())
    } else {
        Err("La conexión de Steam ha cambiado. Repite la consulta.".into())
    }
}

/// Comprueba la clave consultando los juegos y guarda la conexión.
/// Con la clave vacía se conserva la guardada.
pub fn conectar(perfil: &str, clave: &str) -> Result<Vec<Value>, String> {
    let steamid = normalizar_perfil(perfil)?;
    let anterior = conexion::leer()?;
    let clave = if clave.trim().is_empty() {
        anterior.as_ref().and_then(|c| c.get("key")).and_then(Value::as_str).unwrap_or_default().to_owned()
    } else {
        clave.trim().to_owned()
    };
    if clave.len() != 32 || !clave.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("La clave de Steam debe contener 32 caracteres hexadecimales.".into());
    }
    let revision = REVISION.fetch_add(1, Ordering::SeqCst) + 1;
    olvidar(None);
    let mismo = anterior.as_ref().and_then(|c| c.get("steamid")).and_then(Value::as_str) == Some(steamid.as_str());
    let de_antes = |campo: &str| if mismo { anterior.as_ref().and_then(|c| c.get(campo)).cloned().unwrap_or(json!({})) } else { json!({}) };
    let config = json!({"steamid": steamid, "key": clave, "links": de_antes("links"), "linkedGames": de_antes("linkedGames")});
    let juegos = api::juegos_de(&config)?;
    comprobar_revision(revision)?;
    conexion::escribir(&config).map_err(|_| "Steam respondió, pero no se pudo guardar la clave en el almacenamiento seguro.".to_owned())?;
    guardar("games", &Value::Array(juegos.clone()));
    Ok(juegos)
}

fn requerida() -> Result<Value, String> {
    conexion::leer()?.ok_or_else(|| "Conecta Steam en Ajustes → Steam antes de consultar tus juegos.".to_owned())
}

/// Juegos de la cuenta (y los del plan familiar enlazados a mano).
pub fn juegos(refrescar: bool) -> Result<Vec<Value>, String> {
    let revision = REVISION.load(Ordering::SeqCst);
    let config = requerida()?;
    if let Some(Value::Array(lista)) = guardado("games", refrescar) {
        return Ok(lista);
    }
    let lista = api::juegos_de(&config)?;
    comprobar_revision(revision)?;
    guardar("games", &Value::Array(lista.clone()));
    Ok(lista)
}

/// `_titleKey`: minúsculas, solo letras y cifras.
fn clave_titulo(texto: &str) -> String {
    texto.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// El juego de Steam de una ficha: el enlazado o el único con el mismo título.
pub fn app_enlazada(ficha: &str, titulo: &str, juegos: &[Value]) -> Result<Option<u64>, String> {
    let config = conexion::leer()?;
    let enlazado = config.as_ref().and_then(|c| c.get("links")?.get(ficha)?.as_u64());
    if let Some(app) = enlazado.filter(|a| juegos.iter().any(|j| j.get("appid").and_then(Value::as_u64) == Some(*a))) {
        return Ok(Some(app));
    }
    let clave = clave_titulo(titulo);
    let iguales: Vec<u64> = juegos
        .iter()
        .filter(|j| clave_titulo(j.get("name").and_then(Value::as_str).unwrap_or_default()) == clave)
        .filter_map(|j| j.get("appid").and_then(Value::as_u64))
        .collect();
    Ok((iguales.len() == 1).then(|| iguales[0]))
}

fn vinculo_de(config: &Value, ficha: &str) -> Value {
    let app = config.get("links").and_then(|l| l.get(ficha)).cloned().unwrap_or(Value::Null);
    let clave_app = match &app {
        Value::Number(n) => n.to_string(),
        _ => "null".to_owned(),
    };
    let nombre = config.get("linkedGames").and_then(|g| g.get(&clave_app)).and_then(|g| g.get("name")).cloned().unwrap_or(Value::Null);
    let base = json!({"steamid": config.get("steamid").cloned().unwrap_or(Value::Null), "item_id": ficha, "appid": app, "name": nombre});
    let version = format!("{:x}", Sha256::digest(base.to_string().as_bytes()));
    json!({"item_id": ficha, "appid": app, "name": nombre, "link_version": version})
}

/// Fichas enlazadas con un juego de Steam en la conexión guardada.
pub fn enlaces_guardados() -> Result<Vec<(String, u64)>, String> {
    let config = conexion::leer()?;
    let enlaces = config.as_ref().and_then(|c| c.get("links")?.as_object().cloned()).unwrap_or_default();
    Ok(enlaces.into_iter().filter_map(|(ficha, app)| Some((ficha, app.as_u64()?))).collect())
}

/// Enlace de una ficha con su juego (`binding`).
pub fn vinculo(ficha: &str) -> Result<Value, String> {
    Ok(vinculo_de(&requerida()?, ficha))
}

/// Enlaza una ficha con un juego de Steam (`link`).
pub fn enlazar(ficha: &str, app: u64, titulo: &str, version: Option<&str>) -> Result<(), String> {
    let revision = REVISION.load(Ordering::SeqCst);
    let config = requerida()?;
    if version.is_some_and(|v| Some(v) != vinculo_de(&config, ficha).get("link_version").and_then(Value::as_str)) {
        return Err("El vínculo de Steam cambió desde la consulta. Vuelve a consultarlo.".into());
    }
    let juego = juegos(false)?.into_iter().find(|j| j.get("appid").and_then(Value::as_u64) == Some(app));
    let nombre = match (&juego, titulo.trim()) {
        (_, t) if !t.is_empty() => Value::String(t.to_owned()),
        (Some(j), _) => j.get("name").cloned().unwrap_or(Value::Null),
        (None, _) => Value::Null,
    };
    let nombre = if juego.is_none() { verificar_sin_juego(app, nombre)? } else { nombre };
    let mut nueva = config.clone();
    if let Some(mapa) = nueva.as_object_mut() {
        insertar(mapa, "links", ficha, json!(app));
        insertar(mapa, "linkedGames", &app.to_string(), json!({"appid": app, "name": nombre}));
    }
    comprobar_revision(revision)?;
    conexion::escribir(&nueva)?;
    olvidar(Some("games"));
    olvidar(Some(&format!("app:{app}")));
    Ok(())
}

/// Un juego que no es de la cuenta (plan familiar) solo se enlaza si Steam
/// deja ver tus logros de él.
fn verificar_sin_juego(app: u64, nombre: Value) -> Result<Value, String> {
    let datos = logros(app, false)?;
    let lista = datos.get("achievements").and_then(Value::as_array).cloned().unwrap_or_default();
    if lista.is_empty() || !lista.iter().any(|l| !l.get("unlocked").is_none_or(Value::is_null)) {
        return Err("Steam no permite verificar tus logros para enlazar este juego.".into());
    }
    Ok(if nombre.is_null() { datos.get("name").cloned().unwrap_or(Value::Null) } else { nombre })
}

fn insertar(mapa: &mut Map<String, Value>, campo: &str, clave: &str, valor: Value) {
    let interior = mapa.entry(campo).or_insert_with(|| json!({}));
    if !interior.is_object() {
        *interior = json!({});
    }
    if let Some(interior) = interior.as_object_mut() {
        interior.insert(clave.to_owned(), valor);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Con la cuenta real: `cargo test -p todo-almacen steam_real -- --ignored --nocapture`.
    #[test]
    #[ignore = "usa la red y la cuenta de Steam guardada"]
    fn steam_real() {
        let inicio = Instant::now();
        let lista = juegos(true).unwrap();
        println!("juegos: {} en {:?}", lista.len(), inicio.elapsed());
        let config = conexion::leer().unwrap().unwrap();
        let app = config["links"].as_object().unwrap().values().find_map(Value::as_u64).unwrap();
        let inicio = Instant::now();
        let datos = logros(app, true).unwrap();
        println!("logros de {}: {} de {} en {:?}", datos["name"], datos["unlocked"], datos["total"], inicio.elapsed());
        let con_icono = datos["achievements"].as_array().unwrap().iter().filter(|l| l.get("icon_path").is_some()).count();
        println!("con icono local: {con_icono}");
    }
}

//! Agente local de Todo para el Kindle (sustituye a `todo_lan_agent` de
//! Dart). Escucha por HTTPS en la red de casa con el certificado que ya
//! conoce el Kindle; con Todo abierto le pasa las órdenes a su puente y,
//! con Todo cerrado, las hace él mismo si la conexión en segundo plano está
//! activada.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autorizacion;
mod estado;
mod http;
mod lore;
mod ordenes;
mod rutas;

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use native_tls::{Identity, Protocol, TlsAcceptor};
use serde_json::Value;

use crate::ordenes::Ordenes;
use crate::rutas::Agente;

const PUERTO: u16 = 47_832;
/// Tiempo máximo de cada lectura o escritura con el Kindle.
const ESPERA: Duration = Duration::from_secs(10);

fn main() {
    let carpeta = carpeta_agente();
    let escucha = match TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], PUERTO))) {
        Ok(escucha) => escucha,
        // Ya hay un agente con el puerto: ese sigue atendiendo.
        Err(_) => return,
    };
    match preparar(&carpeta) {
        Ok((agente, tls, huella)) => servir(&escucha, &Arc::new(agente), &Arc::new(tls), &carpeta, &huella),
        Err(error) => estado::apuntar_error(&carpeta, "startup_error.json", "arranque", &error),
    }
}

/// `%LOCALAPPDATA%\Todo\lan_sync`.
fn carpeta_agente() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map_or_else(|| PathBuf::from("."), PathBuf::from);
    base.join("Todo").join("lan_sync")
}

fn leer_json(ruta: &Path) -> Result<Value, String> {
    let texto = std::fs::read_to_string(ruta).map_err(|e| format!("No se pudo leer {}: {e}", ruta.display()))?;
    serde_json::from_str(&texto).map_err(|e| format!("{} no es válido: {e}", ruta.display()))
}

fn preparar(carpeta: &Path) -> Result<(Agente, TlsAcceptor, String), String> {
    let identidad = leer_json(&carpeta.join("identity.json"))?;
    let id_servidor = identidad.get("serverId").and_then(Value::as_str).ok_or("Falta el identificador del agente.")?.to_owned();
    let (tls, huella) = certificado(carpeta)?;
    let ordenes = Ordenes::new(todo_almacen::rutas::carpeta_runtime(), carpeta.join("kindle_enabled"));
    let agente = Agente { id_servidor, dispositivos: carpeta.join("paired_devices.json"), lore: carpeta.join("kindle_lore.json"), ordenes };
    Ok((agente, tls, huella))
}

/// El certificado aprovisionado por `provision_lan_sync_certificate.ps1`:
/// el Kindle solo se fía de su huella exacta.
fn certificado(carpeta: &Path) -> Result<(TlsAcceptor, String), String> {
    let datos = leer_json(&carpeta.join("certificate.json"))?;
    let texto = |clave: &str| datos.get(clave).and_then(Value::as_str).map(str::to_owned).ok_or(format!("Falta {clave} en certificate.json."));
    let pfx = std::fs::read(texto("pfxPath")?).map_err(|e| format!("No se pudo leer el certificado: {e}"))?;
    let identidad = Identity::from_pkcs12(&pfx, &texto("pfxPassword")?).map_err(|e| e.to_string())?;
    let tls = TlsAcceptor::builder(identidad).min_protocol_version(Some(Protocol::Tlsv12)).build().map_err(|e| e.to_string())?;
    Ok((tls, texto("fingerprintSha256")?))
}

/// Atiende cada conexión en su hilo y publica el estado cada minuto.
fn servir(escucha: &TcpListener, agente: &Arc<Agente>, tls: &Arc<TlsAcceptor>, carpeta: &Path, huella: &str) {
    estado::publicar(carpeta, &agente.id_servidor, PUERTO, huella);
    let (carpeta_estado, id, huella_estado) = (carpeta.to_owned(), agente.id_servidor.clone(), huella.to_owned());
    let _ = std::thread::Builder::new().name("estado".into()).spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        estado::publicar(&carpeta_estado, &id, PUERTO, &huella_estado);
    });
    for conexion in escucha.incoming().flatten() {
        let (agente, tls, carpeta) = (agente.clone(), tls.clone(), carpeta.to_owned());
        let _ = std::thread::Builder::new().name("kindle".into()).spawn(move || {
            if let Err(error) = atender(conexion, &agente, &tls) {
                estado::apuntar_error(&carpeta, "runtime_error.json", "conexion", &error);
            }
        });
    }
}

fn atender(conexion: TcpStream, agente: &Agente, tls: &TlsAcceptor) -> Result<(), String> {
    let remoto = conexion.peer_addr().map_err(|e| e.to_string())?.ip();
    conexion.set_read_timeout(Some(ESPERA)).map_err(|e| e.to_string())?;
    conexion.set_write_timeout(Some(ESPERA)).map_err(|e| e.to_string())?;
    let mut cifrada = tls.accept(conexion).map_err(|e| format!("TLS: {e}"))?;
    let Some(peticion) = http::leer(&mut cifrada) else { return Ok(()) };
    let respuesta = agente.atender(&peticion, remoto);
    http::escribir(&mut cifrada, &respuesta).map_err(|e| e.to_string())?;
    let _ = cifrada.shutdown();
    Ok(())
}

//! Lo que el agente deja escrito para Todo y para instalar el Kindle:
//! `status.json` (direcciones, puerto y huella del certificado) y los
//! errores (`startup_error.json`, `runtime_error.json`).

use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;

use chrono::Utc;
use serde_json::{json, Value};

use crate::autorizacion::red_privada;
use crate::rutas::PROTOCOLO;

/// Direcciones IPv4 de la red de casa de este PC.
pub fn direcciones() -> Vec<Ipv4Addr> {
    let interfaces = if_addrs::get_if_addrs().unwrap_or_default();
    interfaces
        .into_iter()
        .filter(|i| !i.is_loopback())
        .filter_map(|i| match i.ip() {
            IpAddr::V4(v4) if red_privada(IpAddr::V4(v4)) => Some(v4),
            _ => None,
        })
        .collect()
}

pub fn publicar(carpeta: &Path, id_servidor: &str, puerto: u16, huella: &str) {
    let direcciones: Vec<String> = direcciones().iter().map(ToString::to_string).collect();
    let punto = direcciones.first().map_or(String::new(), |d| format!("https://{d}:{puerto}"));
    let estado = json!({
        "running": true,
        "protocolVersion": PROTOCOLO,
        "serverId": id_servidor,
        "port": puerto,
        "addresses": direcciones,
        "endpoint": punto,
        "certificateFingerprint": huella,
        "agent": "rust",
        "updatedAt": Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, true),
    });
    escribir_json(&carpeta.join("status.json"), &estado);
}

/// Guarda un error para diagnosticarlo (sin parar el agente).
pub fn apuntar_error(carpeta: &Path, archivo: &str, fase: &str, error: &str) {
    let datos = json!({
        "at": Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, true),
        "pid": std::process::id(),
        "phase": fase,
        "error": error,
    });
    escribir_json(&carpeta.join(archivo), &datos);
}

/// Temporal y renombrado, para que nadie lea un archivo a medias.
pub fn escribir_json(ruta: &Path, datos: &Value) {
    let Ok(texto) = serde_json::to_string_pretty(datos) else { return };
    if let Some(carpeta) = ruta.parent() {
        let _ = std::fs::create_dir_all(carpeta);
    }
    let temporal = ruta.with_extension("json.tmp");
    if std::fs::write(&temporal, texto).is_ok() {
        let _ = std::fs::rename(&temporal, ruta);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn publica_puerto_y_huella() {
        let carpeta = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        publicar(carpeta.path(), "id", 47_832, "abc");
        let texto = std::fs::read_to_string(carpeta.path().join("status.json")).unwrap_or_default();
        let estado: Value = serde_json::from_str(&texto).unwrap_or_default();
        assert_eq!(estado["port"], 47_832);
        assert_eq!(estado["certificateFingerprint"], "abc");
        assert_eq!(estado["running"], true);
    }
}

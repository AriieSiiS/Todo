//! Quién puede hablar con el agente: solo la red de casa y los Kindle
//! emparejados (`paired_devices.json`, con el resumen SHA-256 del token).

use std::net::IpAddr;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// Red local, como `isPrivateAddress` de Dart.
pub fn red_privada(direccion: IpAddr) -> bool {
    match direccion {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            v4.is_loopback() || a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168) || (a == 169 && b == 254)
        }
        IpAddr::V6(v6) => v6.is_loopback() || (v6.octets()[0] & 0xfe) == 0xfc,
    }
}

/// El token de `Authorization: Bearer …` es de un Kindle emparejado.
pub fn kindle_autorizado(cabecera: Option<&str>, dispositivos: &Path) -> bool {
    let Some(token) = cabecera.and_then(|c| c.strip_prefix("Bearer ")) else { return false };
    let resumen = format!("{:x}", Sha256::digest(token.as_bytes()));
    let datos: Value = std::fs::read_to_string(dispositivos).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let lista = datos.get("devices").and_then(Value::as_array).cloned().unwrap_or_default();
    lista.iter().any(|d| {
        let perfil = d.get("profile").and_then(Value::as_str).unwrap_or("android");
        perfil == "kindle" && iguales(d.get("tokenHash").and_then(Value::as_str).unwrap_or_default(), &resumen)
    })
}

/// Compara sin cortar en la primera diferencia.
fn iguales(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diferencia = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        diferencia |= usize::from(a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0));
    }
    diferencia == 0
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_redes_de_casa() {
        for (ip, privada) in [("192.168.1.5", true), ("10.0.0.1", true), ("172.20.1.1", true), ("172.32.0.1", false), ("8.8.8.8", false), ("127.0.0.1", true)] {
            assert_eq!(red_privada(ip.parse().unwrap_or(IpAddr::from([0, 0, 0, 0]))), privada, "{ip}");
        }
    }

    #[test]
    fn solo_tokens_de_kindle() {
        let carpeta = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let ruta = carpeta.path().join("paired_devices.json");
        let resumen = |t: &str| format!("{:x}", Sha256::digest(t.as_bytes()));
        let datos = serde_json::json!({"devices": [
            {"id": "a", "tokenHash": resumen("android")},
            {"id": "k", "profile": "kindle", "tokenHash": resumen("kindle")}
        ]});
        std::fs::write(&ruta, datos.to_string()).unwrap_or_else(|e| panic!("{e}"));
        assert!(kindle_autorizado(Some("Bearer kindle"), &ruta));
        assert!(!kindle_autorizado(Some("Bearer android"), &ruta));
        assert!(!kindle_autorizado(Some("kindle"), &ruta));
        assert!(!kindle_autorizado(None, &ruta));
    }
}

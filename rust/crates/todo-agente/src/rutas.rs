//! Las rutas que atiende el agente (`KindleGateway` y `/v1/health`).

use std::net::IpAddr;
use std::path::PathBuf;

use serde_json::{json, Map, Value};

use crate::autorizacion::{kindle_autorizado, red_privada};
use crate::http::{Peticion, Respuesta};
use crate::ordenes::{Fallo, Ordenes};

pub const PROTOCOLO: u64 = 1;
const NO_DISPONIBLE: &str = "Todo no está disponible. Conserva la marca y reintenta con el mismo identificador.";

pub struct Agente {
    pub id_servidor: String,
    pub dispositivos: PathBuf,
    pub lore: PathBuf,
    pub ordenes: Ordenes,
}

impl Agente {
    pub fn atender(&self, peticion: &Peticion, remoto: IpAddr) -> Respuesta {
        if !red_privada(remoto) {
            return Respuesta::error(403, "red_no_permitida");
        }
        if peticion.ruta.starts_with("/v1/kindle/") {
            return self.kindle(peticion).unwrap_or_else(|fallo| match fallo {
                Fallo::Rechazada(texto) => Respuesta::error(400, &texto),
                Fallo::NoDisponible => Respuesta::error(503, NO_DISPONIBLE),
            });
        }
        if peticion.metodo == "GET" && peticion.ruta == "/v1/health" {
            return Respuesta::json(200, json!({"protocolVersion": PROTOCOLO, "serverId": self.id_servidor, "service": "Todo"}));
        }
        Respuesta::error(404, "ruta_no_encontrada")
    }

    fn kindle(&self, peticion: &Peticion) -> Result<Respuesta, Fallo> {
        if peticion.cabecera("Origin").is_some() || !kindle_autorizado(peticion.cabecera("Authorization"), &self.dispositivos) {
            return Ok(Respuesta::error(401, "La conexión Kindle no está autorizada."));
        }
        match (peticion.metodo.as_str(), peticion.ruta.as_str()) {
            ("GET", "/v1/kindle/agenda") => self.agenda(peticion),
            ("GET", "/v1/kindle/books") if peticion.consulta.is_none() => self.orden("get_kindle_books", Map::new()),
            ("GET", "/v1/kindle/lore") => self.lore(peticion),
            ("POST", "/v1/kindle/completions") => self.marcas(peticion, "complete_kindle_group", 65_536),
            ("POST", "/v1/kindle/reading") => self.marcas(peticion, "sync_kindle_book", crate::http::MAX_CUERPO),
            _ => Ok(Respuesta::error(404, "La operación Kindle no existe.")),
        }
    }

    fn orden(&self, nombre: &str, argumentos: Map<String, Value>) -> Result<Respuesta, Fallo> {
        let cuerpo = self.ordenes.ejecutar(nombre, argumentos)?;
        let codigo = if cuerpo.get("status").and_then(Value::as_str) == Some("conflict") { 409 } else { 200 };
        Ok(Respuesta::json(codigo, cuerpo))
    }

    /// Solo admite `start_date`, una vez.
    fn agenda(&self, peticion: &Peticion) -> Result<Respuesta, Fallo> {
        let parametros = peticion.parametros();
        if parametros.len() > 1 || parametros.iter().any(|(clave, _)| clave != "start_date") {
            return Err(Fallo::Rechazada("Los parámetros de la agenda no son válidos.".into()));
        }
        let argumentos = parametros.into_iter().map(|(clave, valor)| (clave, Value::String(valor))).collect();
        self.orden("get_kindle_agenda", argumentos)
    }

    /// Solo admite `revision` con 64 cifras hexadecimales.
    fn lore(&self, peticion: &Peticion) -> Result<Respuesta, Fallo> {
        let parametros = peticion.parametros();
        let revision = match parametros.as_slice() {
            [] if peticion.consulta.is_none() => None,
            [(clave, valor)] if clave == "revision" && valor.len() == 64 && valor.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) => {
                Some(valor.as_str())
            }
            _ => return Err(Fallo::Rechazada("La revisión del diccionario no es válida.".into())),
        };
        crate::lore::catalogo(&self.lore, revision).map(|c| Respuesta::json(200, c)).map_err(|_| Fallo::NoDisponible)
    }

    fn marcas(&self, peticion: &Peticion, nombre: &str, limite: usize) -> Result<Respuesta, Fallo> {
        let json = peticion.cabecera("Content-Type").is_some_and(|t| t.split(';').next().is_some_and(|m| m.trim().eq_ignore_ascii_case("application/json")));
        if !json || peticion.consulta.is_some() {
            return Err(Fallo::Rechazada("Se esperaba un grupo de marcas JSON.".into()));
        }
        if peticion.demasiado_grande || peticion.cuerpo.len() > limite {
            return Err(Fallo::Rechazada("El grupo es demasiado grande.".into()));
        }
        match serde_json::from_slice::<Value>(&peticion.cuerpo) {
            Ok(Value::Object(grupo)) => self.orden(nombre, grupo),
            _ => Err(Fallo::Rechazada("El grupo no es válido.".into())),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use sha2::{Digest, Sha256};

    fn agente(carpeta: &std::path::Path) -> Agente {
        let resumen = |t: &str| format!("{:x}", Sha256::digest(t.as_bytes()));
        let dispositivos = json!({"devices": [{"id": "a", "tokenHash": resumen("android")}, {"id": "k", "profile": "kindle", "tokenHash": resumen("kindle")}]});
        let ruta = carpeta.join("paired_devices.json");
        std::fs::write(&ruta, dispositivos.to_string()).unwrap_or_else(|e| panic!("{e}"));
        let ordenes = Ordenes::new(carpeta.to_owned(), carpeta.join("kindle_enabled"));
        Agente { id_servidor: "id".into(), dispositivos: ruta, lore: carpeta.join("kindle_lore.json"), ordenes }
    }

    fn pedir(agente: &Agente, metodo: &str, destino: &str, token: &str) -> u16 {
        let (ruta, consulta) = destino.split_once('?').map_or((destino, None), |(r, c)| (r, Some(c.to_owned())));
        let cabeceras = vec![("Authorization".to_owned(), format!("Bearer {token}")), ("Content-Type".to_owned(), "application/json".to_owned())];
        let peticion = Peticion { metodo: metodo.into(), ruta: ruta.into(), consulta, cabeceras, cuerpo: b"{}".to_vec(), demasiado_grande: false };
        agente.atender(&peticion, IpAddr::from([192, 168, 1, 20])).codigo
    }

    #[test]
    fn solo_el_kindle_y_con_parametros_validos() {
        let carpeta = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let agente = agente(carpeta.path());
        assert_eq!(pedir(&agente, "GET", "/v1/kindle/agenda", "android"), 401);
        assert_eq!(pedir(&agente, "GET", "/v1/kindle/agenda?name=delete_task", "kindle"), 400);
        assert_eq!(pedir(&agente, "GET", "/v1/kindle/lore?archivo=privado", "kindle"), 400);
        assert_eq!(pedir(&agente, "GET", "/v1/kindle/lore?revision=2", "kindle"), 400);
        assert_eq!(pedir(&agente, "GET", "/v1/kindle/lore", "kindle"), 200);
        assert_eq!(pedir(&agente, "GET", "/v1/kindle/books", "kindle"), 503);
        assert_eq!(pedir(&agente, "DELETE", "/v1/kindle/books", "kindle"), 404);
        assert_eq!(pedir(&agente, "GET", "/v1/health", ""), 200);
    }

    #[test]
    fn fuera_de_casa_no() {
        let carpeta = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let peticion = Peticion { metodo: "GET".into(), ruta: "/v1/health".into(), ..Peticion::default() };
        assert_eq!(agente(carpeta.path()).atender(&peticion, IpAddr::from([8, 8, 8, 8])).codigo, 403);
    }
}

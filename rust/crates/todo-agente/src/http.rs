//! HTTP/1.1 mínimo sobre la conexión cifrada: una petición por conexión
//! (el Kindle manda siempre `Connection: close`), cabeceras y cuerpo con
//! límites, y respuestas JSON.

use std::io::{Read, Write};

use serde_json::Value;

/// Tamaño máximo de las cabeceras.
const MAX_CABECERAS: usize = 16 * 1024;
/// Cuerpo más grande aceptado (lecturas del Kindle).
pub const MAX_CUERPO: usize = 1024 * 1024;

#[derive(Debug, Default)]
pub struct Peticion {
    pub metodo: String,
    /// Ruta sin la consulta.
    pub ruta: String,
    /// Parámetros de la consulta, en orden y sin decodificar repetidos.
    pub consulta: Option<String>,
    pub cabeceras: Vec<(String, String)>,
    pub cuerpo: Vec<u8>,
    /// El cuerpo pasaba de `MAX_CUERPO` y no se ha guardado.
    pub demasiado_grande: bool,
}

impl Peticion {
    pub fn cabecera(&self, nombre: &str) -> Option<&str> {
        self.cabeceras.iter().find(|(n, _)| n.eq_ignore_ascii_case(nombre)).map(|(_, v)| v.as_str())
    }

    /// `(clave, valor)` decodificados de la consulta.
    pub fn parametros(&self) -> Vec<(String, String)> {
        let Some(consulta) = &self.consulta else { return Vec::new() };
        consulta
            .split('&')
            .filter(|p| !p.is_empty())
            .map(|p| {
                let (clave, valor) = p.split_once('=').unwrap_or((p, ""));
                (decodificar(clave), decodificar(valor))
            })
            .collect()
    }
}

/// `%XX` y `+` de una consulta.
fn decodificar(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut salida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(valor)) => {
                salida.push(valor);
                i += 3;
            }
            (b'+', _) => {
                salida.push(b' ');
                i += 1;
            }
            (otro, _) => {
                salida.push(otro);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&salida).into_owned()
}

/// Lee una petición entera. `None` si la conexión no trae una petición válida.
pub fn leer(conexion: &mut impl Read) -> Option<Peticion> {
    let (mut peticion, sobrante) = leer_cabeceras(conexion)?;
    let largo: usize = peticion.cabecera("Content-Length").map_or(Some(0), |v| v.trim().parse().ok())?;
    if largo > MAX_CUERPO {
        peticion.demasiado_grande = true;
        return Some(peticion);
    }
    let mut cuerpo = sobrante;
    cuerpo.truncate(largo);
    let mut resto = vec![0; largo - cuerpo.len()];
    conexion.read_exact(&mut resto).ok()?;
    cuerpo.extend_from_slice(&resto);
    peticion.cuerpo = cuerpo;
    Some(peticion)
}

/// Cabeceras y lo que ya se haya leído del cuerpo.
fn leer_cabeceras(conexion: &mut impl Read) -> Option<(Peticion, Vec<u8>)> {
    let mut leido = Vec::new();
    let mut trozo = [0u8; 4096];
    loop {
        let n = conexion.read(&mut trozo).ok()?;
        if n == 0 {
            return None;
        }
        leido.extend_from_slice(&trozo[..n]);
        if let Some(fin) = interpretar(&leido) {
            let sobrante = leido.split_off(fin.1);
            return Some((fin.0, sobrante));
        }
        if leido.len() > MAX_CABECERAS {
            return None;
        }
    }
}

/// La petición y dónde acaban sus cabeceras, si ya están completas.
fn interpretar(bytes: &[u8]) -> Option<(Peticion, usize)> {
    let mut cabeceras = [httparse::EMPTY_HEADER; 32];
    let mut analisis = httparse::Request::new(&mut cabeceras);
    let httparse::Status::Complete(fin) = analisis.parse(bytes).ok()? else { return None };
    let destino = analisis.path?;
    let (ruta, consulta) = match destino.split_once('?') {
        Some((r, c)) => (r.to_owned(), Some(c.to_owned())),
        None => (destino.to_owned(), None),
    };
    let cabeceras = analisis.headers.iter().map(|c| (c.name.to_owned(), String::from_utf8_lossy(c.value).into_owned())).collect();
    let peticion = Peticion { metodo: analisis.method?.to_owned(), ruta, consulta, cabeceras, ..Peticion::default() };
    Some((peticion, fin))
}

#[derive(Debug, PartialEq)]
pub struct Respuesta {
    pub codigo: u16,
    pub cuerpo: Value,
}

impl Respuesta {
    pub fn json(codigo: u16, cuerpo: Value) -> Self {
        Self { codigo, cuerpo }
    }

    pub fn error(codigo: u16, texto: &str) -> Self {
        Self::json(codigo, serde_json::json!({ "error": texto }))
    }
}

/// Escribe la respuesta y cierra.
pub fn escribir(conexion: &mut impl Write, respuesta: &Respuesta) -> std::io::Result<()> {
    let cuerpo = respuesta.cuerpo.to_string();
    let cabecera = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        respuesta.codigo,
        razon(respuesta.codigo),
        cuerpo.len()
    );
    conexion.write_all(cabecera.as_bytes())?;
    conexion.write_all(cuerpo.as_bytes())?;
    conexion.flush()
}

fn razon(codigo: u16) -> &'static str {
    match codigo {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        _ => "Service Unavailable",
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_cabeceras_consulta_y_cuerpo() {
        let texto = b"POST /v1/kindle/reading?a=1&b=dos%20y+tres HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 7\r\n\r\n{\"a\":1}";
        let peticion = leer(&mut &texto[..]).unwrap_or_default();
        assert_eq!(peticion.metodo, "POST");
        assert_eq!(peticion.ruta, "/v1/kindle/reading");
        assert_eq!(peticion.parametros(), [("a".to_owned(), "1".to_owned()), ("b".to_owned(), "dos y tres".to_owned())]);
        assert_eq!(peticion.cabecera("content-type"), Some("application/json"));
        assert_eq!(peticion.cuerpo, b"{\"a\":1}");
    }

    #[test]
    fn no_guarda_cuerpos_enormes() {
        let texto = format!("POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n", MAX_CUERPO + 1);
        let peticion = leer(&mut texto.as_bytes()).unwrap_or_default();
        assert!(peticion.demasiado_grande);
        assert!(peticion.cuerpo.is_empty());
    }

    #[test]
    fn escribe_json_y_cierra() {
        let mut salida = Vec::new();
        assert!(escribir(&mut salida, &Respuesta::error(404, "no")).is_ok());
        let texto = String::from_utf8_lossy(&salida);
        assert!(texto.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(texto.contains("Connection: close\r\n"));
        assert!(texto.ends_with("{\"error\":\"no\"}"));
    }
}

//! «Conectar con Google» (`connect`): un servidor de un solo uso en
//! 127.0.0.1 recibe la vuelta del navegador, se cambia el código por los
//! tokens (con PKCE, como el paquete `oauth2` de Dart) y se guardan la
//! sesión, el correo y los calendarios.

use std::time::{Duration, Instant};

use base64::Engine;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::sesion::{guardar, pedir_token, poner_token};

const AUTORIZAR: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKENS: &str = "https://oauth2.googleapis.com/token";
const ALCANCES: &str = "https://www.googleapis.com/auth/calendar openid email profile";
const ESPERA: Duration = Duration::from_secs(4 * 60);

/// El servidor esperando la vuelta del navegador.
pub struct Escucha {
    servidor: tiny_http::Server,
    redireccion: String,
    verificador: String,
    cliente_id: String,
    secreto: String,
}

/// Lo que queda tras conectar.
pub struct Conexion {
    pub correo: String,
    /// (id, nombre, principal).
    pub calendarios: Vec<(String, String, bool)>,
}

fn base64_url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Abre el servidor y devuelve la dirección que hay que abrir en el navegador.
pub fn preparar_conexion(cliente_id: &str, secreto: &str) -> Result<(Escucha, String), String> {
    let servidor = tiny_http::Server::http("127.0.0.1:0").map_err(|_| "No se pudo preparar la conexión con Google.".to_owned())?;
    let puerto = servidor.server_addr().to_ip().map(|d| d.port()).ok_or("No se pudo preparar la conexión con Google.")?;
    let redireccion = format!("http://127.0.0.1:{puerto}/oauth2callback");
    let mut azar = [0u8; 32];
    getrandom::fill(&mut azar).map_err(|_| "No se pudo preparar la conexión con Google.".to_owned())?;
    let verificador = base64_url(&azar);
    let reto = base64_url(&Sha256::digest(verificador.as_bytes()));
    let parametros = [
        ("response_type", "code"),
        ("client_id", cliente_id),
        ("redirect_uri", &redireccion),
        ("code_challenge", &reto),
        ("code_challenge_method", "S256"),
        ("scope", ALCANCES),
        ("state", "todo-calendar"),
        ("access_type", "offline"),
        ("prompt", "consent"),
    ];
    let consulta: Vec<String> = parametros.iter().map(|(n, v)| format!("{n}={}", codificar(v))).collect();
    let url = format!("{AUTORIZAR}?{}", consulta.join("&"));
    Ok((Escucha { servidor, redireccion, verificador, cliente_id: cliente_id.to_owned(), secreto: secreto.to_owned() }, url))
}

/// Codifica un valor para la URL (`Uri.encodeQueryComponent`).
fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn parametro(consulta: &str, nombre: &str) -> Option<String> {
    consulta.split('&').find_map(|par| {
        let (n, v) = par.split_once('=')?;
        (n == nombre).then(|| decodificar(v))
    })
}

fn decodificar(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut salida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(b)) => {
                salida.push(b);
                i += 3;
            }
            (b'+', _) => {
                salida.push(b' ');
                i += 1;
            }
            (b, _) => {
                salida.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&salida).into_owned()
}

const PAGINA: &str =
    "<html><body style=\"font-family:sans-serif;padding:24px;\"><h2>Todo</h2><p>Puedes cerrar esta ventana y volver a la app.</p></body></html>";

/// Espera (hasta 4 minutos) a que el navegador vuelva con el código.
fn recibir_codigo(escucha: &Escucha) -> Result<String, String> {
    let limite = Instant::now() + ESPERA;
    loop {
        let quedan = limite.saturating_duration_since(Instant::now());
        let peticion = escucha.servidor.recv_timeout(quedan).ok().flatten().ok_or("Se acabó el tiempo para autorizar Google Calendar.")?;
        let url = peticion.url().to_owned();
        if !url.starts_with("/oauth2callback") {
            let _ = peticion.respond(tiny_http::Response::empty(404));
            continue;
        }
        let consulta = url.split_once('?').map_or("", |(_, c)| c).to_owned();
        let cabecera = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).ok();
        let respuesta = tiny_http::Response::from_string(PAGINA);
        let _ = peticion.respond(match cabecera {
            Some(c) => respuesta.with_header(c),
            None => respuesta,
        });
        if let Some(error) = parametro(&consulta, "error") {
            return Err(error);
        }
        return parametro(&consulta, "code").filter(|c| !c.is_empty()).ok_or_else(|| "Google no devolvió un código de autorización.".to_owned());
    }
}

/// Cambia el código por la sesión, lee el correo y los calendarios y lo
/// guarda todo en `calendar_session.json`.
pub fn esperar_conexion(escucha: Escucha) -> Result<Conexion, String> {
    let codigo = recibir_codigo(&escucha)?;
    let mut campos = vec![
        ("grant_type", "authorization_code"),
        ("code", codigo.as_str()),
        ("redirect_uri", escucha.redireccion.as_str()),
        ("client_id", escucha.cliente_id.as_str()),
        ("code_verifier", escucha.verificador.as_str()),
    ];
    if !escucha.secreto.is_empty() {
        campos.push(("client_secret", escucha.secreto.as_str()));
    }
    let respuesta = pedir_token(TOKENS, &campos)?;
    let mut cred = Map::new();
    cred.insert("tokenEndpoint".into(), TOKENS.into());
    let acceso = poner_token(&mut cred, &respuesta);
    let correo = super::api::correo(&acceso)?;
    let calendarios = super::api::calendarios(&acceso)?;
    let lista: Vec<Value> = calendarios.iter().map(|(id, nombre, principal)| json!({"id": id, "name": nombre, "primary": principal})).collect();
    let mut sesion = Map::new();
    sesion.insert("credentials".into(), Value::String(Value::Object(cred).to_string()));
    sesion.insert("email".into(), correo.clone().into());
    sesion.insert("clientId".into(), escucha.cliente_id.clone().into());
    sesion.insert("clientSecret".into(), escucha.secreto.clone().into());
    sesion.insert("calendars".into(), Value::Array(lista));
    guardar(&sesion)?;
    Ok(Conexion { correo, calendarios })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn url_y_parametros() {
        assert_eq!(codificar("a b/ñ"), "a%20b%2F%C3%B1");
        assert_eq!(parametro("state=x&code=4%2F0Ab", "code").as_deref(), Some("4/0Ab"));
        let (_escucha, url) = preparar_conexion("id.apps.googleusercontent.com", "").unwrap();
        assert!(url.starts_with(AUTORIZAR) && url.contains("code_challenge_method=S256") && url.contains("access_type=offline"));
    }
}

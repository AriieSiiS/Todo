//! «Limpiar lista de deseados» (`steam_lista_deseados.dart`): quita de la
//! lista de deseados los juegos que ya tienes por el plan familiar. Necesita
//! el token de sesión de Steam (la clave de la API no sirve), que se guarda
//! cifrado como en Flutter. De paso guarda las horas del plan familiar.

use std::collections::HashSet;
use std::time::Duration;

use base64::Engine;
use chrono::{DateTime, Local, Utc};
use regex::Regex;
use serde_json::{Map, Value};

use super::{conexion, olvidar, perfil};
use crate::rutas;

const CLAVE_TOKEN: &str = "todo.steam.webtoken.v1";
/// Página de la tienda que enseña `webapi_token` con la sesión iniciada.
pub const PAGINA_TOKEN: &str = "https://store.steampowered.com/pointssummary/ajaxgetasyncconfig";

/// Fallo de Steam; `token` si hay que pedir un token nuevo (`falta` si aún
/// no había ninguno, que no es un error que destacar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fallo {
    pub texto: String,
    pub token: bool,
    pub falta: bool,
}

impl Fallo {
    fn normal(texto: impl Into<String>) -> Self {
        Self { texto: texto.into(), token: false, falta: false }
    }

    fn de_token(texto: impl Into<String>) -> Self {
        Self { texto: texto.into(), token: true, falta: false }
    }
}

impl From<String> for Fallo {
    fn from(texto: String) -> Self {
        Self::normal(texto)
    }
}

/// Juego del plan familiar que estaba en la lista de deseados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Juego {
    pub app: u64,
    pub nombre: String,
}

impl Juego {
    pub fn url(&self) -> String {
        format!("https://store.steampowered.com/app/{}/", self.app)
    }
}

pub struct Limpieza {
    pub quitados: Vec<Juego>,
    pub fallos: Vec<(Juego, String)>,
    pub fecha: chrono::NaiveDateTime,
    pub archivo: Option<String>,
}

impl Limpieza {
    pub fn total(&self) -> usize {
        self.quitados.len() + self.fallos.len()
    }

    fn resumen(&self) -> String {
        let total = self.total();
        if total == 0 {
            "No había juegos del plan familiar en tu lista de deseados.".to_owned()
        } else if self.quitados.is_empty() {
            format!("Había {total} juegos del plan familiar en tu lista de deseados; no se pudo quitar ninguno.")
        } else if self.fallos.is_empty() {
            format!("Había {total} juegos del plan familiar en tu lista de deseados; se han quitado.")
        } else {
            format!("Había {total} juegos del plan familiar en tu lista de deseados; se han quitado {}.", self.quitados.len())
        }
    }

    /// Texto que se copia y se guarda en el archivo con fecha.
    pub fn texto(&self) -> String {
        let mut texto = format!("{}\n", self.resumen());
        if !self.quitados.is_empty() {
            texto.push_str("\nQuitados:\n");
            self.quitados.iter().for_each(|j| texto.push_str(&format!("- {} — {}\n", j.nombre, j.url())));
        }
        if !self.fallos.is_empty() {
            texto.push_str("\nNo se pudieron quitar:\n");
            self.fallos.iter().for_each(|(j, motivo)| texto.push_str(&format!("- {} — {} ({motivo})\n", j.nombre, j.url())));
        }
        texto
    }

    pub fn primera_linea(&self) -> String {
        self.resumen()
    }
}

fn jwt() -> &'static Regex {
    static JWT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    // Steam codifica la cabecera con espacios: empieza por «eyAi», no «eyJ».
    JWT.get_or_init(|| Regex::new(r"ey[\w-]+\.ey[\w-]+\.[\w-]+").unwrap_or_else(|_| unreachable!("expresión fija")))
}

/// Acepta el token o el texto completo de la página que lo muestra.
pub fn extraer_token(texto: &str) -> Result<String, String> {
    let limpio = texto.trim();
    let del_json = serde_json::from_str::<Value>(limpio).ok().and_then(|d| d.get("data")?.get("webapi_token")?.as_str().map(|t| t.trim().to_owned()));
    let candidato = del_json.or_else(|| jwt().find(limpio).map(|m| m.as_str().to_owned())).filter(|c| jwt().is_match(c));
    let candidato = candidato.ok_or("No se encontró ningún token en el texto pegado. Copia la página completa o el valor de «webapi_token».")?;
    carga(&candidato)?;
    Ok(candidato)
}

fn carga(token: &str) -> Result<Map<String, Value>, String> {
    let parte = token.split('.').nth(1).unwrap_or_default().trim_end_matches('=');
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(parte).ok();
    let datos = bytes.and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    match datos {
        Some(Value::Object(mapa)) => Ok(mapa),
        _ => Err("El token de Steam no tiene un formato válido.".into()),
    }
}

fn caducidad(token: &str) -> Result<Option<DateTime<Utc>>, String> {
    Ok(carga(token)?.get("exp").and_then(Value::as_f64).and_then(|s| DateTime::from_timestamp(s as i64, 0)))
}

/// Comprueba el token pegado, lo guarda y aprovecha para guardar las horas
/// del plan familiar. Devuelve su caducidad.
pub fn guardar_token(texto: &str) -> Result<Option<DateTime<Utc>>, Fallo> {
    let token = extraer_token(texto)?;
    let sujeto = carga(&token)?.get("sub").map(|s| s.as_str().map_or_else(|| s.to_string(), str::to_owned));
    if let (Some(perfil), Some(sujeto)) = (perfil()?, sujeto) {
        if perfil != sujeto {
            return Err(Fallo::normal("El token pertenece a otra cuenta de Steam distinta del perfil conectado."));
        }
    }
    let fin = caducidad(&token)?;
    if fin.is_some_and(|f| f <= Utc::now()) {
        return Err(Fallo::de_token("Ese token de Steam ya ha caducado. Vuelve a abrir la página y copia uno nuevo."));
    }
    conexion::poner_secreto(CLAVE_TOKEN, &token).map_err(|_| Fallo::normal("No se pudo guardar el token en el almacenamiento seguro."))?;
    let _ = actualizar_horas_familia(&token);
    Ok(fin)
}

/// Token guardado y vigente.
pub fn token_vigente() -> Result<String, Fallo> {
    let token = conexion::secreto(CLAVE_TOKEN).ok().flatten().filter(|t| !t.is_empty());
    let Some(token) = token else {
        return Err(Fallo { texto: "Falta el token de sesión de Steam. Pega uno nuevo para continuar.".into(), token: true, falta: true });
    };
    if caducidad(&token)?.is_some_and(|f| f <= Utc::now() + chrono::Duration::minutes(2)) {
        return Err(Fallo::de_token("El token de sesión de Steam ha caducado. Pega uno nuevo para continuar."));
    }
    Ok(token)
}

/// Llamada con el token (`_llamar`): `response` de la respuesta.
fn llamar(post: bool, ruta: &str, datos: &[(&str, &str)], token: &str) -> Result<Map<String, Value>, Fallo> {
    let url = format!("https://api.steampowered.com{ruta}");
    let agente = ureq::AgentBuilder::new().timeout(Duration::from_secs(15)).build();
    let respuesta = if post {
        agente.post(&url).query("access_token", token).send_form(datos)
    } else {
        datos.iter().fold(agente.get(&url), |p, (n, v)| p.query(n, v)).query("access_token", token).call()
    };
    let respuesta = match respuesta {
        Ok(r) => r,
        Err(ureq::Error::Status(401 | 403, _)) => {
            return Err(Fallo::de_token("Steam ha rechazado el token de sesión; seguramente ha caducado. Pega uno nuevo para continuar."))
        }
        Err(ureq::Error::Status(429, _)) => return Err(Fallo::normal("Steam ha limitado las consultas. Espera un poco y vuelve a intentarlo.")),
        Err(ureq::Error::Status(codigo, r)) => return Err(Fallo::normal(rechazo(codigo, r.header("x-eresult")))),
        Err(_) => return Err(Fallo::normal("No se pudo conectar con Steam. Comprueba la conexión y vuelve a intentarlo.")),
    };
    if let Some(resultado) = respuesta.header("x-eresult").filter(|r| *r != "1") {
        return Err(Fallo::normal(rechazo(respuesta.status(), Some(resultado))));
    }
    let datos: Value = respuesta.into_json().map_err(|_| Fallo::normal("Steam devolvió una respuesta que no se pudo interpretar."))?;
    Ok(datos.get("response").and_then(Value::as_object).cloned().unwrap_or_default())
}

fn rechazo(codigo: u16, resultado: Option<&str>) -> String {
    match resultado {
        Some(r) => format!("Steam no lo aceptó (resultado {r})."),
        None => format!("Steam respondió con el código {codigo}."),
    }
}

/// Grupo familiar del perfil; `None` si no pertenece a ninguno.
fn grupo(perfil: &str, token: &str) -> Result<Option<String>, Fallo> {
    let familia = llamar(false, "/IFamilyGroupsService/GetFamilyGroupForUser/v1/", &[("steamid", perfil)], token)?;
    let grupo = familia.get("family_groupid").map(|g| g.as_str().map_or_else(|| g.to_string(), str::to_owned));
    let fuera = familia.get("is_not_member_of_any_group") == Some(&Value::Bool(true));
    Ok(grupo.filter(|g| !fuera && g != "0" && g != "null"))
}

fn apps_familia(perfil: &str, grupo: &str, propios: bool, token: &str) -> Result<Option<Vec<Value>>, Fallo> {
    let mut datos = vec![
        ("family_groupid", grupo),
        ("steamid", perfil),
        ("include_own", if propios { "true" } else { "false" }),
        ("include_free", if propios { "true" } else { "false" }),
    ];
    if !propios {
        datos.extend([("include_excluded", "false"), ("include_non_games", "false"), ("language", "spanish")]);
    }
    Ok(llamar(false, "/IFamilyGroupsService/GetSharedLibraryApps/v1/", &datos, token)?.get("apps").and_then(Value::as_array).cloned())
}

/// Guarda los minutos jugados del plan familiar. Devuelve cuántos juegos.
pub fn actualizar_horas_familia(token: &str) -> Result<usize, Fallo> {
    let Some(perfil) = perfil()? else { return Ok(0) };
    let Some(grupo) = grupo(&perfil, token)? else { return Ok(0) };
    let Some(apps) = apps_familia(&perfil, &grupo, true, token)? else { return Ok(0) };
    let minutos: Map<String, Value> = apps
        .iter()
        .filter_map(|a| Some((a.get("appid")?.as_u64()?, a.get("rt_playtime").filter(|t| t.as_f64().is_some_and(|m| m > 0.0))?.clone())))
        .map(|(app, m)| (app.to_string(), m))
        .collect();
    let ruta = rutas::carpeta_flutter("steam").join("horas_familia.json");
    let error = |_| Fallo::normal("No se pudieron guardar las horas del plan familiar.");
    std::fs::create_dir_all(ruta.parent().unwrap_or(&ruta)).map_err(error)?;
    std::fs::write(&ruta, Value::Object(minutos.clone()).to_string()).map_err(error)?;
    olvidar(Some("games"));
    Ok(minutos.len())
}

/// Juegos del plan familiar que están en la lista de deseados, por nombre.
fn coincidencias(token: &str) -> Result<Vec<Juego>, Fallo> {
    let perfil = perfil()?.ok_or_else(|| Fallo::normal("Conecta Steam en Ajustes → Steam antes de limpiar la lista de deseados."))?;
    let grupo = grupo(&perfil, token)?.ok_or_else(|| Fallo::normal("Tu cuenta de Steam no pertenece a ningún grupo familiar."))?;
    let apps = apps_familia(&perfil, &grupo, false, token)?.ok_or_else(|| Fallo::normal("Steam no devolvió los juegos del plan familiar."))?;
    let deseados = llamar(false, "/IWishlistService/GetWishlist/v1/", &[("steamid", &perfil)], token)?;
    let items =
        deseados.get("items").and_then(Value::as_array).ok_or_else(|| Fallo::normal("Steam no devolvió la lista de deseados. Revisa su privacidad."))?;
    let en_lista: HashSet<u64> = items.iter().filter_map(|i| i.get("appid")?.as_u64()).collect();
    let mut vistos = HashSet::new();
    let mut juegos: Vec<Juego> = apps
        .iter()
        .filter_map(|a| Some((a.get("appid")?.as_u64()?, a.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_owned())))
        .filter(|(app, _)| en_lista.contains(app) && vistos.insert(*app))
        .map(|(app, nombre)| Juego { app, nombre: if nombre.is_empty() { format!("AppID {app}") } else { nombre } })
        .collect();
    juegos.sort_by_key(|j| j.nombre.to_lowercase());
    Ok(juegos)
}

/// Quita los coincidentes uno a uno (con una pausa), sigue aunque alguno
/// falle y guarda el resultado en un archivo con fecha. `progreso` recibe
/// (hechos, total).
pub fn limpiar(progreso: &dyn Fn(usize, usize)) -> Result<Limpieza, Fallo> {
    let token = token_vigente()?;
    let juegos = coincidencias(&token)?;
    let fecha = Local::now().naive_local();
    let (mut quitados, mut fallos) = (Vec::new(), Vec::new());
    for (n, juego) in juegos.iter().enumerate() {
        progreso(n, juegos.len());
        if n > 0 {
            std::thread::sleep(Duration::from_millis(600));
        }
        match llamar(true, "/IWishlistService/RemoveFromWishlist/v1/", &[("appid", &juego.app.to_string())], &token) {
            Ok(_) => quitados.push(juego.clone()),
            // Sin token válido fallarán todos: se anotan sin seguir llamando.
            Err(f) if f.token => {
                fallos.extend(juegos[n..].iter().map(|j| (j.clone(), f.texto.clone())));
                break;
            }
            Err(f) => fallos.push((juego.clone(), f.texto)),
        }
    }
    progreso(juegos.len(), juegos.len());
    let mut limpieza = Limpieza { quitados, fallos, fecha, archivo: None };
    if limpieza.total() > 0 {
        limpieza.archivo = guardar(&limpieza);
    }
    Ok(limpieza)
}

fn guardar(limpieza: &Limpieza) -> Option<String> {
    let carpeta = rutas::carpeta_flutter("steam");
    std::fs::create_dir_all(&carpeta).ok()?;
    let ruta = carpeta.join(format!("lista_deseados_plan_familiar_{}.txt", limpieza.fecha.format("%Y-%m-%d_%H%M")));
    std::fs::write(&ruta, limpieza.texto()).ok()?;
    Some(ruta.display().to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn token_y_texto() {
        // Cabecera «{ "typ": "JWT" }» con espacios, como la de Steam.
        let cabecera = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(r#"{ "typ": "JWT" }"#);
        let cuerpo = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(r#"{"sub":"7656","exp":4102444800}"#);
        let token = format!("{cabecera}.{cuerpo}.firma");
        assert!(token.starts_with("eyAi"));
        let pagina = format!(r#"{{"success":1,"data":{{"webapi_token":"{token}"}}}}"#);
        assert_eq!(extraer_token(&pagina).unwrap(), token);
        assert_eq!(extraer_token(&format!("basura {token} más")).unwrap(), token);
        assert!(extraer_token("nada").is_err());
        assert!(caducidad(&token).unwrap().is_some());
        let juego = Juego { app: 10, nombre: "Uno".into() };
        let l = Limpieza { quitados: vec![juego.clone()], fallos: vec![(juego, "x".into())], fecha: Local::now().naive_local(), archivo: None };
        assert_eq!(l.primera_linea(), "Había 2 juegos del plan familiar en tu lista de deseados; se han quitado 1.");
        assert!(l.texto().contains("- Uno — https://store.steampowered.com/app/10/ (x)"));
    }
}

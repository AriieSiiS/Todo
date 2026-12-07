//! Logros de un juego (`achievements`): definición, estado del jugador,
//! porcentajes globales y la página pública (descripciones de los logros
//! ocultos). Se guardan en `steam_icons\<appid>\logros.json` con sus iconos.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::OnceLock;
use std::time::Duration;

use regex::Regex;
use serde_json::{json, Map, Value};

use super::api::consultar;
use super::{comprobar_revision, guardado, guardar, juegos, requerida, REVISION};
use crate::rutas;

pub fn logros(app: u64, refrescar: bool) -> Result<Value, String> {
    if app < 1 {
        return Err("El identificador del juego no es válido.".into());
    }
    let revision = REVISION.load(Ordering::SeqCst);
    let config = requerida()?;
    let clave = format!("app:{app}");
    if let Some(guardados) = guardado(&clave, refrescar) {
        return Ok(guardados);
    }
    let propio = juegos(false)?.into_iter().find(|j| j.get("appid").and_then(Value::as_u64) == Some(app));
    let (esquema, jugador, porcentajes) = consultas(app, &config)?;
    let juego = esquema.get("game").filter(|g| g.get("gameName").and_then(Value::as_str).is_some());
    let juego = juego.ok_or("Steam no ofrece información de logros para este juego.")?;
    let definiciones = juego.get("availableGameStats").and_then(|s| s.get("achievements")).and_then(Value::as_array).cloned().unwrap_or_default();
    let estados = estados_jugador(&jugador, !definiciones.is_empty())?;
    let publicos = if definiciones.is_empty() { HashMap::new() } else { pagina_publica(app) };
    let mut lista: Vec<Map<String, Value>> = definiciones.iter().map(|d| logro(app, d, &estados, &porcentajes, &publicos)).collect();
    guardar_iconos(app, &mut lista);
    let resultado = resumen(app, propio.as_ref(), juego, lista);
    comprobar_revision(revision)?;
    guardar(&clave, &resultado);
    guardar_en_disco(app, &resultado);
    Ok(resultado)
}

/// Las tres consultas a la vez; solo la del esquema es obligatoria.
/// Esquema, respuesta del jugador (puede fallar) y porcentajes globales.
type Consultas = (Value, Result<Value, String>, HashMap<String, Value>);

fn consultas(app: u64, config: &Value) -> Result<Consultas, String> {
    let (app_texto, steamid) = (app.to_string(), config.get("steamid").and_then(Value::as_str).unwrap_or_default().to_owned());
    std::thread::scope(|s| {
        let esquema = s.spawn(|| consultar("/ISteamUserStats/GetSchemaForGame/v2/", &[("appid", &app_texto), ("l", "spanish")], config));
        let jugador =
            s.spawn(|| consultar("/ISteamUserStats/GetPlayerAchievements/v1/", &[("appid", &app_texto), ("steamid", &steamid), ("l", "spanish")], config));
        let globales = s.spawn(|| consultar("/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/", &[("gameid", &app_texto)], config));
        let esquema = esquema.join().unwrap_or_else(|_| Err("No se pudo conectar con Steam.".into()))?;
        let jugador = jugador.join().unwrap_or_else(|_| Err("No se pudo conectar con Steam.".into()));
        let globales = globales.join().ok().and_then(Result::ok).unwrap_or_default();
        let porcentajes = globales
            .get("achievementpercentages")
            .and_then(|a| a.get("achievements"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|a| Some((a.get("name")?.as_str()?.to_owned(), a.get("percent")?.clone())))
            .collect();
        Ok((esquema, jugador, porcentajes))
    })
}

fn estados_jugador(jugador: &Result<Value, String>, hacen_falta: bool) -> Result<HashMap<String, Value>, String> {
    let estadisticas = jugador.as_ref().ok().and_then(|j| j.get("playerstats"));
    let lista = estadisticas.filter(|p| p.get("success") == Some(&Value::Bool(true))).and_then(|p| p.get("achievements")).and_then(Value::as_array);
    if hacen_falta && lista.is_none() {
        return Err("No se pudieron consultar tus logros. Revisa la privacidad de los detalles de juegos y vuelve a intentarlo.".into());
    }
    Ok(lista.into_iter().flatten().filter_map(|a| Some((a.get("apiname")?.as_str()?.to_owned(), a.clone()))).collect())
}

fn porcentaje(valor: Option<&Value>) -> Value {
    let numero = match valor {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(t)) => t.parse::<f64>().ok(),
        _ => None,
    };
    numero.filter(|p| p.is_finite() && (0.0..=100.0).contains(p)).map_or(Value::Null, Value::from)
}

/// Dirección del icono cuando Steam solo da el nombre del archivo.
fn url_icono(app: u64, valor: Option<&Value>) -> Value {
    let texto = valor.and_then(Value::as_str).unwrap_or_default().trim();
    if texto.is_empty() || (!texto.contains("://") && !texto.chars().all(|c| c.is_alphanumeric() || "_.-".contains(c))) {
        return Value::Null;
    }
    if texto.contains("://") {
        return texto.into();
    }
    let nombre = if texto.contains('.') { texto.to_owned() } else { format!("{texto}.jpg") };
    format!("https://shared.fastly.steamstatic.com/community_assets/images/apps/{app}/{nombre}").into()
}

fn logro(
    app: u64,
    d: &Value,
    estados: &HashMap<String, Value>,
    porcentajes: &HashMap<String, Value>,
    publicos: &HashMap<String, [String; 3]>,
) -> Map<String, Value> {
    let id = d.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
    let publico = publicos.get(&id);
    let descripcion = d.get("description").and_then(Value::as_str).filter(|t| !t.trim().is_empty()).map(str::to_owned);
    let estado = estados.get(&id);
    let conseguido = estado.and_then(|e| e.get("achieved")).and_then(Value::as_f64).map_or(Value::Null, |a| Value::Bool(a == 1.0));
    let icono = |i: usize, campo: &str| publico.map_or_else(|| url_icono(app, d.get(campo)), |p| Value::String(p[i].clone()));
    let valor = json!({
        "id": id,
        "name": d.get("displayName").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| Value::String(id.clone())),
        "description": descripcion.or_else(|| publico.map(|p| p[0].clone())).unwrap_or_default(),
        "hidden": d.get("hidden").and_then(Value::as_i64) == Some(1),
        "unlocked": conseguido,
        "unlock_time": estado.and_then(|e| e.get("unlocktime")).cloned().unwrap_or(Value::Null),
        "global_percent": porcentaje(porcentajes.get(&id)),
        "icon_url": icono(1, "icon"),
        "icon_gray_url": icono(2, "icongray"),
    });
    valor.as_object().cloned().unwrap_or_default()
}

fn resumen(app: u64, propio: Option<&Value>, juego: &Value, lista: Vec<Map<String, Value>>) -> Value {
    let desbloqueados = lista.iter().filter(|l| l.get("unlocked") == Some(&Value::Bool(true))).count();
    let conocidos = lista.iter().all(|l| l.get("unlocked").is_some_and(|v| !v.is_null()));
    let completado = (!lista.is_empty() && conocidos).then(|| desbloqueados as f64 * 100.0 / lista.len() as f64);
    json!({
        "appid": app,
        "name": propio.and_then(|p| p.get("name")).filter(|n| !n.is_null()).or_else(|| juego.get("gameName")),
        "total": lista.len(),
        "playtime_minutes": propio.and_then(|p| p.get("playtime_minutes")),
        "unlocked": desbloqueados,
        "completion_percent": completado,
        "achievements": lista,
        "queried_at": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string(),
    })
}

fn patron_publico() -> &'static Regex {
    static PATRON: OnceLock<Regex> = OnceLock::new();
    PATRON.get_or_init(|| {
        let texto = r#"(?s)"api_name":"((?:[^"\\]|\\.)*)","name":"((?:[^"\\]|\\.)*)","description":"((?:[^"\\]|\\.)*)".*?"icon_achieved":"([^"]*)","icon_unachieved":"([^"]*)""#;
        Regex::new(texto).unwrap_or_else(|_| unreachable!("patrón fijo"))
    })
}

/// Página pública de logros: (descripción, icono, icono gris) por logro.
fn pagina_publica(app: u64) -> HashMap<String, [String; 3]> {
    let peticion = ureq::get(&format!("https://steamcommunity.com/stats/{app}/achievements"))
        .timeout(Duration::from_secs(8))
        .set("Accept-Language", "es-ES,es;q=0.9")
        .set("Cookie", "Steam_Language=spanish");
    let Ok(respuesta) = peticion.call() else { return HashMap::new() };
    let Ok(pagina) = respuesta.into_string() else { return HashMap::new() };
    let texto = pagina.replace(r#"\""#, "\"");
    let decodificar = |t: &str| serde_json::from_str::<String>(&format!("\"{t}\"")).unwrap_or_else(|_| t.to_owned());
    patron_publico()
        .captures_iter(&texto)
        // Sin la búsqueda negativa de Dart: se descarta lo que pise el logro siguiente.
        .filter(|c| c[0].matches("\"api_name\"").count() == 1)
        .map(|c| (decodificar(&c[1]), [decodificar(&c[3]).trim().to_owned(), decodificar(&c[4]), decodificar(&c[5])]))
        .collect()
}

fn carpeta(app: u64) -> std::path::PathBuf {
    rutas::carpeta_flutter("steam_icons").join(app.to_string())
}

/// Descarga una vez los iconos y cambia sus direcciones por rutas locales.
fn guardar_iconos(app: u64, lista: &mut [Map<String, Value>]) {
    let destino = carpeta(app);
    let mut pendientes: Vec<(usize, &'static str, String, std::path::PathBuf)> = Vec::new();
    for (n, logro) in lista.iter_mut().enumerate() {
        for (campo_url, campo_ruta) in [("icon_url", "icon_path"), ("icon_gray_url", "icon_gray_path")] {
            let Some(url) = logro.remove(campo_url).and_then(|v| v.as_str().map(str::to_owned)) else { continue };
            let Some((url, nombre)) = icono_valido(app, &url) else { continue };
            let ruta = destino.join(nombre);
            if std::fs::metadata(&ruta).is_ok_and(|m| m.len() > 0) {
                logro.insert(campo_ruta.into(), ruta.display().to_string().into());
            } else {
                pendientes.push((n, campo_ruta, url, ruta));
            }
        }
    }
    let _ = std::fs::create_dir_all(&destino);
    for grupo in pendientes.chunks(8) {
        let hechos: Vec<bool> = std::thread::scope(|s| {
            let hilos: Vec<_> = grupo.iter().map(|(_, _, url, ruta)| s.spawn(move || descargar(url, ruta))).collect();
            hilos.into_iter().map(|h| h.join().unwrap_or(false)).collect()
        });
        for ((n, campo, _, ruta), hecho) in grupo.iter().zip(hechos) {
            if hecho {
                lista[*n].insert((*campo).into(), ruta.display().to_string().into());
            }
        }
    }
}

/// Solo iconos de Steam por https; devuelve la dirección y el nombre del archivo.
/// Algunos juegos dan solo el nombre del archivo (`a1b2….jpg`): se completa.
fn icono_valido(app: u64, url: &str) -> Option<(String, String)> {
    let (base, extension) = url.split_once('.').unwrap_or((url, ""));
    let solo_nombre =
        base.len() >= 20 && base.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')) && extension.chars().all(|c| c.is_alphanumeric() || c == '_');
    let url = if solo_nombre {
        let nombre = if extension.is_empty() { format!("{url}.jpg") } else { url.to_owned() };
        format!("https://shared.fastly.steamstatic.com/community_assets/images/apps/{app}/{nombre}")
    } else {
        url.strip_prefix("http://").map_or_else(|| url.to_owned(), |resto| format!("https://{resto}"))
    };
    let resto = url.strip_prefix("https://")?;
    let anfitrion = resto.split('/').next()?;
    let permitido =
        ["steamstatic.com", "akamaihd.net", "steamcommunity.com", "steampowered.com"].iter().any(|d| anfitrion == *d || anfitrion.ends_with(&format!(".{d}")));
    let nombre: String = resto.split('?').next()?.rsplit('/').next()?.chars().filter(|c| c.is_alphanumeric() || "_.-".contains(*c)).collect();
    (permitido && !nombre.is_empty()).then_some((url, nombre))
}

fn descargar(url: &str, ruta: &std::path::Path) -> bool {
    let Ok(respuesta) = ureq::get(url).timeout(Duration::from_secs(6)).call() else { return false };
    let mut bytes = Vec::new();
    use std::io::Read;
    let leidos = respuesta.into_reader().take(1024 * 1024 + 1).read_to_end(&mut bytes).is_ok();
    leidos && !bytes.is_empty() && bytes.len() <= 1024 * 1024 && std::fs::write(ruta, bytes).is_ok()
}

/// `logros.json` y `logros.js` (para las guías personales abiertas desde disco).
fn guardar_en_disco(app: u64, resultado: &Value) {
    let destino = carpeta(app);
    let _ = std::fs::create_dir_all(&destino);
    let texto = resultado.to_string();
    let _ = std::fs::write(destino.join("logros.json"), &texto);
    let _ = std::fs::write(destino.join("logros.js"), format!("window.LOGROS_STEAM={texto};"));
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    #[ignore = "usa la red"]
    fn steam_depurar() {
        let p = pagina_publica(241_930);
        println!("publicos: {}", p.len());
        if let Some((k, v)) = p.iter().next() {
            println!("{k}: {:?}", v);
            println!("{:?}", icono_valido(241_930, &v[1]));
        }
    }

    #[test]
    fn iconos_validos() {
        let url = "https://cdn.fastly.steamstatic.com/steamcommunity/public/images/apps/241930/abc.jpg";
        assert_eq!(icono_valido(1, url).map(|v| v.1), Some("abc.jpg".to_owned()));
        let solo = icono_valido(7, "2e7821be0bca268c96f5d6028392b91fadc1586e.jpg").unwrap();
        assert_eq!(solo.0, "https://shared.fastly.steamstatic.com/community_assets/images/apps/7/2e7821be0bca268c96f5d6028392b91fadc1586e.jpg");
    }
}

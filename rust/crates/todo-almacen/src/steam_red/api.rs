//! Consultas a la API web de Steam con la clave guardada.

use std::time::Duration;

use serde_json::{json, Value};

use crate::rutas;

/// GET a `api.steampowered.com` con la clave en la cabecera (`_get`).
pub(super) fn consultar(ruta: &str, parametros: &[(&str, &str)], config: &Value) -> Result<Value, String> {
    let clave = config.get("key").and_then(Value::as_str).unwrap_or_default();
    let mut peticion = ureq::get(&format!("https://api.steampowered.com{ruta}")).timeout(Duration::from_secs(6)).set("x-webapi-key", clave);
    for (nombre, valor) in parametros {
        peticion = peticion.query(nombre, valor);
    }
    let respuesta = match peticion.call() {
        Ok(r) => r,
        Err(ureq::Error::Status(401 | 403, _)) => return Err("Steam rechazó la consulta. Revisa la clave y la privacidad de los detalles de juegos.".into()),
        Err(ureq::Error::Status(429, _)) => return Err("Steam ha limitado las consultas. Espera un poco antes de actualizar.".into()),
        Err(ureq::Error::Status(..)) => return Err("Steam no pudo atender la consulta. Vuelve a intentarlo más tarde.".into()),
        Err(_) => return Err("No se pudo conectar con Steam. Comprueba la conexión y vuelve a intentarlo.".into()),
    };
    let datos: Value = respuesta.into_json().map_err(|_| "Steam devolvió una respuesta que no se pudo interpretar.".to_owned())?;
    if datos.is_object() {
        Ok(datos)
    } else {
        Err("Steam devolvió una respuesta que no se pudo interpretar.".into())
    }
}

/// Minutos de los juegos del plan familiar (`steam\horas_familia.json`).
fn horas_familia() -> Value {
    let ruta = rutas::carpeta_flutter("steam").join("horas_familia.json");
    std::fs::read_to_string(ruta).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Juegos de la cuenta y los enlazados que no son suyos (`_fetchGames`).
pub(super) fn juegos_de(config: &Value) -> Result<Vec<Value>, String> {
    let steamid = config.get("steamid").and_then(Value::as_str).unwrap_or_default();
    let parametros = [("steamid", steamid), ("include_appinfo", "true"), ("include_played_free_games", "true")];
    let datos = consultar("/IPlayerService/GetOwnedGames/v1/", &parametros, config)?;
    let respuesta = datos.get("response");
    let cuenta = respuesta.and_then(|r| r.get("game_count")).and_then(Value::as_f64);
    let propios = respuesta.and_then(|r| r.get("games")).and_then(Value::as_array).cloned();
    if cuenta.is_none() || (cuenta != Some(0.0) && propios.is_none()) {
        return Err("Steam no permite consultar la biblioteca. Revisa la privacidad del perfil y de los detalles de juegos.".into());
    }
    let propios = propios.unwrap_or_default();
    let consultado = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string();
    let mut lista: Vec<Value> = propios
        .iter()
        .map(|j| {
            json!({"appid": j.get("appid"), "name": j.get("name"), "playtime_minutes": j.get("playtime_forever"),
                "recent_minutes": j.get("playtime_2weeks"), "last_played": j.get("rtime_last_played"), "from_owned_games": true, "queried_at": consultado})
        })
        .collect();
    let horas = horas_familia();
    let enlazados = config.get("linkedGames").and_then(Value::as_object).into_iter().flat_map(|m| m.values());
    for juego in enlazados.filter(|g| !propios.iter().any(|p| p.get("appid") == g.get("appid"))) {
        let minutos = juego.get("appid").and_then(|a| horas.get(a.to_string())).cloned().unwrap_or(Value::Null);
        lista.push(json!({"appid": juego.get("appid"), "name": juego.get("name"), "playtime_minutes": minutos,
            "recent_minutes": null, "last_played": null, "from_owned_games": false, "queried_at": consultado}));
    }
    lista.sort_by_key(|j| j.get("name").and_then(Value::as_str).unwrap_or_default().to_lowercase());
    Ok(lista)
}

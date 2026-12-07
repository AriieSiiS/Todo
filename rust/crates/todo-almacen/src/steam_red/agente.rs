//! Consultas de Steam del MCP (`agentQuery`): `get_steam_games` (con
//! búsqueda y páginas) y `get_steam_achievements`.

use serde_json::{json, Map, Value};

use super::{juegos, logros};

const NO_VALIDOS: &str = "Los argumentos de la consulta de Steam no son válidos.";

fn app(argumentos: &Map<String, Value>) -> Result<u64, String> {
    argumentos
        .get("appid")
        .and_then(Value::as_u64)
        .filter(|a| (1..=4_294_967_295).contains(a))
        .ok_or_else(|| "El identificador del juego no es válido.".to_owned())
}

/// Número entero de los argumentos, con su valor si falta.
fn entero(argumentos: &Map<String, Value>, campo: &str, defecto: u64) -> Option<u64> {
    match argumentos.get(campo) {
        None => Some(defecto),
        Some(valor) => valor.as_u64(),
    }
}

fn pagina(argumentos: &Map<String, Value>, refrescar: bool) -> Result<Value, String> {
    let error = || "La búsqueda o la página de juegos no es válida.".to_owned();
    let desde = entero(argumentos, "offset", 0).ok_or_else(error)? as usize;
    let cuantos = entero(argumentos, "limit", 50).filter(|l| (1..=100).contains(l)).ok_or_else(error)? as usize;
    let buscado = match argumentos.get("query") {
        None => String::new(),
        Some(Value::String(t)) => t.trim().to_lowercase(),
        Some(_) => return Err(error()),
    };
    let lista = juegos(refrescar)?;
    let elegidos: Vec<&Value> = lista.iter().filter(|j| j.get("name").and_then(Value::as_str).unwrap_or_default().to_lowercase().contains(&buscado)).collect();
    let trozo: Vec<Value> = elegidos.iter().skip(desde).take(cuantos).map(|j| (*j).clone()).collect();
    let siguiente = (desde + trozo.len() < elegidos.len()).then(|| desde + trozo.len());
    let consultado = lista.first().and_then(|j| j.get("queried_at")).cloned().unwrap_or(Value::Null);
    Ok(json!({"games": trozo, "total": elegidos.len(), "next_offset": siguiente, "source": "steam", "queried_at": consultado}))
}

/// Responde una consulta de Steam del MCP. Bloquea: va en segundo plano.
pub fn consulta(nombre: &str, argumentos: &Map<String, Value>) -> Result<Value, String> {
    let campos: &[&str] = if nombre == "get_steam_games" { &["query", "offset", "limit", "refresh"] } else { &["appid", "refresh"] };
    let refresco = argumentos.get("refresh");
    if !matches!(nombre, "get_steam_games" | "get_steam_achievements")
        || argumentos.keys().any(|k| !campos.contains(&k.as_str()))
        || refresco.is_some_and(|r| !r.is_boolean())
    {
        return Err(NO_VALIDOS.into());
    }
    let refrescar = refresco == Some(&Value::Bool(true));
    if nombre == "get_steam_games" {
        return pagina(argumentos, refrescar);
    }
    let mut datos = logros(app(argumentos)?, refrescar)?;
    if let Some(mapa) = datos.as_object_mut() {
        mapa.insert("source".into(), "steam".into());
    }
    Ok(datos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn argumentos_no_validos() {
        let args = |v: Value| v.as_object().cloned().unwrap_or_default();
        assert_eq!(consulta("get_steam_games", &args(json!({"otro": 1}))).unwrap_err(), NO_VALIDOS);
        assert_eq!(consulta("get_steam_games", &args(json!({"refresh": "sí"}))).unwrap_err(), NO_VALIDOS);
        assert_eq!(consulta("get_steam_achievements", &args(json!({"appid": 0}))).unwrap_err(), "El identificador del juego no es válido.");
    }
}

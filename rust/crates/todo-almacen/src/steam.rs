//! Logros de Steam ya guardados por la app Flutter (solo lectura): cada juego
//! con enlace a la tienda tiene `Documents\Todo\steam_icons\<appid>\logros.json`.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::rutas;

/// Número de la app de Steam en un enlace `store.steampowered.com/app/<id>/`.
pub fn app_de(enlace: &str) -> Option<u64> {
    let resto = enlace.split("/app/").nth(1)?;
    resto.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// Logros (desbloqueados, total) del juego con ese enlace, si los hay.
pub fn logros(enlace: &str) -> Option<(usize, usize)> {
    let datos = guardado(enlace)?;
    let lista = datos.get("achievements")?.as_array().filter(|l| !l.is_empty())?;
    let hechos = lista.iter().filter(|l| l.get("unlocked") == Some(&Value::Bool(true))).count();
    Some((hechos, lista.len()))
}

fn guardado(enlace: &str) -> Option<Value> {
    let app = app_de(enlace)?;
    let ruta = rutas::carpeta_flutter("steam_icons").join(app.to_string()).join("logros.json");
    serde_json::from_str(&std::fs::read_to_string(ruta).ok()?).ok()
}

/// Minutos jugados que Steam guardó junto a los logros.
pub fn minutos_jugados(enlace: &str) -> Option<f64> {
    guardado(enlace)?.get("playtime_minutes")?.as_f64()
}

/// Carpeta de Platino, la web local de guías de logros (no es parte de Todo).
const PLATINO: &str = r"C:\Users\aries\Documents\Ale\Programacion\Proyectos\Platino";

/// Guía de Platino del juego (`<id>\index.html` según `juegos.js`), si la hay.
/// Se lee el índice cada vez para que las guías nuevas salgan sin más.
pub fn guia_platino(enlace: &str) -> Option<PathBuf> {
    let app = app_de(enlace)?.to_string();
    let carpeta = Path::new(PLATINO);
    let texto = std::fs::read_to_string(carpeta.join("juegos.js")).ok()?;
    let texto = texto.trim();
    let texto = texto.strip_prefix("window.JUEGOS").map_or(texto, |r| r.trim_start().trim_start_matches('=').trim());
    let texto = texto.strip_suffix(';').unwrap_or(texto);
    let juegos: Value = serde_json::from_str(texto).ok()?;
    juegos.as_array()?.iter().filter(|j| valor_texto(j.get("appid")) == Some(app.clone())).find_map(|j| {
        let id = valor_texto(j.get("id")).filter(|i| !i.is_empty())?;
        Some(carpeta.join(id).join("index.html")).filter(|g| g.is_file())
    })
}

/// Un número o un texto como texto (`toString()` de Dart).
fn valor_texto(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn numero_de_la_app() {
        assert_eq!(super::app_de("https://store.steampowered.com/app/1105670/"), Some(1_105_670));
        assert_eq!(super::app_de("https://store.steampowered.com/app/42"), Some(42));
        assert_eq!(super::app_de("https://www.goodreads.com/book/show/1"), None);
    }
}

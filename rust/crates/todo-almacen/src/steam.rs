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
    guardado_de_app(app_de(enlace)?)
}

fn guardado_de_app(app: u64) -> Option<Value> {
    let ruta = rutas::carpeta_flutter("steam_icons").join(app.to_string()).join("logros.json");
    serde_json::from_str(&std::fs::read_to_string(ruta).ok()?).ok()
}

/// Un logro guardado (`achievements` de `logros.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct Logro {
    pub id: String,
    pub nombre: String,
    pub descripcion: String,
    pub oculto: bool,
    /// `None` si Steam no dio el estado.
    pub desbloqueado: Option<bool>,
    /// Segundos desde 1970 en que se consiguió (0 si no).
    pub momento: i64,
    /// Porcentaje de jugadores que lo tienen.
    pub rareza: Option<f64>,
    pub icono: Option<PathBuf>,
}

/// Los logros guardados de un juego.
#[derive(Clone, Debug, PartialEq)]
pub struct Logros {
    pub app: u64,
    pub desbloqueados: i64,
    pub total: i64,
    pub porcentaje: Option<f64>,
    pub lista: Vec<Logro>,
}

fn texto(v: &Value, clave: &str) -> String {
    v.get(clave).map_or_else(String::new, |x| valor_texto(Some(x)).unwrap_or_default())
}

impl Logro {
    fn de(v: &Value) -> Self {
        let desbloqueado = v.get("unlocked").and_then(Value::as_bool);
        let icono = if desbloqueado == Some(true) { v.get("icon_path") } else { v.get("icon_gray_path").filter(|i| !i.is_null()).or(v.get("icon_path")) };
        Self {
            id: texto(v, "id"),
            nombre: texto(v, "name"),
            descripcion: texto(v, "description").trim().to_owned(),
            oculto: v.get("hidden").and_then(Value::as_bool).unwrap_or(false),
            desbloqueado,
            momento: v.get("unlock_time").and_then(Value::as_f64).map_or(0, |t| t as i64),
            rareza: v.get("global_percent").and_then(Value::as_f64),
            icono: icono.and_then(Value::as_str).map(PathBuf::from),
        }
    }
}

/// Logros guardados del juego con ese enlace (`savedAchievements`).
pub fn logros_de(enlace: &str) -> Option<Logros> {
    logros_de_app(app_de(enlace)?)
}

/// Logros guardados de una app de Steam.
pub fn logros_de_app(app: u64) -> Option<Logros> {
    let datos = guardado_de_app(app)?;
    let lista = datos.get("achievements")?.as_array()?.iter().map(Logro::de).collect();
    let numero = |clave| datos.get(clave).and_then(Value::as_f64).map_or(0, |n| n as i64);
    Some(Logros {
        app,
        desbloqueados: numero("unlocked"),
        total: numero("total"),
        porcentaje: datos.get("completion_percent").and_then(Value::as_f64),
        lista,
    })
}

/// Grupos de logros (expansiones) puestos a mano: primero los de Rust y,
/// si no hay, los de Flutter (`achievementGroups`).
pub fn grupos(app: u64) -> Vec<(String, Vec<String>)> {
    let relativa = format!("{app}/grupos.json");
    let Some(ruta) = rutas::archivo_de("steam_icons", &relativa) else { return Vec::new() };
    let datos: Option<Value> = std::fs::read_to_string(ruta).ok().and_then(|t| serde_json::from_str(&t).ok());
    let Some(grupos) = datos.as_ref().and_then(|d| d.get("grupos")).and_then(Value::as_object) else { return Vec::new() };
    grupos
        .iter()
        .map(|(nombre, ids)| (nombre.clone(), ids.as_array().map_or(Vec::new(), |l| l.iter().filter_map(|i| valor_texto(Some(i))).collect())))
        .collect()
}

/// `saveAchievementGroups`, en la carpeta de Rust.
pub fn guardar_grupos(app: u64, grupos: &[(String, Vec<String>)]) -> std::io::Result<()> {
    let mapa: serde_json::Map<String, Value> = grupos.iter().map(|(n, ids)| (n.clone(), Value::from(ids.clone()))).collect();
    let ruta = rutas::carpeta_rust("steam_icons").join(app.to_string()).join("grupos.json");
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    let texto = serde_json::to_string_pretty(&serde_json::json!({ "grupos": mapa })).unwrap_or_default();
    std::fs::write(ruta, texto)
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

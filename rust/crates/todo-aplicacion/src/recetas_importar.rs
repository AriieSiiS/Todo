//! Importar recetas (`recipe_import_service.dart`): de una página con
//! datos schema.org (JSON-LD) o de un archivo JSON (schema.org o el
//! formato de la app). La descarga se hace en el almacén.

use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};
use serde_json::Value;
use todo_dominio::recetas::{IngredienteReceta, Receta};

use crate::recetas::{DatosReceta, SIN_CATEGORIA};

static GUIONES: LazyLock<Option<Regex>> =
    LazyLock::new(|| RegexBuilder::new(r#"<script[^>]*type\s*=\s*["']application/ld\+json["'][^>]*>([\s\S]*?)</script>"#).case_insensitive(true).build().ok());
static ETIQUETA: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"<[^>]+>").ok());
static ESPACIOS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\s+").ok());
static DURACION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^P(?:(\d+)D)?T?(?:(\d+)H)?(?:(\d+)M)?").ok());
static NUMERO: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\d+").ok());

/// Comprueba que la dirección sea http o https.
pub fn direccion(texto: &str) -> Result<String, String> {
    let t = texto.trim();
    let valida = (t.starts_with("http://") || t.starts_with("https://")) && t.len() > "https://".len() && !t.contains(char::is_whitespace);
    if valida {
        Ok(t.to_owned())
    } else {
        Err("La dirección de la receta no es válida.".into())
    }
}

/// `importUrl` (sin la descarga): la primera receta de los bloques JSON-LD.
pub fn desde_pagina(html: &str, fuente: &str) -> Result<DatosReceta, String> {
    let Some(guiones) = GUIONES.as_ref() else { return Err(sin_receta()) };
    for bloque in guiones.captures_iter(html) {
        let texto = decodificar(bloque.get(1).map_or("", |m| m.as_str()).trim());
        let Ok(valor) = serde_json::from_str::<Value>(&texto) else { continue };
        if let Some(receta) = buscar(&valor) {
            // Un bloque sin título no vale; Flutter sigue con el siguiente.
            if let Ok(d) = de_schema(receta, fuente) {
                return Ok(d);
            }
        }
    }
    Err(sin_receta())
}

fn sin_receta() -> String {
    "La página no contiene una receta compatible con schema.org.".into()
}

/// `importJson`: schema.org o una receta exportada de la app.
pub fn desde_json(texto: &str) -> Result<DatosReceta, String> {
    let invalido = || "El JSON no contiene una receta válida.".to_owned();
    let valor: Value = serde_json::from_str(texto).map_err(|_| invalido())?;
    if let Some(receta) = buscar(&valor) {
        return de_schema(receta, "");
    }
    if !valor.is_object() {
        return Err(invalido());
    }
    let r: Receta = serde_json::from_value(valor).map_err(|_| invalido())?;
    if r.titulo.trim().is_empty() {
        return Err("La receta no tiene título.".into());
    }
    Ok(DatosReceta {
        titulo: r.titulo,
        descripcion: r.descripcion,
        categoria: r.categoria,
        cocina: r.cocina,
        raciones: r.raciones,
        minutos_preparacion: r.minutos_preparacion,
        minutos_coccion: r.minutos_coccion,
        ingredientes: r.ingredientes,
        pasos: r.pasos,
        etiquetas: r.etiquetas,
        fuente: r.fuente,
        fuente_imagen: r.fuente_imagen,
    })
}

/// `_findRecipe`: el objeto con `@type` Recipe (también dentro de `@graph`).
fn buscar(valor: &Value) -> Option<&Value> {
    match valor {
        Value::Array(lista) => lista.iter().find_map(buscar),
        Value::Object(mapa) => {
            let tipo = mapa.get("@type");
            let es_receta = match tipo {
                Some(Value::String(t)) => t == "Recipe",
                Some(Value::Array(l)) => l.iter().any(|t| texto(t) == "Recipe"),
                _ => false,
            };
            if es_receta {
                Some(valor)
            } else {
                mapa.get("@graph").and_then(buscar)
            }
        }
        _ => None,
    }
}

/// `_fromSchema`.
fn de_schema(j: &Value, fuente: &str) -> Result<DatosReceta, String> {
    let titulo = plano(&texto(&j["name"]));
    if titulo.is_empty() {
        return Err("La receta importada no tiene título.".into());
    }
    let (total, preparacion) = (minutos(&j["totalTime"]), minutos(&j["prepTime"]));
    let mut coccion = minutos(&j["cookTime"]);
    if coccion == 0 && total > preparacion {
        coccion = total - preparacion;
    }
    let ingredientes = textos(&j["recipeIngredient"]).iter().map(|t| IngredienteReceta::nuevo(&plano(t))).filter(|i| !i.texto.is_empty()).collect();
    Ok(DatosReceta {
        titulo,
        descripcion: plano(&texto(&j["description"])),
        categoria: primero(&j["recipeCategory"]).unwrap_or_else(|| SIN_CATEGORIA.into()),
        cocina: primero(&j["recipeCuisine"]).unwrap_or_default(),
        raciones: raciones(&j["recipeYield"]),
        minutos_preparacion: preparacion,
        minutos_coccion: coccion,
        ingredientes,
        pasos: pasos(&j["recipeInstructions"]),
        etiquetas: etiquetas(j),
        fuente: fuente.into(),
        fuente_imagen: imagen(&j["image"]),
    })
}

/// `toString()` de Dart para los valores sencillos (null = vacío).
fn texto(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        otro => otro.to_string(),
    }
}

/// `_strings`: una lista, o un texto no vacío como lista de uno.
fn textos(v: &Value) -> Vec<String> {
    match v {
        Value::Array(l) => l.iter().map(texto).collect(),
        Value::String(s) if !s.trim().is_empty() => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn primero(v: &Value) -> Option<String> {
    textos(v).first().map(|t| plano(t))
}

/// `keywords` (lista o separadas por comas) y `suitableForDiet`.
fn etiquetas(j: &Value) -> Vec<String> {
    let claves: Vec<String> = match &j["keywords"] {
        Value::Array(_) => textos(&j["keywords"]),
        Value::Null => Vec::new(),
        otro => texto(otro).split(',').map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).collect(),
    };
    let dietas = textos(&j["suitableForDiet"]).into_iter().map(|d| d.rsplit('/').next().unwrap_or_default().replace("Diet", ""));
    let mut lista: Vec<String> = Vec::new();
    for t in claves.into_iter().chain(dietas) {
        if !t.trim().is_empty() && !lista.contains(&t) {
            lista.push(t);
        }
    }
    lista
}

fn raciones(v: &Value) -> i64 {
    let t = primero(v).unwrap_or_default();
    NUMERO.as_ref().and_then(|r| r.find(&t)).and_then(|m| m.as_str().parse().ok()).unwrap_or(1)
}

/// Duración ISO 8601 (`P1DT2H30M`) en minutos.
fn minutos(v: &Value) -> i64 {
    let t = texto(v).to_uppercase();
    let Some(c) = DURACION.as_ref().and_then(|r| r.captures(&t)) else { return 0 };
    let n = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<i64>().ok()).unwrap_or(0);
    n(1) * 1440 + n(2) * 60 + n(3)
}

/// `_instructions`: textos, listas, `HowToStep` y `HowToSection`.
fn pasos(v: &Value) -> Vec<String> {
    let mut lista = Vec::new();
    visitar(v, &mut lista);
    lista
}

fn visitar(v: &Value, lista: &mut Vec<String>) {
    match v {
        Value::String(s) => {
            let t = plano(s);
            if !t.is_empty() {
                lista.push(t);
            }
        }
        Value::Array(l) => l.iter().for_each(|x| visitar(x, lista)),
        Value::Object(m) => match m.get("itemListElement").filter(|x| !x.is_null()) {
            Some(x) => visitar(x, lista),
            None => visitar(m.get("text").filter(|x| !x.is_null()).or_else(|| m.get("name")).unwrap_or(&Value::Null), lista),
        },
        _ => {}
    }
}

fn imagen(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(l) => l.first().map(imagen).unwrap_or_default(),
        Value::Object(m) => m.get("url").filter(|x| !x.is_null()).or_else(|| m.get("contentUrl")).map(texto).unwrap_or_default(),
        _ => String::new(),
    }
}

/// `_plainText`: sin etiquetas HTML, espacios juntos y entidades leídas.
fn plano(t: &str) -> String {
    let sin_etiquetas = ETIQUETA.as_ref().map_or(t.to_owned(), |r| r.replace_all(t, " ").into_owned());
    let junto = ESPACIOS.as_ref().map_or(sin_etiquetas.clone(), |r| r.replace_all(&sin_etiquetas, " ").into_owned());
    decodificar(&junto).trim().to_owned()
}

fn decodificar(t: &str) -> String {
    t.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const PAGINA: &str = r#"<html><head>
<script type="application/ld+json">{"@context":"https://schema.org","@type":"WebSite","name":"Blog"}</script>
<script type='application/ld+json'>{"@graph":[{"@type":["Recipe"],"name":"Lentejas &amp; arroz","description":"<p>Fáciles</p>",
"recipeCategory":["Comida"],"recipeYield":"4 raciones","prepTime":"PT15M","totalTime":"PT1H","keywords":"legumbres, cuchara",
"suitableForDiet":"https://schema.org/VeganDiet","recipeIngredient":["200 g de lentejas","Sal"],
"recipeInstructions":[{"@type":"HowToSection","itemListElement":[{"@type":"HowToStep","text":"Remojar."},{"@type":"HowToStep","text":"Cocer."}]}],
"image":{"url":"https://example.com/l.jpg"}}]}</script></head></html>"#;

    #[test]
    fn lee_una_pagina_con_schema() {
        let d = desde_pagina(PAGINA, "https://example.com/lentejas").unwrap_or_default();
        assert_eq!(d.titulo, "Lentejas & arroz");
        assert_eq!(d.descripcion, "Fáciles");
        assert_eq!((d.raciones, d.minutos_preparacion, d.minutos_coccion), (4, 15, 45));
        assert_eq!(d.etiquetas, vec!["legumbres", "cuchara", "Vegan"]);
        assert_eq!(d.pasos, vec!["Remojar.", "Cocer."]);
        assert_eq!(d.ingredientes.len(), 2);
        assert_eq!(d.fuente_imagen, "https://example.com/l.jpg");
        assert_eq!(d.categoria, "Comida");
    }

    #[test]
    fn errores_claros() {
        assert!(desde_pagina("<html></html>", "").is_err());
        assert_eq!(desde_json("[1]").err().as_deref(), Some("El JSON no contiene una receta válida."));
        assert_eq!(desde_json(r#"{"title":"  "}"#).err().as_deref(), Some("La receta no tiene título."));
        assert!(direccion("ftp://x").is_err());
        assert!(direccion(" https://example.com/r ").is_ok());
    }

    #[test]
    fn lee_el_json_de_la_app() {
        let d = desde_json(r#"{"title":"Tortilla","servings":2,"ingredients":["4 huevos",{"text":"Sal","kind":"condiment"}]}"#).unwrap_or_default();
        assert_eq!((d.titulo.as_str(), d.raciones, d.ingredientes.len()), ("Tortilla", 2, 2));
        assert!(minutos(&Value::from("P1DT2H")) == 1560);
    }
}

//! Textos de Obsidian: limpiar nombres, rutas de enlaces y propiedades YAML.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};
use yaml_rust2::{Yaml, YamlLoader};

pub(super) fn patron(texto: &str) -> Regex {
    Regex::new(texto).unwrap_or_else(|e| panic!("patrón inválido {texto}: {e}"))
}

pub static ENLACE_WIKI: LazyLock<Regex> = LazyLock::new(|| patron(r"\[\[([^\[\]]+)\]\]"));
static IMAGEN_INCRUSTADA: LazyLock<Regex> = LazyLock::new(|| patron(r"!\[\[[^\]]+\]\]|!\[[^\]]*\]\([^)]*\)"));
static ENLACE_MD: LazyLock<Regex> = LazyLock::new(|| patron(r"\[([^\]]+)\]\([^)]*\)"));
static MARCAS: LazyLock<Regex> = LazyLock::new(|| patron(r"[*_`]|=="));
static ESPACIOS: LazyLock<Regex> = LazyLock::new(|| patron(r"[\s\x00-\x1f]+"));
static CABECERA: LazyLock<Regex> = LazyLock::new(|| patron(r"^---[ \t]*\n([\s\S]*?)\n---[ \t]*(?:\n|$)"));

/// `_clean`: el texto visible de un nombre con marcas de Markdown.
pub fn limpiar(texto: &str) -> String {
    let sin_imagenes = IMAGEN_INCRUSTADA.replace_all(texto, "");
    let sin_wiki = ENLACE_WIKI.replace_all(&sin_imagenes, |c: &regex::Captures<'_>| {
        let partes: Vec<String> = c[1].replace("\\|", "|").split('|').map(str::to_owned).collect();
        match partes.as_slice() {
            [_, .., ultima] if partes.len() > 1 => ultima.clone(),
            [unica] => unica.split('#').next().unwrap_or_default().rsplit('/').next().unwrap_or_default().to_owned(),
            _ => String::new(),
        }
    });
    let sin_enlaces = ENLACE_MD.replace_all(&sin_wiki, "$1");
    let sin_marcas = MARCAS.replace_all(&sin_enlaces, "");
    ESPACIOS.replace_all(&sin_marcas, " ").trim().to_owned()
}

/// `_linkPath`: ruta normalizada, sin `.md` y en minúsculas.
pub fn ruta_enlace(destino: &str) -> String {
    let normal = normalizar(destino.trim());
    let sin_md = if normal.to_lowercase().ends_with(".md") { &normal[..normal.len() - 3] } else { &normal[..] };
    sin_md.to_lowercase()
}

/// `p.posix.normalize`: quita `.` y resuelve `..`.
pub fn normalizar(ruta: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    for parte in ruta.split('/') {
        match parte {
            "" | "." => {}
            ".." if partes.last().is_some_and(|p| *p != "..") => {
                partes.pop();
            }
            otra => partes.push(otra),
        }
    }
    let inicio = if ruta.starts_with('/') { "/" } else { "" };
    let unida = format!("{inicio}{}", partes.join("/"));
    if unida.is_empty() {
        ".".to_owned()
    } else {
        unida
    }
}

/// `p.posix.dirname`.
pub fn carpeta(ruta: &str) -> &str {
    ruta.rsplit_once('/').map_or(".", |(c, _)| if c.is_empty() { "/" } else { c })
}

/// Los valores de una propiedad (texto o lista de textos), limpios y sin repetir.
pub fn valores(propiedad: Option<&Value>) -> Vec<String> {
    let lista = match propiedad {
        Some(Value::Array(lista)) => lista.iter().collect(),
        Some(otro) => vec![otro],
        None => Vec::new(),
    };
    let mut salida: Vec<String> = Vec::new();
    for texto in lista.into_iter().filter_map(Value::as_str).map(limpiar).filter(|t| !t.is_empty()) {
        if !salida.contains(&texto) {
            salida.push(texto);
        }
    }
    salida
}

/// Propiedades (cabecera YAML) y cuerpo de una nota.
pub fn nota(texto: &str) -> (Map<String, Value>, String) {
    let fuente = texto.replace("\r\n", "\n").replacen('\u{FEFF}', "", 1);
    let Some(cabecera) = CABECERA.captures(&fuente) else { return (Map::new(), fuente) };
    let fin = cabecera.get(0).map_or(0, |c| c.end());
    let propiedades = YamlLoader::load_from_str(&cabecera[1]).ok().and_then(|d| d.into_iter().next()).map(a_json);
    let mapa = match propiedades {
        Some(Value::Object(mapa)) => mapa,
        _ => Map::new(),
    };
    (mapa, fuente[fin..].to_owned())
}

fn a_json(yaml: Yaml) -> Value {
    match yaml {
        Yaml::Real(texto) | Yaml::String(texto) => Value::String(texto),
        Yaml::Integer(n) => Value::from(n),
        Yaml::Boolean(b) => Value::Bool(b),
        Yaml::Array(lista) => Value::Array(lista.into_iter().map(a_json).collect()),
        Yaml::Hash(mapa) => Value::Object(mapa.into_iter().map(|(k, v)| (clave(k), a_json(v))).collect()),
        _ => Value::Null,
    }
}

fn clave(yaml: Yaml) -> String {
    match yaml {
        Yaml::Real(texto) | Yaml::String(texto) => texto,
        Yaml::Integer(n) => n.to_string(),
        Yaml::Boolean(b) => b.to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn limpia_enlaces_y_marcas() {
        assert_eq!(limpiar("[[Guardián|Capitán]]"), "Capitán");
        assert_eq!(limpiar("**[[Fichas/La Legión#Historia]]**  y ![[foto.png]]"), "La Legión y");
        assert_eq!(limpiar("[texto](http://x)"), "texto");
    }

    #[test]
    fn rutas_como_posix() {
        assert_eq!(ruta_enlace("Fichas/./Personajes/../Élia Mayor.md"), "fichas/élia mayor");
        assert_eq!(normalizar("a/../../b"), "../b");
        assert_eq!(carpeta("a/b/c.md"), "a/b");
        assert_eq!(carpeta("c.md"), ".");
    }

    #[test]
    fn lee_la_cabecera_yaml() {
        let (propiedades, cuerpo) = nota("---\ntipo: personaje\nnúmero: 63\naliases:\n  - El Vigía\n---\nTexto");
        assert_eq!(propiedades.get("tipo"), Some(&Value::from("personaje")));
        assert_eq!(propiedades.get("número"), Some(&Value::from(63)));
        assert_eq!(valores(propiedades.get("aliases")), ["El Vigía"]);
        assert_eq!(cuerpo, "Texto");
    }
}

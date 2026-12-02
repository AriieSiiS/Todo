//! Diccionarios de lore para el Kindle a partir de las notas de Obsidian
//! (`kindle_lore.dart`). `kindle_lore.json` dice qué vault y qué carpetas
//! de fichas acompañan a cada libro.

mod ficha;
mod stardict;
mod texto;

#[cfg(test)]
mod pruebas;

use std::collections::{BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use stardict::Entradas;
use texto::{carpeta, limpiar, normalizar, nota, ruta_enlace, valores};

/// Tamaño máximo del catálogo que se manda al Kindle.
const MAXIMO: usize = 1_500_000;

/// Una ficha leída: nombre, propiedades y cuerpo.
type Nota = (String, Map<String, Value>, String);

fn resumen(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// El catálogo con su revisión; sin libros si el Kindle ya la tiene.
pub fn catalogo(config: &Path, conocida: Option<&str>) -> Result<Value, String> {
    let libros = Value::Array(libros(config)?);
    let texto = libros.to_string();
    if texto.len() > MAXIMO {
        return Err("Los diccionarios de lore son demasiado grandes.".into());
    }
    let revision = resumen(texto.as_bytes());
    let mut salida = json!({"protocol_version": 1, "revision": revision});
    if conocida != Some(revision.as_str()) {
        salida["books"] = libros;
    }
    Ok(salida)
}

fn libros(config: &Path) -> Result<Vec<Value>, String> {
    let Ok(texto) = std::fs::read_to_string(config) else { return Ok(Vec::new()) };
    let opciones: Value = serde_json::from_str(&texto).map_err(|e| e.to_string())?;
    let vault = PathBuf::from(opciones.get("vault").and_then(Value::as_str).ok_or("Falta el vault del lore.")?);
    let mut ids = BTreeSet::new();
    let mut paquetes = Vec::new();
    for libro in opciones.get("libros").and_then(Value::as_array).into_iter().flatten() {
        let id = libro.get("id").and_then(Value::as_str).unwrap_or_default();
        if !id_valido(id) || !ids.insert(id.to_owned()) {
            return Err("El identificador del libro de lore no es válido.".into());
        }
        if let Some(paquete) = paquete(&vault, id, libro)? {
            paquetes.push(paquete);
        }
    }
    Ok(paquetes)
}

/// `^[a-z0-9][a-z0-9-]{0,47}$`.
fn id_valido(id: &str) -> bool {
    let mut letras = id.chars();
    let primera = letras.next().is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    primera && id.len() <= 48 && letras.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Una ruta del config dentro del vault (nada de `..` ni rutas absolutas).
fn dentro(vault: &Path, relativa: &str) -> Result<PathBuf, String> {
    let ruta = Path::new(relativa);
    let segura = ruta.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if !segura {
        return Err("La fuente de lore debe estar dentro del vault.".into());
    }
    Ok(vault.join(ruta))
}

fn paquete(vault: &Path, id: &str, libro: &Value) -> Result<Option<Value>, String> {
    let ruta_nota = dentro(vault, libro.get("nota").and_then(Value::as_str).unwrap_or_default())?;
    let (propiedades, cuerpo) = nota(&std::fs::read_to_string(&ruta_nota).map_err(|e| e.to_string())?);
    let titulo = titulo(&propiedades, &cuerpo, &ruta_nota);
    let mut archivos = BTreeSet::new();
    for relativa in libro.get("fichas").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        buscar_md(&dentro(vault, relativa)?, &mut archivos);
    }
    let notas = leer_notas(vault, &archivos);
    let entradas = entradas(&notas);
    if entradas.is_empty() {
        return Ok(None);
    }
    let nombre = format!("Lore · {titulo}");
    let archivos = stardict::diccionario(&nombre, &entradas);
    let mut titulos = vec![titulo];
    for alias in valores(propiedades.get("aliases")) {
        if !titulos.contains(&alias) {
            titulos.push(alias);
        }
    }
    let revision = resumen(archivos.to_string().as_bytes());
    Ok(Some(json!({"id": id, "name": nombre, "titles": titulos, "revision": revision, "files": archivos})))
}

fn titulo(propiedades: &Map<String, Value>, cuerpo: &str, ruta: &Path) -> String {
    let de_propiedad = propiedades.get("título").map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned));
    let de_cabecera = || cuerpo.lines().find_map(|l| l.strip_prefix("# ")).map(str::to_owned);
    let del_archivo = || ruta.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    limpiar(&de_propiedad.or_else(de_cabecera).unwrap_or_else(del_archivo))
}

fn buscar_md(carpeta: &Path, archivos: &mut BTreeSet<PathBuf>) {
    let Ok(lista) = std::fs::read_dir(carpeta) else { return };
    for entrada in lista.flatten() {
        let Ok(tipo) = entrada.file_type() else { continue };
        let ruta = entrada.path();
        if tipo.is_dir() {
            buscar_md(&ruta, archivos);
        } else if tipo.is_file() && ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
            archivos.insert(ruta);
        }
    }
}

/// Las fichas con `tipo`, por su ruta de enlace dentro del vault.
fn leer_notas(vault: &Path, archivos: &BTreeSet<PathBuf>) -> Vec<(String, Nota)> {
    let mut notas: Vec<(String, Nota)> = Vec::new();
    for archivo in archivos {
        let Ok(texto) = std::fs::read_to_string(archivo) else { continue };
        let (propiedades, cuerpo) = nota(&texto);
        if propiedades.get("tipo").and_then(Value::as_str).is_none_or(|t| t.trim().is_empty()) {
            continue;
        }
        let nombre = limpiar(&archivo.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
        let relativa = archivo.strip_prefix(vault).unwrap_or(archivo).to_string_lossy().replace('\\', "/");
        let clave = ruta_enlace(&relativa);
        notas.retain(|(c, _)| c != &clave);
        notas.push((clave, (nombre, propiedades, cuerpo)));
    }
    notas
}

/// Cada palabra (nombre, alias y, en personajes, nombre o apellido) con sus fichas.
fn entradas(notas: &[(String, Nota)]) -> Entradas {
    let por_ruta: HashMap<&str, &str> = notas.iter().map(|(c, (n, _, _))| (c.as_str(), n.as_str())).collect();
    let por_nombre: HashMap<String, &str> = notas.iter().map(|(_, (n, _, _))| (n.to_lowercase(), n.as_str())).collect();
    let mut entradas: Entradas = Vec::new();
    for (clave, (nombre, propiedades, cuerpo)) in notas {
        let resolver = |destino: &str| resolver(destino, clave, &por_ruta, &por_nombre);
        let html = ficha::ficha(nombre, propiedades, cuerpo, &resolver);
        for palabra in palabras(nombre, propiedades) {
            anadir(&mut entradas, palabra, (nombre.clone(), html.clone()));
        }
    }
    entradas
}

fn resolver(destino: &str, desde: &str, por_ruta: &HashMap<&str, &str>, por_nombre: &HashMap<String, &str>) -> Option<String> {
    let encontrado = if destino.starts_with("./") || destino.starts_with("../") {
        por_ruta.get(ruta_enlace(&normalizar(&format!("{}/{destino}", carpeta(desde)))).as_str()).copied()
    } else if destino.contains('/') {
        por_ruta.get(ruta_enlace(destino).as_str()).copied()
    } else {
        por_nombre.get(&ruta_enlace(destino)).copied()
    };
    encontrado.map(str::to_owned)
}

fn palabras(nombre: &str, propiedades: &Map<String, Value>) -> Vec<String> {
    let mut lista = vec![nombre.to_owned()];
    lista.extend(valores(propiedades.get("aliases")));
    let personaje = propiedades.get("tipo").and_then(Value::as_str).is_some_and(|t| t.to_lowercase() == "personaje");
    let partes: Vec<&str> = nombre.split(' ').collect();
    if personaje && partes.len() > 1 {
        lista.extend([partes[0], partes[partes.len() - 1]].into_iter().filter(|p| p.chars().count() >= 4).map(str::to_owned));
    }
    lista.retain(|p| !p.is_empty() && p.len() < 256);
    lista
}

fn anadir(entradas: &mut Entradas, palabra: String, ficha: (String, String)) {
    match entradas.iter_mut().find(|(p, _)| *p == palabra) {
        Some((_, fichas)) if !fichas.contains(&ficha) => fichas.push(ficha),
        Some(_) => {}
        None => entradas.push((palabra, vec![ficha])),
    }
}

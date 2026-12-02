//! Wikis de Obsidian de las obras de Biblioteca. El vault es el que tiene
//! abierto Obsidian (`%APPDATA%\obsidian\obsidian.json`) y la wiki de cada
//! obra se guarda aparte, en `runtime\obsidian_wikis.json` (id de la obra →
//! nota dentro del vault), para que la app Flutter no la pierda al guardar.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::rutas;

/// El vault de Obsidian: el abierto o, si no, el último usado.
pub fn vault() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    let texto = std::fs::read_to_string(PathBuf::from(base).join("obsidian").join("obsidian.json")).ok()?;
    vault_de(&serde_json::from_str(&texto).ok()?)
}

fn vault_de(config: &Value) -> Option<PathBuf> {
    let vaults = config.get("vaults")?.as_object()?;
    let orden = |v: &Value| (v.get("open").and_then(Value::as_bool).unwrap_or(false), v.get("ts").and_then(Value::as_u64).unwrap_or(0));
    let elegido = vaults.values().max_by_key(|v| orden(v))?;
    elegido.get("path").and_then(Value::as_str).map(PathBuf::from)
}

fn archivo() -> PathBuf {
    rutas::carpeta_runtime().join("obsidian_wikis.json")
}

/// La wiki de cada obra (ruta de la nota dentro del vault, con `/`).
pub fn enlaces() -> BTreeMap<String, String> {
    leer(&archivo())
}

fn leer(ruta: &Path) -> BTreeMap<String, String> {
    let Ok(texto) = std::fs::read_to_string(ruta) else { return BTreeMap::new() };
    let Ok(datos) = serde_json::from_str::<Value>(&texto) else { return BTreeMap::new() };
    let obras = datos.get("obras").and_then(Value::as_object).into_iter().flatten();
    obras.filter_map(|(id, nota)| Some((id.clone(), nota.as_str()?.to_owned()))).collect()
}

/// Guarda (o quita, con `None`) la wiki de una obra.
pub fn guardar(id: &str, nota: Option<&str>) -> Result<(), String> {
    escribir(&archivo(), id, nota)
}

fn escribir(ruta: &Path, id: &str, nota: Option<&str>) -> Result<(), String> {
    let mut obras = leer(ruta);
    match nota {
        Some(nota) => obras.insert(id.to_owned(), nota.to_owned()),
        None => obras.remove(id),
    };
    let texto = serde_json::to_string_pretty(&json!({"version": 1, "obras": obras})).map_err(|e| e.to_string())?;
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
    }
    let temporal = ruta.with_extension("json.tmp");
    std::fs::write(&temporal, texto).map_err(|e| format!("No se pudo guardar la wiki: {e}"))?;
    std::fs::rename(&temporal, ruta).map_err(|e| format!("No se pudo guardar la wiki: {e}"))
}

/// Las notas del vault (rutas relativas con `/`), sin las carpetas ocultas
/// como `.obsidian`.
pub fn notas(vault: &Path) -> Vec<String> {
    let mut lista = Vec::new();
    buscar(vault, vault, &mut lista);
    lista.sort();
    lista
}

fn buscar(vault: &Path, carpeta: &Path, lista: &mut Vec<String>) {
    let Ok(entradas) = std::fs::read_dir(carpeta) else { return };
    for entrada in entradas.flatten() {
        let nombre = entrada.file_name().to_string_lossy().into_owned();
        let Ok(tipo) = entrada.file_type() else { continue };
        let ruta = entrada.path();
        if nombre.starts_with('.') {
            continue;
        }
        if tipo.is_dir() {
            buscar(vault, &ruta, lista);
        } else if tipo.is_file() && ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
            if let Ok(relativa) = ruta.strip_prefix(vault) {
                lista.push(relativa.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

/// Enlace que abre la nota en Obsidian: el vault va por su nombre (el de
/// su carpeta) y la nota por su ruta dentro de él.
pub fn enlace(vault: &Path, nota: &str) -> String {
    let nombre = vault.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    format!("obsidian://open?vault={}&file={}", codificar(&nombre), codificar(nota))
}

fn codificar(texto: &str) -> String {
    let mut salida = String::new();
    for byte in texto.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            salida.push(char::from(byte));
        } else {
            let _ = write!(salida, "%{byte:02X}");
        }
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn elige_el_vault_abierto() {
        let config = json!({"vaults": {"a": {"path": "C:/Viejo", "ts": 9}, "b": {"path": "C:/Life", "ts": 1, "open": true}}});
        assert_eq!(vault_de(&config), Some(PathBuf::from("C:/Life")));
    }

    #[test]
    fn guarda_y_quita_la_wiki() {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join("obsidian_wikis.json");
        escribir(&ruta, "obra-1", Some("Libros/Horus.md")).unwrap();
        escribir(&ruta, "obra-2", Some("Persona 3 Reload/Persona 3 Reload.md")).unwrap();
        escribir(&ruta, "obra-1", None).unwrap();
        let obras = leer(&ruta);
        assert_eq!(obras.len(), 1);
        assert_eq!(obras["obra-2"], "Persona 3 Reload/Persona 3 Reload.md");
    }

    #[test]
    fn lista_las_notas_sin_carpetas_ocultas() {
        let vault = tempfile::tempdir().unwrap();
        for ruta in ["Wiki/Wiki.md", "Wiki/Personajes/Ana.md", ".obsidian/x.md", "Wiki/imagen.png"] {
            let ruta = vault.path().join(ruta);
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(ruta, "").unwrap();
        }
        assert_eq!(notas(vault.path()), ["Wiki/Personajes/Ana.md", "Wiki/Wiki.md"]);
    }

    #[test]
    fn el_enlace_va_codificado() {
        let enlace = enlace(Path::new("C:/Ale/Life"), "Libros/Horus, señor.md");
        assert_eq!(enlace, "obsidian://open?vault=Life&file=Libros%2FHorus%2C%20se%C3%B1or.md");
    }
}

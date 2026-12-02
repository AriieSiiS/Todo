//! Diccionario StarDict (`.ifo`, `.idx`, `.dict`) en base64, como lo
//! instala KOReader.

use std::cmp::Ordering;
use std::collections::HashMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};

use super::ficha::escapar;

/// Entradas: cada palabra con las fichas (nombre, HTML) que la explican.
pub type Entradas = Vec<(String, Vec<(String, String)>)>;

pub fn diccionario(nombre: &str, entradas: &Entradas) -> Value {
    let mut palabras: Vec<&(String, Vec<(String, String)>)> = entradas.iter().collect();
    palabras.sort_by(|a, b| comparar(a.0.as_bytes(), b.0.as_bytes(), true));
    let mut indice = Vec::new();
    let mut definiciones = Vec::new();
    let mut posiciones: HashMap<String, (u32, u32)> = HashMap::new();
    for (palabra, fichas) in palabras {
        let texto = definicion(palabra, fichas);
        let (inicio, largo) = *posiciones.entry(texto.clone()).or_insert_with(|| {
            let inicio = u32::try_from(definiciones.len()).unwrap_or(u32::MAX);
            definiciones.extend_from_slice(texto.as_bytes());
            (inicio, u32::try_from(texto.len()).unwrap_or(u32::MAX))
        });
        indice.extend_from_slice(palabra.as_bytes());
        indice.push(0);
        indice.extend_from_slice(&inicio.to_be_bytes());
        indice.extend_from_slice(&largo.to_be_bytes());
    }
    let info = format!(
        "StarDict's dict ifo file\nversion=2.4.2\nbookname={nombre}\nwordcount={}\nidxfilesize={}\nsametypesequence=h\nlang=es-es\n",
        entradas.len(),
        indice.len()
    );
    json!({"ifo": STANDARD.encode(info), "idx": STANDARD.encode(indice), "dict": STANDARD.encode(definiciones)})
}

/// Las fichas de una palabra; si no es su nombre, se dice de quién es.
fn definicion(palabra: &str, fichas: &[(String, String)]) -> String {
    let partes: Vec<String> = fichas
        .iter()
        .map(|(titulo, cuerpo)| if titulo.to_lowercase() == palabra.to_lowercase() { cuerpo.clone() } else { format!("<p>{}</p>{cuerpo}", escapar(titulo)) })
        .collect();
    partes.join("<hr/>")
}

/// Orden de StarDict: bytes con las mayúsculas ASCII como minúsculas y,
/// si empatan, los bytes tal cual.
fn comparar(a: &[u8], b: &[u8], plegar: bool) -> Ordering {
    let bajar = |byte: u8| if plegar { byte.to_ascii_lowercase() } else { byte };
    for (x, y) in a.iter().zip(b) {
        let orden = bajar(*x).cmp(&bajar(*y));
        if orden != Ordering::Equal {
            return orden;
        }
    }
    match a.len().cmp(&b.len()) {
        Ordering::Equal if plegar => comparar(a, b, false),
        otro => otro,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ordena_y_comparte_definiciones() {
        let ficha = ("Íñigo".to_owned(), "<p>Ficha</p>".to_owned());
        let entradas = vec![("b".to_owned(), vec![ficha.clone()]), ("A".to_owned(), vec![ficha.clone()]), ("Íñigo".to_owned(), vec![ficha])];
        let dic = diccionario("Lore · Prueba", &entradas);
        let indice = STANDARD.decode(dic["idx"].as_str().unwrap_or_default()).unwrap_or_default();
        assert!(indice.starts_with(b"A\0"));
        let definiciones = String::from_utf8(STANDARD.decode(dic["dict"].as_str().unwrap_or_default()).unwrap_or_default()).unwrap_or_default();
        assert_eq!(definiciones, "<p>Íñigo</p><p>Ficha</p><p>Ficha</p>");
        let info = String::from_utf8(STANDARD.decode(dic["ifo"].as_str().unwrap_or_default()).unwrap_or_default()).unwrap_or_default();
        assert!(info.contains("bookname=Lore · Prueba\nwordcount=3\n"));
    }
}

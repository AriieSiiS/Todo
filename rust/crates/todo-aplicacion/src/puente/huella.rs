//! Huella SHA-256 del JSON con las claves ordenadas (`KindleWorkspace.digest`).

use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn huella(valor: &Value) -> String {
    let texto = serde_json::to_string(&ordenado(valor)).unwrap_or_default();
    format!("{:x}", Sha256::digest(texto.as_bytes()))
}

fn ordenado(valor: &Value) -> Value {
    match valor {
        Value::Object(mapa) => {
            let mut claves: Vec<&String> = mapa.keys().collect();
            claves.sort();
            Value::Object(claves.into_iter().map(|c| (c.clone(), ordenado(&mapa[c]))).collect())
        }
        Value::Array(lista) => Value::Array(lista.iter().map(ordenado).collect()),
        otro => otro.clone(),
    }
}

//! Comparación de JSON para comprobar que leer y reescribir no pierde nada.
//!
//! Los números se comparan por valor (`3` y `3.0` son iguales, como en Dart)
//! y el orden de las claves no importa.

use serde_json::Value;

/// Devuelve las rutas JSON donde `a` y `b` difieren (vacío si son iguales).
pub fn diferencias(a: &Value, b: &Value) -> Vec<String> {
    let mut salida = Vec::new();
    comparar("$", a, b, &mut salida);
    salida
}

fn comparar(ruta: &str, a: &Value, b: &Value, salida: &mut Vec<String>) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            if x.as_f64() != y.as_f64() {
                salida.push(format!("{ruta}: {x} ≠ {y}"));
            }
        }
        (Value::Object(x), Value::Object(y)) => comparar_objetos(ruta, x, y, salida),
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                salida.push(format!("{ruta}: {} elementos ≠ {}", x.len(), y.len()));
                return;
            }
            for (i, (ex, ey)) in x.iter().zip(y).enumerate() {
                comparar(&format!("{ruta}[{i}]"), ex, ey, salida);
            }
        }
        _ if a != b => salida.push(format!("{ruta}: {a} ≠ {b}")),
        _ => {}
    }
}

fn comparar_objetos(
    ruta: &str,
    x: &serde_json::Map<String, Value>,
    y: &serde_json::Map<String, Value>,
    salida: &mut Vec<String>,
) {
    for (clave, vx) in x {
        match y.get(clave) {
            Some(vy) => comparar(&format!("{ruta}.{clave}"), vx, vy, salida),
            None => salida.push(format!("{ruta}.{clave}: falta en la copia")),
        }
    }
    // Un campo nuevo con valor vacío es lo mismo que haría Dart al reescribir
    // un snapshot antiguo (escribe siempre todos sus campos).
    for (clave, vy) in y.iter().filter(|(c, _)| !x.contains_key(*c)) {
        if !es_vacio(vy) {
            salida.push(format!("{ruta}.{clave}: sobra en la copia ({vy})"));
        }
    }
}

fn es_vacio(valor: &Value) -> bool {
    match valor {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(t) => t.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn numeros_y_orden_de_claves_no_importan() {
        assert!(diferencias(&json!({"a": 3, "b": [1]}), &json!({"b": [1.0], "a": 3.0})).is_empty());
    }

    #[test]
    fn detecta_campos_perdidos() {
        assert_eq!(diferencias(&json!({"a": 1}), &json!({})).len(), 1);
        assert!(diferencias(&json!({}), &json!({"nuevo": false})).is_empty());
        assert_eq!(diferencias(&json!({}), &json!({"nuevo": true})).len(), 1);
    }
}

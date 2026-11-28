use serde_json::json;
use todo_dominio::biblioteca::ElementoBiblioteca;

use super::orden::{nombres_distintos, ordenar, primer_numero, Orden};
use super::textos;

fn obra(id: &str, titulo: &str, fecha: &str, extra: serde_json::Value) -> ElementoBiblioteca {
    let mut v = json!({"id": id, "type": "book", "title": titulo, "status": "completed", "completedDate": fecha});
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        o.extend(e.clone());
    }
    serde_json::from_value(v).unwrap()
}

#[test]
fn recientes_junta_sagas_por_numero() {
    let lista = [
        obra("a", "Dune 2", "2026-05-01T00:00:00.000", json!({"collectionName": "Dune", "collectionNumber": 2})),
        obra("b", "Suelto", "2026-04-01T00:00:00.000", json!({})),
        obra("c", "Dune 1", "2026-01-01T00:00:00.000", json!({"collectionName": "Dune", "collectionNumber": 1})),
        obra("d", "La Odisea", "2026-03-01T00:00:00.000", json!({"author": "Homero"})),
        obra("e", "La Ilíada", "2025-03-01T00:00:00.000", json!({"author": "Homero"})),
    ];
    let ids: Vec<&str> = ordenar(&lista, Orden::Recientes, &|_| -1.0).iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["c", "a", "b", "d", "e"]);
    let az: Vec<&str> = ordenar(&lista, Orden::TituloAsc, &|_| -1.0).iter().map(|e| e.id.as_str()).collect();
    assert_eq!(az, ["c", "a", "e", "d", "b"]);
}

#[test]
fn textos_y_numeros() {
    assert_eq!(primer_numero(Some("unas 320 páginas")), 320);
    assert_eq!(textos::valoracion(4.0), "4");
    assert_eq!(textos::valoracion(3.5), "3.5");
    assert_eq!(nombres_distintos([Some(" b "), Some("A"), None, Some("b"), Some("")]), ["A", "b"]);
    assert_eq!(Orden::Pais.efectivo(None), Orden::Recientes);
}

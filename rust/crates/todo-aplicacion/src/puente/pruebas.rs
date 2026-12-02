use chrono::NaiveDate;
use serde_json::{json, Value};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoTarea};
use todo_dominio::Estado;

use super::*;

fn espacio(resto: &str) -> Espacio {
    let json = format!(r#"{{"daySettings":{{"dayEndsAtHour":5,"nextDayVisibleAtHour":10}}{resto}}}"#);
    let estado: Estado = serde_json::from_str(&json).unwrap();
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap().and_hms_opt(12, 0, 0).unwrap();
    Espacio::con_reloj(estado, ahora)
}

fn tarea(id: &str, padre: Option<&str>) -> Value {
    json!({"id": id, "title": id, "description": null, "scheduledAt": null, "parentTaskId": padre, "calendarLink": null, "completedAt": null})
}

fn orden(e: &mut Espacio, nombre: &str, argumentos: Value) -> Resultado {
    let Value::Object(argumentos) = argumentos else { panic!("argumentos") };
    ejecutar(e, nombre, &argumentos)
}

#[test]
fn la_huella_ordena_las_claves_como_dart() {
    let valor = json!({"b": 1, "a": [2, {"d": "x", "c": true}]});
    assert_eq!(huella(&valor), "3c42777443c2ef58b2aaa639ad87a62234bc5f75f54850ee05bfe36d513b81db");
}

#[test]
fn el_kindle_marca_una_familia_y_repetir_no_la_vuelve_a_aplicar() {
    let tareas = json!([tarea("a", None), tarea("b", Some("a"))]);
    let mut e = espacio(&format!(r#","tasks":{tareas}"#));
    let agenda = orden(&mut e, "get_kindle_agenda", json!({})).unwrap().cuerpo;
    let primera = &agenda["days"][0]["tasks"][0];
    assert_eq!(primera["id"], "a");
    assert_eq!(primera["subtasks"][0]["id"], "b");
    let marca = json!({"request_id": "marca-0001", "root_task_id": "a", "occurrence_date": "2026-11-27", "expected_version": primera["task_version"], "task_ids": ["a"]});
    let hecho = orden(&mut e, "complete_kindle_group", marca.clone()).unwrap();
    assert!(hecho.guardar);
    assert_eq!(hecho.cuerpo["status"], "saved");
    assert!(e.estado.tareas.iter().all(|t| t.estado == EstadoTarea::Completada));
    let repetido = orden(&mut e, "complete_kindle_group", marca).unwrap();
    assert!(!repetido.guardar);
    assert_eq!(repetido.cuerpo, hecho.cuerpo);
    let otra = json!({"request_id": "marca-0001", "root_task_id": "b", "occurrence_date": "2026-11-27", "expected_version": "x", "task_ids": ["b"]});
    assert!(orden(&mut e, "complete_kindle_group", otra).is_err());
}

#[test]
fn una_version_vieja_es_un_conflicto_sin_cambios() {
    let mut e = espacio(&format!(r#","tasks":[{}]"#, tarea("a", None)));
    let marca = json!({"request_id": "marca-0002", "root_task_id": "a", "occurrence_date": "2026-11-27", "expected_version": "vieja", "task_ids": ["a"]});
    let respuesta = orden(&mut e, "complete_kindle_group", marca).unwrap();
    assert_eq!(respuesta.cuerpo["status"], "conflict");
    assert!(!respuesta.guardar);
    assert_eq!(e.estado.tareas[0].estado, EstadoTarea::Activa);
}

fn lote(secuencia: i64, progreso: f64) -> Value {
    json!({
        "request_id": format!("lectura-{secuencia:04}"), "document_id": "0123456789abcdef0123456789abcdef", "source_id": "kindle-01",
        "sequence": secuencia, "title": "Dune", "author": "Frank Herbert", "observed_at": 1_700_000_000 + secuencia,
        "progress": progreso, "page": "12", "position": "", "quotes": [{"anchor": "p1", "text": "El miedo mata la mente.", "note": "", "page": "12", "chapter": "", "created_at": ""}],
    })
}

#[test]
fn la_lectura_se_enlaza_por_titulo_y_autor_y_empieza_el_libro() {
    let libro = json!({"id": "l1", "type": "book", "title": "Dune", "author": "Frank Herbert", "status": "pending"});
    let mut e = espacio(&format!(r#","libraryItems":[{libro}]"#));
    let respuesta = orden(&mut e, "sync_kindle_book", lote(1, 0.2)).unwrap();
    assert_eq!(respuesta.cuerpo["library_item_id"], "l1");
    let lectura = e.estado.biblioteca[0].reading.clone().unwrap();
    assert_eq!(lectura["progress"], json!(0.2));
    assert_eq!(lectura["quotes"].as_array().unwrap().len(), 1);
    assert_eq!(e.estado.biblioteca[0].estado, EstadoBiblioteca::EnCurso);
    orden(&mut e, "sync_kindle_book", lote(1, 0.9).as_object().map(|m| {
        let mut m = m.clone();
        m.insert("request_id".into(), "lectura-otra".into());
        Value::Object(m)
    }).unwrap()).unwrap();
    assert_eq!(e.estado.biblioteca[0].reading.as_ref().unwrap()["progress"], json!(0.2));
}

#[test]
fn el_mcp_crea_completa_y_anota() {
    let mut e = espacio("");
    let creada = orden(&mut e, "create_task", json!({"request_id": "crear-0001", "title": " Comprar pan ", "priority": "high"})).unwrap().cuerpo;
    assert_eq!(creada["created"]["title"], "Comprar pan");
    let id = creada["created"]["id"].as_str().unwrap().to_owned();
    let version = creada["created"]["task_version"].clone();
    orden(&mut e, "complete_task", json!({"request_id": "hecha-0001", "task_id": id, "expected_version": version})).unwrap();
    assert_eq!(e.estado.tareas[0].estado, EstadoTarea::Completada);
    let nota = orden(&mut e, "create_note", json!({"request_id": "nota-0001", "content": "Idea", "is_pinned": true})).unwrap().cuerpo;
    assert_eq!(nota["created"]["content"], "Idea");
    assert!(e.estado.notas[0].fijada);
    assert!(orden(&mut e, "create_task", json!({"request_id": "x"})).is_err());
    assert!(orden(&mut e, "list_tasks", json!({"date": "today"})).unwrap().cuerpo["tasks"].as_array().unwrap().len() == 1);
}

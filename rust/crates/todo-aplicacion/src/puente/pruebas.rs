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
    orden(
        &mut e,
        "sync_kindle_book",
        lote(1, 0.9)
            .as_object()
            .map(|m| {
                let mut m = m.clone();
                m.insert("request_id".into(), "lectura-otra".into());
                Value::Object(m)
            })
            .unwrap(),
    )
    .unwrap();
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

#[test]
fn el_mcp_anade_edita_y_borra_obras_de_biblioteca() {
    let mut e = espacio(r#","libraryItems":[]"#);
    let alta = json!({"request_id": "libro-0001", "type": "book", "title": " Dune ", "author": "Frank Herbert", "pages": "600", "current_page": 120, "status": "inProgress"});
    let hecho = orden(&mut e, "create_library_item", alta.clone()).unwrap();
    assert!(hecho.guardar);
    let creada = &hecho.cuerpo["created"];
    assert_eq!(creada["title"], "Dune");
    assert_eq!(creada["author"], "Frank Herbert");
    assert_eq!(creada["creatorOrDirector"], "Libro");
    assert_eq!(creada["reading"]["page"], "120");
    assert_eq!(orden(&mut e, "create_library_item", alta).unwrap().cuerpo, hecho.cuerpo);
    assert_eq!(e.estado.biblioteca.len(), 1);
    let id = creada["id"].as_str().unwrap().to_owned();
    editar_y_borrar_dune(&mut e, &id);
}

/// Segunda mitad de la prueba anterior: versión, edición y borrado.
fn editar_y_borrar_dune(e: &mut Espacio, id: &str) {
    let leida = orden(e, "read_content", json!({"section": "biblioteca"})).unwrap().cuerpo;
    let version = leida["items"][0]["item_version"].clone();
    let vieja = json!({"request_id": "libro-0002", "item_id": id, "expected_version": "x", "rating": 4.5});
    assert!(orden(e, "update_library_item", vieja).is_err());
    let cambio = json!({"request_id": "libro-0003", "item_id": id, "expected_version": version, "status": "completed", "completed_date": "2026-11-20", "rating": 4.5, "note": null});
    let editada = orden(e, "update_library_item", cambio).unwrap().cuerpo;
    assert_eq!(editada["item"]["status"], "completed");
    assert_eq!(editada["item"]["rating"], json!(4.5));
    assert_eq!(e.estado.biblioteca[0].estado, EstadoBiblioteca::Completado);
    assert_eq!(e.estado.biblioteca[0].anio(), Some(2026));

    let mala = json!({"request_id": "libro-0004", "item_id": id, "expected_version": editada["item"]["item_version"], "format": "Pergamino"});
    assert!(orden(e, "update_library_item", mala).is_err());
    let sin_confirmar = json!({"request_id": "libro-0005", "item_id": id, "expected_version": editada["item"]["item_version"]});
    assert!(orden(e, "delete_library_item", sin_confirmar).is_err());
    let borrar = json!({"request_id": "libro-0006", "item_id": id, "expected_version": editada["item"]["item_version"], "confirm": true});
    assert_eq!(orden(e, "delete_library_item", borrar).unwrap().cuerpo["deleted_titles"][0], "Dune");
    assert!(e.estado.biblioteca.is_empty());
}

#[test]
fn un_juego_nuevo_va_a_pc_y_una_pagina_imposible_no_crea_nada() {
    let mut e = espacio(r#","libraryItems":[]"#);
    let juego = orden(&mut e, "create_library_item", json!({"request_id": "juego-0001", "type": "game", "title": "Hades"})).unwrap().cuerpo;
    assert_eq!(juego["created"]["platform"], "PC");
    assert_eq!(juego["created"]["status"], "pending");
    let libro = json!({"request_id": "libro-0007", "type": "book", "title": "Corto", "pages": "50", "current_page": 80});
    assert!(orden(&mut e, "create_library_item", libro).is_err());
    assert_eq!(e.estado.biblioteca.len(), 1);
    assert!(orden(&mut e, "create_library_item", json!({"request_id": "juego-0002", "type": "game", "title": "X", "campo": 1})).is_err());
}

struct SinCopia;

impl crate::biblioteca::colecciones::Portadas for SinCopia {
    fn copiar(&self, origen: &str) -> Option<String> {
        Some(format!("copia/{origen}"))
    }
}

#[test]
fn el_mcp_consulta_y_cambia_colecciones() {
    let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/colecciones/colecciones.json");
    let cat = crate::biblioteca::colecciones::Catalogo::desde_json(&std::fs::read_to_string(ruta).unwrap());
    let cx = Contexto { catalogo: &cat, portadas: &SinCopia };
    let mut e = espacio(r#","libraryItems":[]"#);
    let orden_cx = |e: &mut Espacio, nombre: &str, argumentos: Value| {
        let Value::Object(argumentos) = argumentos else { panic!("argumentos") };
        ejecutar_con(e, nombre, &argumentos, Some(&cx))
    };
    assert!(orden(&mut e, "list_collections", json!({})).is_err(), "sin catálogo no se atiende");
    let lista = orden_cx(&mut e, "list_collections", json!({"query": "bioshock"})).unwrap().cuerpo;
    assert_eq!(lista["collections"][0]["id"], "bioshock");
    assert_eq!(lista["collections"][0]["not_in_library"], 3);
    let saga = orden_cx(&mut e, "get_collection", json!({"collection_id": "bioshock"})).unwrap().cuerpo["collection"].clone();
    let obra = &saga["groups"][0]["works"][0];
    assert_eq!(obra["work_key"], "bioshock/bioshock-remastered");
    assert!(obra["library_status"].is_null());

    let marca = json!({"request_id": "coleccion-1", "collection_id": "bioshock", "expected_version": saga["collection_version"], "work_key": "bioshock/bioshock-remastered", "status": "completed"});
    let hecho = orden_cx(&mut e, "set_collection_work_status", marca).unwrap();
    assert!(hecho.guardar);
    assert_eq!(e.estado.biblioteca.len(), 1);
    assert_eq!(e.estado.biblioteca[0].estado, EstadoBiblioteca::Completado);
    assert_eq!(e.estado.biblioteca[0].claves_catalogo[0], "bioshock/bioshock-remastered");
    let version = hecho.cuerpo["collection"]["collection_version"].clone();
    assert_eq!(hecho.cuerpo["collection"]["groups"][0]["works"][0]["library_status"], "completed");
    editar_y_quitar_bioshock(&mut e, &saga, &version, &orden_cx);
}

/// Segunda mitad de la prueba anterior: editar una obra y quitar hasta deshacer la colección.
fn editar_y_quitar_bioshock(e: &mut Espacio, saga: &Value, version: &Value, orden_cx: &dyn Fn(&mut Espacio, &str, Value) -> Resultado) {
    let vieja = json!({"request_id": "coleccion-2", "collection_id": "bioshock", "expected_version": saga["collection_version"], "work_key": "bioshock/bioshock-infinite", "hidden": true});
    assert!(orden_cx(e, "set_collection_work_hidden", vieja).is_err());
    let edicion = json!({"request_id": "coleccion-3", "collection_id": "bioshock", "expected_version": version, "work_key": "bioshock/bioshock-infinite", "note": "Nota propia"});
    let editada = orden_cx(e, "edit_collection_work", edicion).unwrap().cuerpo;
    let infinite = editada["collection"]["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["works"].as_array().unwrap().clone())
        .find(|o| o["work_key"] == "bioshock/bioshock-infinite")
        .unwrap();
    assert_eq!(infinite["note"], "Nota propia");
    assert_eq!(infinite["edited"], true);

    let quitar = |clave: &str, version: &Value, id: &str| json!({"request_id": id, "collection_id": "bioshock", "expected_version": version, "work_key": clave, "hidden": true});
    let v = editada["collection"]["collection_version"].clone();
    let r = orden_cx(e, "set_collection_work_hidden", quitar("bioshock/bioshock-infinite", &v, "coleccion-4")).unwrap().cuerpo;
    let v = r["collection"]["collection_version"].clone();
    let r = orden_cx(e, "set_collection_work_hidden", quitar("bioshock/bioshock-2-remastered", &v, "coleccion-5")).unwrap().cuerpo;
    assert_eq!(r["collection_dissolved"], true);
    assert!(e.estado.biblioteca[0].saga.is_none());
    assert!(orden_cx(e, "get_collection", json!({"collection_id": "bioshock"})).is_err());
}

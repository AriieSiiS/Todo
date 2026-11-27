use chrono::{NaiveDate, NaiveDateTime};
use todo_dominio::Estado;

use crate::calendario::{dias_rejilla, es_de_todo_el_dia, mover_mes, rango, IconoEntrada};
use crate::calendario_cambios::DatosEvento;
use crate::Espacio;

fn momento(texto: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M").unwrap_or_default()
}

fn dia(a: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, d).unwrap_or_default()
}

fn espacio(json: &str) -> Espacio {
    let estado: Estado = serde_json::from_str(json).unwrap_or_else(|e| panic!("estado de prueba: {e}"));
    Espacio::con_reloj(estado, momento("2026-11-26 12:00"))
}

const DATOS: &str = r#"{
  "tasks": [
    {"id":"t1","title":"Bloque","scheduledAt":"2026-11-26T10:00:00.000","timeBlockMinutes":90,"status":"active","categoryIds":["c1"]},
    {"id":"t2","title":"Sin hora","scheduledAt":"2026-11-27T00:00:00.000","status":"active"},
    {"id":"t3","title":"Hecha","scheduledAt":"2026-11-26T09:00:00.000","status":"completed"},
    {"id":"t4","title":"Archivada","scheduledAt":"2026-11-26T09:00:00.000","status":"archived"},
    {"id":"t5","title":"Hija","scheduledAt":"2026-11-26T09:00:00.000","status":"active","parentTaskId":"t1"}
  ],
  "categories": [{"id":"c1","name":"Casa","color":4282417407,"icon":"home","active":true}],
  "calendarEvents": [
    {"id":"e1","calendarId":"primary","title":"Reunión","startAt":"2026-11-26T11:00:00.000","endAt":"2026-11-26T12:00:00.000","googleEventId":"g1"},
    {"id":"e2","calendarId":"primary","title":"Cumpleaños","startAt":"2026-11-26T00:00:00.000","endAt":"2026-11-27T00:00:00.000"}
  ],
  "calendarSettings": {"connected": true, "selectedCalendarId": "primary"}
}"#;

#[test]
fn entradas_de_tareas_y_eventos() {
    let e = espacio(DATOS);
    let entradas = e.entradas_calendario();
    let ids: Vec<&str> = entradas.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["e2", "t3", "t1", "e1", "t2"]);
    let bloque = &entradas[2];
    assert_eq!(bloque.hora(), "10:00–11:30");
    assert_eq!(bloque.solapes, ["Reunión"]);
    assert_eq!(bloque.categoria.as_deref(), Some("Casa"));
    assert_eq!(bloque.fondo >> 24, 41);
    assert_eq!(entradas[4].hora(), "–");
    assert!(entradas[4].de_todo_el_dia_en(dia(2026, 11, 27)));
    assert!(entradas[0].todo_el_dia);
    assert_eq!(entradas[0].icono, IconoEntrada::EventoDia);
    assert!(entradas[0].de_todo_el_dia_en(dia(2026, 11, 26)));
    assert!(!entradas[0].de_todo_el_dia_en(dia(2026, 11, 27)));
}

#[test]
fn fechas_del_calendario() {
    assert!(es_de_todo_el_dia(momento("2026-11-26 00:00"), momento("2026-11-27 00:00")));
    assert!(!es_de_todo_el_dia(momento("2026-11-26 00:00"), momento("2026-11-26 10:00")));
    assert_eq!(mover_mes(dia(2026, 1, 1), -1), dia(2025, 12, 1));
    assert_eq!(mover_mes(dia(2026, 12, 1), 1), dia(2027, 1, 1));
    let rejilla = dias_rejilla(dia(2026, 11, 1));
    assert_eq!((rejilla[0], rejilla[41]), (dia(2026, 10, 26), dia(2026, 12, 6)));
    assert_eq!(rango(dia(2026, 12, 2), dia(2026, 12, 6)), "2 – 6 dic");
    assert_eq!(rango(dia(2026, 11, 30), dia(2026, 12, 6)), "30 nov – 6 dic");
}

#[test]
fn mover_y_reservar() {
    let mut e = espacio(DATOS);
    e.reprogramar("t1", true, momento("2026-11-30 00:00"), true);
    let programada = e.estado.tarea("t1").and_then(|t| t.programada.clone()).map(|f| f.componentes());
    assert_eq!(programada, Some(momento("2026-11-30 10:00")));
    e.reprogramar("e1", false, momento("2026-11-28 16:00"), false);
    let evento = e.estado.eventos.iter().find(|x| x.id == "e1").cloned();
    assert_eq!(evento.as_ref().and_then(|x| x.fin.clone()).map(|f| f.componentes()), Some(momento("2026-11-28 17:00")));
    assert!(evento.is_some_and(|x| x.extra.contains_key("localUpdatedAt")));
    e.reservar_bloque("t2", momento("2026-11-27 18:00"), 45);
    assert_eq!(e.propuesta_bloque("t2", momento("2026-11-20 00:00")), (momento("2026-11-27 18:00"), 45));
    assert_eq!(e.propuesta_bloque("t3", momento("2026-11-20 00:00")), (momento("2026-11-20 10:00"), 60));
    e.quitar_bloque("t2");
    assert!(!e.tiene_bloque("t2"));
}

#[test]
fn eventos_propios() {
    let mut e = espacio(DATOS);
    let datos = DatosEvento { titulo: "  ".into(), inicio: momento("2026-11-29 10:00"), fin: momento("2026-11-29 09:00"), descripcion: " ".into() };
    let id = e.crear_evento(&datos);
    let creado = e.estado.eventos.iter().find(|x| x.id == id).cloned();
    assert_eq!(creado.as_ref().map(|x| x.titulo.as_str()), Some("Evento sin título"));
    assert_eq!(creado.as_ref().and_then(|x| x.fin.clone()).map(|f| f.componentes()), Some(momento("2026-11-29 11:00")));
    assert_eq!(creado.and_then(|x| x.calendario), Some("primary".into()));
    e.borrar_evento("e1");
    let pendientes = e.estado.extra.get("calendarSettings").and_then(|c| c.get("pendingDeletions")).cloned();
    assert!(pendientes.is_some_and(|p| p.get("g1").is_some()));
}

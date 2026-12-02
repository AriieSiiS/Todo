use chrono::{NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
use todo_dominio::calendario::{CambioRemoto, DeltaRemoto, EventoCalendario};
use todo_dominio::Estado;

use crate::Espacio;

const DATOS: &str = r#"{
  "tasks": [{"id":"t1","title":"Tarea","scheduledAt":"2026-11-26T10:00:00.000","status":"active"}],
  "calendarEvents": [
    {"id":"e1","calendarId":"primary","title":"De Google","startAt":"2026-11-26T11:00:00.000","endAt":"2026-11-26T12:00:00.000","googleEventId":"g1"},
    {"id":"e2","calendarId":"primary","title":"Editado aquí","startAt":"2026-11-27T11:00:00.000","endAt":"2026-11-27T12:00:00.000","googleEventId":"g2","localUpdatedAt":"2026-11-26T10:00:00.000000Z"},
    {"id":"e3","calendarId":"primary","title":"Solo en Todo","startAt":"2026-11-28T11:00:00.000","endAt":"2026-11-28T12:00:00.000"},
    {"id":"e4","calendarId":"primary","title":"Ya no está","startAt":"2026-11-29T11:00:00.000","endAt":"2026-11-29T12:00:00.000","googleEventId":"g4"}
  ],
  "calendarSettings": {"connected": true, "selectedCalendarId": "primary", "syncToken": "viejo", "pendingDeletions": {"g9": "2026-11-26T09:00:00.000000Z"}}
}"#;

fn espacio() -> Espacio {
    let estado: Estado = serde_json::from_str(DATOS).unwrap_or_else(|e| panic!("estado de prueba: {e}"));
    let ahora = NaiveDateTime::parse_from_str("2026-11-26 12:00", "%Y-%m-%d %H:%M").unwrap_or_default();
    Espacio::con_reloj(estado, ahora)
}

fn remoto(id: &str, titulo: &str, actualizado: &str) -> EventoCalendario {
    serde_json::from_value(json!({"id": id, "calendarId": "primary", "title": titulo, "startAt": "2026-11-27T11:00:00.000",
        "endAt": "2026-11-27T12:00:00.000", "googleEventId": id, "googleUpdatedAt": actualizado}))
    .unwrap_or_else(|e| panic!("evento: {e}"))
}

fn cambio(id: &str, evento: Option<EventoCalendario>, hora: u32) -> CambioRemoto {
    CambioRemoto { google_id: id.into(), actualizado: Utc.with_ymd_and_hms(2026, 11, 26, hora, 0, 0).single(), evento }
}

fn titulos(e: &Espacio) -> Vec<&str> {
    e.estado.eventos.iter().map(|x| x.titulo.as_str()).collect()
}

#[test]
fn trae_cambios_de_google() {
    let mut e = espacio();
    let lectura = e.google_lectura();
    assert_eq!(lectura.sync_token, "", "sin lectura completa previa se lee la ventana entera");
    let delta = DeltaRemoto {
        cambios: vec![
            cambio("g1", Some(remoto("g1", "Cambiado en Google", "2026-11-26T11:00:00.000Z")), 11),
            // Más antiguo que la edición local: gana Todo.
            cambio("g2", Some(remoto("g2", "Viejo de Google", "2026-11-26T08:00:00.000Z")), 8),
            cambio("g5", Some(remoto("g5", "Nuevo", "2026-11-26T11:00:00.000Z")), 11),
            // Borrado en Todo y no cambiado después en Google: sigue pendiente.
            cambio("g9", Some(remoto("g9", "Borrado aquí", "2026-11-26T08:00:00.000Z")), 8),
        ],
        sync_token: "nuevo".into(),
        completo: true,
    };
    e.google_aplicar(&delta, &lectura);
    assert_eq!(titulos(&e), ["Cambiado en Google", "Editado aquí", "Solo en Todo", "Nuevo"]);
    assert_eq!(e.estado.eventos[0].id, "e1");
    let ajustes = e.estado.extra.get("calendarSettings").cloned().unwrap_or_default();
    assert_eq!(ajustes["syncToken"], json!("nuevo"));
    assert!(ajustes["pendingDeletions"].get("g9").is_some());
    assert!(ajustes["lastFullSyncAt"].is_string());
    assert!(!e.google_lectura().sync_token.is_empty());
}

#[test]
fn borrado_en_google() {
    let mut e = espacio();
    let lectura = e.google_lectura();
    let delta = DeltaRemoto { cambios: vec![cambio("g1", None, 11), cambio("g2", None, 9)], sync_token: "t".into(), completo: false };
    e.google_aplicar(&delta, &lectura);
    // g1 se borra; g2 se editó aquí después del borrado: se volverá a crear.
    assert_eq!(titulos(&e), ["Editado aquí", "Solo en Todo", "Ya no está"]);
    assert_eq!(e.estado.eventos[0].extra.get("googleEventId"), Some(&Value::Null));
}

#[test]
fn envio_y_respuesta() {
    let mut e = espacio();
    let envio = e.google_envio();
    assert_eq!(envio.borrados, ["g9"]);
    let ids: Vec<&str> = envio.eventos.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["e2", "e3"]);
    e.google_evento_subido(&envio.eventos[1], "g3", None);
    e.google_borrado_hecho("g9");
    let e3 = e.estado.eventos.iter().find(|x| x.id == "e3").cloned();
    assert_eq!(e3.and_then(|x| x.extra.get("googleEventId").cloned()), Some(json!("g3")));
    assert_eq!(e.google_envio().borrados.len(), 0);
    e.google_terminar("", true);
    assert!(e.estado.extra["calendarSettings"]["lastSyncAt"].is_string());
}

#[test]
fn tareas_enlazadas_y_desconectar() {
    let mut e = espacio();
    e.google_marcar_tarea("t1");
    assert_eq!(e.google_tareas_pendientes(), ["t1"]);
    let datos = e.google_tarea("t1").unwrap_or_else(|| panic!("tarea"));
    assert_eq!((datos.calendario.as_str(), datos.evento), ("primary", None));
    e.google_tarea_enviada("t1", "primary", Ok("ev1".into()));
    assert!(e.google_tareas_pendientes().is_empty());
    assert_eq!(e.google_tarea("t1").and_then(|t| t.evento), Some("ev1".into()));
    e.google_desconectar();
    assert_eq!(titulos(&e), ["Solo en Todo"]);
    assert!(!e.google_activo());
}

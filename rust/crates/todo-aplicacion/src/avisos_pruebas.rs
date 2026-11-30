use chrono::NaiveDate;

use super::*;
use todo_dominio::Estado;

const AJUSTES: &str = r#""notificationSettings":{"notificationsEnabled":true,"dayStartReminderEnabled":false,"dayEndReminderEnabled":false},
    "daySettings":{"dayEndsAtHour":3,"nextDayVisibleAtHour":10}"#;

fn espacio(resto: &str) -> Espacio {
    let estado: Estado = serde_json::from_str(&format!("{{{AJUSTES},{resto}}}")).unwrap();
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap().and_hms_opt(12, 0, 0).unwrap();
    Espacio::con_reloj(estado, ahora)
}

fn tarea(id: &str, cuando: &str, reglas: &str) -> String {
    format!(r#"{{"id":"{id}","title":"Tarea {id}","scheduledAt":"{cuando}","status":"active","reminderRules":{reglas}}}"#)
}

fn hora(texto: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M").unwrap()
}

#[test]
fn aviso_de_tarea_antes_y_a_la_hora() {
    let reglas = r#"[{"minutesBefore":30,"enabled":true},{"triggerMode":"atTime","enabled":true,"deliveryMode":"important"},
        {"minutesBefore":5,"enabled":false}]"#;
    let e = espacio(&format!(r#""tasks":[{}]"#, tarea("a", "2026-11-27T18:00:00.000", reglas)));
    let planes = e.planes_de_aviso();
    assert_eq!(planes.len(), 2);
    assert_eq!(planes[0].cuando, hora("2026-11-27 17:30"));
    assert_eq!(planes[0].cuerpo, "Programada para las 18:00");
    assert!(!planes[0].importante);
    assert!(planes[1].importante);
    assert_eq!(planes[1].tarea.as_deref(), Some("a"));
    assert_eq!(e.avisos_de_tareas_programados(), 2);
}

#[test]
fn sin_avisos_pasados_repetidos_ni_desactivados() {
    let reglas = r#"[{"minutesBefore":30,"enabled":true},{"minutesBefore":30,"enabled":true,"deliveryMode":"important"}]"#;
    let tareas = [tarea("pasada", "2026-11-27T12:10:00.000", reglas), tarea("doble", "2026-11-28T10:00:00.000", reglas)];
    let e = espacio(&format!(r#""tasks":[{}]"#, tareas.join(",")));
    assert_eq!(e.planes_de_aviso().len(), 1);
    let apagados = espacio(r#""tasks":[]"#);
    let mut estado = apagados.estado.clone();
    estado.extra.insert("notificationSettings".into(), serde_json::json!({"notificationsEnabled": false, "dayStartReminderEnabled": true}));
    assert!(Espacio::con_reloj(estado, apagados.ahora()).planes_de_aviso().is_empty());
}

#[test]
fn rutina_pausada_no_avisa() {
    let padre = r#"{"id":"r","title":"Rutina","status":"archived","routinePaused":true}"#;
    let hija = tarea("h", "2026-11-28T10:00:00.000", r#"[{"minutesBefore":0,"enabled":true}]"#).replace(r#""id":"h""#, r#""id":"h","parentTaskId":"r""#);
    let e = espacio(&format!(r#""tasks":[{padre},{hija}]"#));
    assert!(e.planes_de_aviso().is_empty());
}

#[test]
fn avisos_diarios_y_cobros() {
    let resto = r#""tasks":[{"id":"t","title":"T","status":"active"}],"notes":[{"id":"n","createdAt":"2026-11-27T09:00:00.000","status":"inbox"}],
        "fixedPayments":[{"id":"p","name":"Luz","amount":42.5,"nextPaymentDate":"2026-12-05T00:00:00.000","reminderDaysBefore":1,"isActive":true}]"#;
    let mut e = espacio(resto);
    e.poner_aviso(Aviso::ComienzoDelDia, true);
    e.poner_aviso(Aviso::CierreDelDia, true);
    let planes = e.planes_de_aviso();
    let comienzos: Vec<_> = planes.iter().filter(|p| p.titulo == "Comienza tu día real").collect();
    assert_eq!(comienzos.len(), 44, "el de hoy a las 10:00 ya pasó");
    assert_eq!(comienzos[0].cuando, hora("2026-11-28 10:00"));
    assert_eq!(comienzos[0].id, 100_000_000 + 20_261_128);
    assert_eq!(comienzos[0].cuerpo, "Tienes 1 tareas activas para revisar.");
    let cierre = planes.iter().find(|p| p.titulo.starts_with("Notas pendientes")).unwrap();
    assert_eq!(cierre.cuando, hora("2026-11-28 02:00"));
    let cobro = planes.iter().find(|p| p.titulo == "Próximo cobro: Luz").unwrap();
    assert_eq!(cobro.cuando, hora("2026-12-04 09:00"));
    assert_eq!(cobro.cuerpo, "Se cobra mañana (42,50 €).");
    assert!(planes.windows(2).all(|w| w[0].cuando <= w[1].cuando));
}

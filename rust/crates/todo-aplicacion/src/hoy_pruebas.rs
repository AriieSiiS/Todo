use super::*;
use todo_dominio::Estado;

fn espacio(tareas: &str) -> Espacio {
    let json = format!(r#"{{"tasks":{tareas},"daySettings":{{"dayEndsAtHour":3,"nextDayVisibleAtHour":10}}}}"#);
    let estado: Estado = serde_json::from_str(&json).unwrap();
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap().and_hms_opt(12, 0, 0).unwrap();
    Espacio::con_reloj(estado, ahora)
}

const NULOS: &str = r#""description":null,"timeBlockMinutes":null,"calendarLink":null,"reminderRule":null,
    "completedAt":null,"sourcePlantId":null,"sourcePlantCareRoutineId":null"#;

fn tarea(id: &str, resto: &str) -> String {
    format!(r#"{{"id":"{id}","title":"{id}",{NULOS},"scheduledAt":null,"parentTaskId":null{resto}}}"#)
}

#[test]
fn completar_y_reabrir_una_tarea_con_subtareas() {
    let tareas = format!("[{},{}]", tarea("a", ""), tarea("b", "").replace(r#""parentTaskId":null"#, r#""parentTaskId":"a""#));
    let mut e = espacio(&tareas);
    e.alternar_tarea("a");
    assert_eq!(e.estado.tareas[0].estado, EstadoTarea::Completada);
    assert_eq!(e.estado.tareas[1].estado, EstadoTarea::Completada);
    assert_eq!(e.completadas_del_dia(e.dia_logico()).len(), 1);
    e.alternar_tarea("a");
    assert_eq!(e.estado.tareas[1].estado, EstadoTarea::Activa);
}

#[test]
fn completar_una_rutina_guarda_la_ocurrencia_de_hoy() {
    let tareas = format!("[{}]", tarea("r", r#","recurrence":{"type":"daily","interval":1}"#));
    let mut e = espacio(&tareas);
    assert_eq!(e.tareas_del_dia(e.dia_logico()).len(), 1);
    e.alternar_tarea("r");
    assert!(e.estado.tareas[0].ocurrencias_completadas.contains_key("2026-11-27"));
    assert_eq!(e.tareas_del_dia(e.dia_logico()).len(), 0);
    let completadas = e.completadas_del_dia(e.dia_logico());
    assert_eq!(completadas[0].id, "r::2026-11-27");
    e.reabrir("r::2026-11-27");
    assert!(e.estado.tareas[0].ocurrencias_completadas.is_empty());
}

#[test]
fn avanzar_y_retroceder_el_dia() {
    let mut e = espacio("[]");
    e.avanzar_dia();
    assert_eq!(e.dia_logico(), NaiveDate::from_ymd_opt(2026, 11, 28).unwrap());
    e.retroceder_dia();
    e.retroceder_dia();
    assert_eq!(e.dia_logico(), NaiveDate::from_ymd_opt(2026, 11, 26).unwrap());
}

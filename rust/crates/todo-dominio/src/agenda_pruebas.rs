use super::*;
use crate::tarea::ReglaRecurrencia;

fn tarea(json: &str) -> Tarea {
    let base = r#"{"id":"t","title":"T","description":null,"scheduledAt":null,"timeBlockMinutes":null,
        "parentTaskId":null,"calendarLink":null,"reminderRule":null,"completedAt":null,
        "sourcePlantId":null,"sourcePlantCareRoutineId":null}"#;
    let mut valor: serde_json::Value = serde_json::from_str(base).unwrap();
    let extra: serde_json::Value = serde_json::from_str(json).unwrap();
    for (k, v) in extra.as_object().unwrap() {
        valor[k] = v.clone();
    }
    serde_json::from_value(valor).unwrap()
}

fn fecha(a: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, d).unwrap()
}

fn agenda(ajustes: &AjustesDia, ahora: NaiveDateTime) -> Agenda<'_> {
    Agenda { ajustes, ahora, dia_manual: None, dia_manual_desde: None }
}

#[test]
fn antes_del_fin_de_dia_sigue_siendo_ayer() {
    let ajustes = AjustesDia { fin_del_dia: 3, ..AjustesDia::default() };
    let a = agenda(&ajustes, fecha(2026, 11, 27).and_hms_opt(2, 59, 0).unwrap());
    assert_eq!(a.dia_logico(), fecha(2026, 11, 26));
    let b = agenda(&ajustes, fecha(2026, 11, 27).and_hms_opt(3, 0, 0).unwrap());
    assert_eq!(b.dia_logico(), fecha(2026, 11, 27));
}

#[test]
fn sin_fecha_aparece_hoy_y_atrasada_tambien() {
    let ajustes = AjustesDia::default();
    let a = agenda(&ajustes, fecha(2026, 11, 27).and_hms_opt(12, 0, 0).unwrap());
    let tareas = vec![
        tarea(r#"{"id":"a"}"#),
        tarea(r#"{"id":"b","scheduledAt":"2026-11-20T09:00:00.000"}"#),
        tarea(r#"{"id":"c","scheduledAt":"2026-11-30T09:00:00.000"}"#),
    ];
    let ids: Vec<_> = a.tareas_del_dia(&tareas, fecha(2026, 11, 27)).iter().map(|t| t.id.clone()).collect();
    assert_eq!(ids, vec!["a", "b"]);
}

#[test]
fn diaria_solo_hoy_y_no_si_ya_se_completo() {
    let ajustes = AjustesDia::default();
    let a = agenda(&ajustes, fecha(2026, 11, 27).and_hms_opt(12, 0, 0).unwrap());
    let mut t = tarea(r#"{"scheduledAt":"2026-01-01T08:00:00.000","recurrence":{"type":"daily","interval":1}}"#);
    assert_eq!(a.tareas_del_dia(std::slice::from_ref(&t), fecha(2026, 11, 27)).len(), 1);
    assert_eq!(a.tareas_del_dia(std::slice::from_ref(&t), fecha(2026, 11, 28)).len(), 0);
    t.ocurrencias_completadas.insert("2026-11-27".into(), "2026-11-27T10:00:00.000".into());
    assert_eq!(a.tareas_del_dia(std::slice::from_ref(&t), fecha(2026, 11, 27)).len(), 0);
}

#[test]
fn mensual_el_31_cae_en_el_ultimo_dia_del_mes() {
    let mut t = tarea(r#"{"scheduledAt":"2026-01-31T08:00:00.000"}"#);
    t.recurrencia = ReglaRecurrencia { tipo: TipoRecurrencia::Mensual, ..ReglaRecurrencia::default() };
    assert!(se_repite_el_dia(&t, fecha(2026, 2, 28)));
    assert!(!se_repite_el_dia(&t, fecha(2026, 2, 27)));
}

#[test]
fn semanal_cada_dos_semanas() {
    let mut t = tarea(r#"{"scheduledAt":"2026-11-02T08:00:00.000"}"#);
    t.recurrencia = ReglaRecurrencia { tipo: TipoRecurrencia::Semanal, intervalo: 2, ..ReglaRecurrencia::default() };
    assert!(se_repite_el_dia(&t, fecha(2026, 11, 16)));
    assert!(!se_repite_el_dia(&t, fecha(2026, 11, 9)));
}

use super::*;
use todo_dominio::Estado;

/// Viernes 27 de noviembre de 2026 a mediodía.
fn espacio(tareas: &[String]) -> Espacio {
    let json = format!(
        r#"{{"tasks":[{}],"categories":[{{"id":"c","name":"Casa"}}],"daySettings":{{"dayEndsAtHour":3,"nextDayVisibleAtHour":10}}}}"#,
        tareas.join(",")
    );
    let estado: Estado = serde_json::from_str(&json).unwrap();
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap().and_hms_opt(12, 0, 0).unwrap();
    Espacio::con_reloj(estado, ahora)
}

fn hecha(id: &str, programada: &str, completada: &str) -> String {
    format!(
        r#"{{"id":"{id}","title":"{id}","status":"completed","scheduledAt":{programada},"completedAt":{completada},"categoryIds":["c"],
        "description":null,"timeBlockMinutes":null,"calendarLink":null,"reminderRule":null,"parentTaskId":null,
        "sourcePlantId":null,"sourcePlantCareRoutineId":null}}"#
    )
}

#[test]
fn secciones_cifras_y_racha() {
    let e = espacio(&[
        hecha("hoy", r#""2026-11-27T09:00:00.000""#, r#""2026-11-27T10:15:00.000""#),
        hecha("ayer", r#""2026-11-26T00:00:00.000""#, "null"),
        hecha("lunes", r#""2026-11-23T08:00:00.000""#, r#""2026-11-23T08:30:00.000""#),
        hecha("vieja", "null", r#""2026-11-10T18:00:00.000""#),
    ]);
    let r = e.resumen_completadas();
    let ids = |i: usize| r.secciones[i].iter().map(|&n| r.todas[n].id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids(0), ["hoy"]);
    assert_eq!(ids(1), ["ayer", "lunes"]);
    assert_eq!(ids(2), ["vieja"]);
    assert_eq!((r.en_semana, r.total), (3, 4));
    // «vieja» no tiene fecha programada, así que cuenta como hoy.
    assert_eq!(r.racha, 2);
    // Las 00:00 del jueves caen antes del fin del día (3:00): cuentan como miércoles.
    assert_eq!(r.actividad, [1, 0, 1, 0, 1, 0, 0]);
    assert_eq!(r.dia_productivo(), "Viernes");
    assert_eq!(r.destacada.map(|(c, n)| (c.nombre.as_str(), n)), Some(("Casa", 4)));
    assert_eq!(etiqueta_hora(&r.todas[r.secciones[0][0]], r.hoy), "10:15");
    assert_eq!(etiqueta_hora(&r.todas[r.secciones[1][0]], r.hoy), "-");
    assert_eq!(etiqueta_hora(&r.todas[r.secciones[1][1]], r.hoy), "Lun 23, 08:30");
}

#[test]
fn textos_de_fechas() {
    let d = |m, dia| NaiveDate::from_ymd_opt(2026, m, dia).unwrap();
    assert_eq!(rango_semana(d(11, 23), d(11, 27)), "23 – 27 de noviembre");
    assert_eq!(rango_semana(d(11, 30), d(12, 2)), "30 de noviembre – 2 de diciembre");
    assert_eq!(fecha_de_hoy(d(11, 27)), "Viernes, 27 de noviembre de 2026");
    assert_eq!(texto_dias(1), "1 día");
}

#[test]
fn resumen_semanal_con_tareas_y_gastos() {
    let mut e = espacio(&[hecha("hoy", "null", r#""2026-11-27T10:15:00.000""#), hecha("vieja", "null", r#""2026-11-10T18:00:00.000""#)]);
    let extra = serde_json::json!({
        "expenses": [{"date": "2026-11-24T00:00:00.000", "amount": 12.5, "categoryId": "g"}, {"date": "2026-11-25T00:00:00.000", "amount": 3.0}],
        "expenseCategories": [{"id": "g", "name": "Comida"}],
    });
    for (clave, valor) in extra.as_object().unwrap() {
        e.estado.extra.insert(clave.clone(), valor.clone());
    }
    let diario = serde_json::json!([{"date": "2026-11-24T00:00:00.000", "mood": 4}, {"date": "2026-11-25T00:00:00.000", "mood": 5}]);
    e.estado.diario = serde_json::from_value(diario).unwrap();
    let texto = e.resumen_semanal(e.inicio_semana());
    let esperado = "# Resumen de la semana\n23 de noviembre – 29 de noviembre de 2026\n\n## Tareas\nHas completado 1.\n- hoy\n\n\
        ## Biblioteca\nNo has terminado nada esta semana.\n\n## Gastos\nTotal: 15,50 € en 2 gastos.\n- Comida: 12,50 €\n- Sin categoría: 3,00 €\n\n\
        ## Enfoque\nNo has registrado sesiones.\n\n## Diario\nEntradas: 2 de 7 días. Ánimo medio: 4,5 de 5.";
    assert_eq!(texto, esperado);
}

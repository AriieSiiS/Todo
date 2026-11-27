use chrono::NaiveDate;
use todo_dominio::tarea::Tarea;
use todo_dominio::Estado;

use crate::Espacio;

fn espacio() -> Espacio {
    let mut estado: Estado = serde_json::from_str("{}").unwrap();
    estado.tareas.push(Tarea::nueva("a".into(), "Madre", 0.0));
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 26).and_then(|d| d.and_hms_opt(12, 0, 0)).unwrap();
    Espacio::con_reloj(estado, ahora)
}

#[test]
fn borrar_y_deshacer_con_subtareas() {
    let mut e = espacio();
    let hija = e.crear_subtarea("a", "Hija");
    assert_eq!(e.estado.tareas[0].subtareas, vec![hija.clone()]);
    let borrado = e.borrar_tareas(&["a".to_owned()]);
    assert!(e.estado.tareas.is_empty());
    e.restaurar(borrado);
    assert_eq!(e.estado.tareas.len(), 2);
    assert_eq!(e.estado.tareas[1].id, hija);
}

#[test]
fn mover_a_manana_conserva_la_hora() {
    let mut e = espacio();
    e.mover_a_manana(&["a".to_owned()]);
    let fecha = e.estado.tareas[0].programada.as_ref().unwrap();
    assert_eq!(fecha.texto(), "2026-11-27T00:00:00.000");
}

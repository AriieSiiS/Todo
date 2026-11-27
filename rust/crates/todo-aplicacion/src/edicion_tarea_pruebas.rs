use chrono::NaiveDate;
use todo_dominio::enumerados::{PrioridadTarea, TipoRecurrencia};
use todo_dominio::Estado;

use super::DatosTarea;
use crate::Espacio;

fn espacio() -> Espacio {
    let estado: Estado = serde_json::from_str("{}").unwrap();
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 26).and_then(|d| d.and_hms_opt(12, 0, 0)).unwrap();
    Espacio::con_reloj(estado, ahora)
}

fn datos(subtareas: &[&str]) -> DatosTarea {
    DatosTarea {
        titulo: "  Comprar pan ".into(),
        notas: " ".into(),
        categorias: Vec::new(),
        proyecto: None,
        programada: NaiveDate::from_ymd_opt(2026, 11, 27).and_then(|d| d.and_hms_opt(9, 30, 0)).unwrap(),
        prioridad: PrioridadTarea::Alta,
        recurrencia: TipoRecurrencia::Ninguna,
        intervalo: 3,
        avisos: vec![(15, true)],
        subtareas: subtareas.iter().map(|s| s.to_string()).collect(),
        sincronizar: false,
    }
}

#[test]
fn crear_tarea_sin_categoria_usa_otros() {
    let mut e = espacio();
    let id = e.crear_tarea(&datos(&["Ir", " ", "Volver"]), None);
    let tarea = e.estado.tarea(&id).unwrap();
    assert_eq!(tarea.titulo, "Comprar pan");
    assert_eq!(tarea.descripcion, None);
    assert_eq!(tarea.recurrencia.intervalo, 1);
    assert_eq!(tarea.subtareas.len(), 2);
    assert_eq!(e.estado.categorias.len(), 1);
    assert_eq!(e.estado.categorias[0].nombre, "Otros");
    assert_eq!(tarea.categorias, vec![e.estado.categorias[0].id.clone()]);
    assert_eq!(tarea.avisos[0]["deliveryMode"], "important");
    // La segunda vez reutiliza «Otros».
    e.crear_tarea(&datos(&[]), None);
    assert_eq!(e.estado.categorias.len(), 1);
}

#[test]
fn guardar_conserva_las_primeras_subtareas() {
    let mut e = espacio();
    let id = e.crear_tarea(&datos(&["Ir", "Volver"]), None);
    let primera = e.estado.tarea(&id).unwrap().subtareas[0].clone();
    e.guardar_tarea(&id, &datos(&["Ir andando"]));
    let tarea = e.estado.tarea(&id).unwrap();
    assert_eq!(tarea.subtareas, vec![primera.clone()]);
    assert_eq!(e.estado.tarea(&primera).unwrap().titulo, "Ir andando");
    assert_eq!(e.estado.tareas.len(), 2);
}

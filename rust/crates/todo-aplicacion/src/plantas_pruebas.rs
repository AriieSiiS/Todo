use chrono::NaiveDate;
use todo_dominio::enumerados::{EstadoTarea, SeguridadGatos, TipoCuidado, TipoRecurrencia};
use todo_dominio::fecha::FechaHora;
use todo_dominio::plantas::RutinaPlanta;
use todo_dominio::tarea::ReglaRecurrencia;
use todo_dominio::Estado;

use crate::plantas::{leer_fuentes, DatosPlanta, FiltroPlantas};
use crate::plantas_tareas::texto_frecuencia;
use crate::Espacio;

fn espacio(json: &str) -> Espacio {
    let estado: Estado = serde_json::from_str(json).expect("estado");
    let ahora = NaiveDate::from_ymd_opt(2026, 12, 1).and_then(|d| d.and_hms_opt(10, 0, 0)).expect("fecha");
    Espacio::con_reloj(estado, ahora)
}

const DATOS: &str = r#"{"plants": [
    {"id": "p1", "name": "Potos", "scientificName": "Epipremnum aureum", "location": "Salón", "catSafety": "toxic", "light": "Indirecta", "tags": ["interior"], "routines": [], "photos": [], "createdAt": "2026-01-01T00:00:00.000", "updatedAt": "2026-01-01T00:00:00.000", "otro": 1},
    {"id": "p2", "name": "calathea", "location": "Baño", "catSafety": "nonToxic"},
    {"id": "p3", "name": "Vieja", "archived": true}
]}"#;

fn rutina(id: &str, activa: bool) -> RutinaPlanta {
    RutinaPlanta {
        id: id.into(),
        tipo: TipoCuidado::Riego,
        titulo: "Regar".into(),
        instrucciones: " Poco ".into(),
        primera: FechaHora::local(NaiveDate::from_ymd_opt(2026, 12, 3).and_then(|d| d.and_hms_opt(0, 0, 0)).expect("día")),
        recurrencia: ReglaRecurrencia { tipo: TipoRecurrencia::CadaXDias, intervalo: 7, ..Default::default() },
        activa,
        extra: Default::default(),
    }
}

#[test]
fn lee_y_reescribe_sin_perder_nada() {
    let e = espacio(DATOS);
    let p = e.planta("p1").expect("planta");
    assert_eq!((p.cuidados.luz.as_str(), p.seguridad), ("Indirecta", SeguridadGatos::Toxica));
    let json = serde_json::to_value(p).expect("json");
    assert_eq!((json["otro"].clone(), json["light"].clone(), json["catSafety"].clone()), (1.into(), "Indirecta".into(), "toxic".into()));
    assert!(json.get("cuidados").is_none());
    assert_eq!(e.planta("p2").expect("planta").nombre, "calathea");
}

#[test]
fn filtros_y_ubicaciones() {
    let e = espacio(DATOS);
    assert_eq!(e.ubicaciones_plantas(), ["Baño", "Salón"]);
    let todas = e.plantas_filtradas(&FiltroPlantas { consulta: "", ubicacion: None, seguridad: None });
    assert_eq!(todas.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["p2", "p1"]);
    let buscadas = e.plantas_filtradas(&FiltroPlantas { consulta: "epipremnum", ubicacion: Some("Salón"), seguridad: None });
    assert_eq!(buscadas.len(), 1);
    assert!(e.plantas_filtradas(&FiltroPlantas { consulta: "", ubicacion: None, seguridad: Some(SeguridadGatos::Precaucion) }).is_empty());
}

#[test]
fn las_rutinas_mantienen_sus_tareas() {
    let mut e = espacio(DATOS);
    let datos = DatosPlanta { nombre: "Monstera".into(), rutinas: vec![rutina("r1", true)], ..Default::default() };
    let id = e.crear_planta(datos.clone());
    let tarea = e.estado.tareas.iter().find(|t| t.planta_origen.as_deref() == Some(id.as_str())).expect("tarea").clone();
    assert_eq!((tarea.titulo.as_str(), tarea.descripcion.as_deref(), tarea.estado), ("Regar · Monstera", Some("Poco"), EstadoTarea::Activa));
    assert_eq!(e.estado.categoria("category-plants").map(|c| c.nombre.as_str()), Some("Plantas"));
    assert_eq!(e.proximo_cuidado(&id), NaiveDate::from_ymd_opt(2026, 12, 3));
    e.editar_planta(&id, DatosPlanta { rutinas: vec![rutina("r1", false)], ..datos });
    assert_eq!(e.estado.tareas.iter().filter(|t| t.planta_origen.as_deref() == Some(id.as_str())).count(), 1);
    assert_eq!(e.estado.tarea(&tarea.id).map(|t| t.estado), Some(EstadoTarea::Archivada));
    assert_eq!(e.proximo_cuidado(&id), None);
    e.borrar_planta(&id);
    assert!(e.estado.tarea(&tarea.id).is_none());
}

#[test]
fn textos() {
    assert_eq!(leer_fuentes("RHS | https://rhs.org\nsin url |\nsuelta").len(), 1);
    let r = ReglaRecurrencia { tipo: TipoRecurrencia::Mensual, intervalo: 2, meses_activos: vec![4, 5], ..Default::default() };
    assert_eq!(texto_frecuencia(&r), "Cada 2 meses · meses 4, 5");
}

use chrono::NaiveDate;
use serde_json::{json, Value};
use todo_dominio::enumerados::EstadoBiblioteca;
use todo_dominio::Estado;

use crate::Espacio;

fn espacio() -> Espacio {
    let estado: Estado = serde_json::from_value(json!({
        "libraryItems": [{"id": "l1", "type": "book", "title": "Dune", "status": "pending"}],
        "visibilitySettings": {"readingClubMeetings": [
            {"id": "a", "bookId": "l1", "club": "Fantasía", "date": "2027-02-04"},
            {"id": "b", "bookId": "x", "club": "Novela negra", "date": "2026-12-10", "pendingConfirmation": true,
             "book": {"type": "book", "title": "El silencio", "author": "Autora"}},
            {"id": "c", "bookId": "l1", "club": "Fantasía", "date": "2026-11-01"},
            {"id": "mala", "club": "Sin libro", "date": "2026-11-01"}
        ]}
    }))
    .unwrap();
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap().and_hms_opt(20, 0, 0).unwrap();
    Espacio::con_reloj(estado, ahora)
}

#[test]
fn agrupa_por_club_y_encuentra_la_proxima() {
    let e = espacio();
    let clubs = e.clubs();
    assert_eq!(clubs.iter().map(|c| c.nombre.as_str()).collect::<Vec<_>>(), ["Fantasía", "Novela negra"]);
    assert_eq!(clubs[0].sesiones.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["c", "a"]);
    let proxima = e.proxima_sesion().unwrap();
    assert_eq!(proxima.id, "b");
    assert!(proxima.por_confirmar);
    assert_eq!(e.libro_de_sesion(&proxima).unwrap().titulo, "El silencio");
    assert!(e.libro_en_biblioteca(&proxima).is_none());
    assert_eq!(e.nombres_de_club(), ["Fantasía", "Novela negra"]);
}

#[test]
fn guarda_quita_y_cambia_la_vista() {
    let mut e = espacio();
    let mut b = e.sesiones_club().into_iter().find(|s| s.id == "b").unwrap();
    b.club = "Negra".into();
    e.guardar_sesion_club(&b);
    let lista = e.estado.visibilidad["readingClubMeetings"].as_array().unwrap();
    assert_eq!(lista.last().unwrap()["club"], "Negra");
    assert_eq!(lista.last().unwrap()["pendingConfirmation"], true);
    e.quitar_sesion_club("b");
    assert_eq!(e.sesiones_club().len(), 2);
    e.poner_club_por_fecha(true);
    assert_eq!(e.estado.visibilidad["readingClubByDate"], Value::Bool(true));
    e.poner_club_por_fecha(false);
    assert!(e.estado.visibilidad.get("readingClubByDate").is_none());
}

#[test]
fn anadir_a_biblioteca_enlaza_la_sesion() {
    let mut e = espacio();
    let b = e.sesiones_club().into_iter().find(|s| s.id == "b").unwrap();
    e.anadir_libro_de_club(&b, EstadoBiblioteca::EnCurso);
    let b = e.sesiones_club().into_iter().find(|s| s.id == "b").unwrap();
    let obra = e.libro_en_biblioteca(&b).unwrap();
    assert_eq!(obra.titulo, "El silencio");
    assert_eq!(obra.estado, EstadoBiblioteca::EnCurso);
    assert_eq!(b.ficha.unwrap()["title"], "El silencio");
}

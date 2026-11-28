use serde_json::json;
use todo_dominio::biblioteca::ElementoBiblioteca;

use super::orden::{nombres_distintos, ordenar, primer_numero, Orden};
use super::textos;

fn obra(id: &str, titulo: &str, fecha: &str, extra: serde_json::Value) -> ElementoBiblioteca {
    let mut v = json!({"id": id, "type": "book", "title": titulo, "status": "completed", "completedDate": fecha});
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        o.extend(e.clone());
    }
    serde_json::from_value(v).unwrap()
}

#[test]
fn recientes_junta_sagas_por_numero() {
    let lista = [
        obra("a", "Dune 2", "2026-05-01T00:00:00.000", json!({"collectionName": "Dune", "collectionNumber": 2})),
        obra("b", "Suelto", "2026-04-01T00:00:00.000", json!({})),
        obra("c", "Dune 1", "2026-01-01T00:00:00.000", json!({"collectionName": "Dune", "collectionNumber": 1})),
        obra("d", "La Odisea", "2026-03-01T00:00:00.000", json!({"author": "Homero"})),
        obra("e", "La Ilíada", "2025-03-01T00:00:00.000", json!({"author": "Homero"})),
    ];
    let ids: Vec<&str> = ordenar(&lista, Orden::Recientes, &|_| -1.0).iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["c", "a", "b", "d", "e"]);
    let az: Vec<&str> = ordenar(&lista, Orden::TituloAsc, &|_| -1.0).iter().map(|e| e.id.as_str()).collect();
    assert_eq!(az, ["c", "a", "e", "d", "b"]);
}

#[test]
fn textos_y_numeros() {
    assert_eq!(primer_numero(Some("unas 320 páginas")), 320);
    assert_eq!(textos::valoracion(4.0), "4");
    assert_eq!(textos::valoracion(3.5), "3.5");
    assert_eq!(nombres_distintos([Some(" b "), Some("A"), None, Some("b"), Some("")]), ["A", "b"]);
    assert_eq!(Orden::Pais.efectivo(None), Orden::Recientes);
}

fn espacio(json: &str) -> crate::Espacio {
    let estado: todo_dominio::estado::Estado = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
    let ahora = chrono::NaiveDateTime::parse_from_str("2026-11-27 12:00", "%Y-%m-%d %H:%M").unwrap_or_default();
    crate::Espacio::con_reloj(estado, ahora)
}

#[test]
fn anadir_una_obra_que_ya_esta_la_mezcla() {
    use super::editor::DatosObra;
    use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
    let mut e = espacio(r#"{"libraryItems":[{"id":"a","type":"game","title":"Prey","status":"pending","platform":"PC"}]}"#);
    let mut d = DatosObra::nuevo(TipoBiblioteca::Juego, EstadoBiblioteca::EnCurso);
    d.titulo = "prey".into();
    d.genero = "Inmersivo".into();
    let id = e.crear_obra(&d);
    assert_eq!(id, "a");
    let obra = e.obra("a").unwrap();
    assert_eq!((obra.estado, obra.titulo.as_str()), (EstadoBiblioteca::EnCurso, "Prey"));
    assert_eq!(obra.ficha.genre.as_deref(), Some("Inmersivo"));
    assert_eq!(e.estado.biblioteca.len(), 1);
}

#[test]
fn un_proposito_crea_su_obra_pendiente() {
    use super::editor::DatosObra;
    use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
    let mut e = espacio(r#"{"libraryItems":[]}"#);
    let mut d = DatosObra::nuevo(TipoBiblioteca::Libro, EstadoBiblioteca::Pendiente);
    d.titulo = "Dune".into();
    d.autor = "Frank Herbert".into();
    let g = e.crear_proposito(&d, 2027);
    let obra = &e.estado.biblioteca[0];
    assert_eq!(obra.proposito.as_deref(), Some(g.as_str()));
    assert_eq!(obra.estado, EstadoBiblioteca::Pendiente);
    assert_eq!(obra.ficha.author.as_deref(), Some("Frank Herbert"));
    assert_eq!(e.estado.propositos[0].elemento.as_deref(), Some(obra.id.as_str()));
}

#[test]
fn pagina_manual_valida() {
    use super::editor::DatosObra;
    let mut e = espacio(r#"{"libraryItems":[{"id":"l","type":"book","title":"Libro","status":"inProgress","pages":"320 páginas"}]}"#);
    let mut d = DatosObra::de(e.obra("l").unwrap());
    d.pagina = "400".into();
    assert!(e.editar_obra("l", &d).is_err());
    d.pagina = "160".into();
    assert_eq!(e.editar_obra("l", &d), Ok(true));
    let l = e.obra("l").unwrap().lectura().unwrap();
    assert_eq!((l.pagina(), l.paginas_totales(), l.porcentaje()), ("160", 320, 50));
}

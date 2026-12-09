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
fn la_portada_del_tomo_no_repite_el_titulo_en_la_chapa() {
    let mut tomo = obra(
        "manga",
        "BLAME! 1",
        "2026-04-01",
        json!({
            "creatorOrDirector": "Manga", "collectionName": "Blame", "collectionNumber": 1
        }),
    );
    assert!(super::progreso::chapas(&tomo, [&tomo]).is_none());
    tomo.universo = Some("Universo de Nihei".into());
    assert_eq!(super::progreso::chapas(&tomo, [&tomo]).unwrap().saga, "Universo de Nihei");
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
fn pendientes_espera_al_anio_del_proposito() {
    use super::consulta::Filtros;
    use super::editor::DatosObra;
    use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
    let mut e = espacio(r#"{"libraryItems":[]}"#);
    let mut d = DatosObra::nuevo(TipoBiblioteca::Libro, EstadoBiblioteca::Pendiente);
    d.titulo = "Dune".into();
    e.crear_proposito(&d, 2027);
    let pendientes = Filtros { estado: Some(EstadoBiblioteca::Pendiente), anio: 2026, ..Filtros::default() };
    assert!(e.biblioteca_por_estado(&pendientes).is_empty());
    assert_eq!(e.biblioteca_por_estado(&Filtros { anio: 2027, propositos: true, ..pendientes.clone() }).len(), 1);
    let todo = Filtros { estado: None, ..pendientes.clone() };
    assert!(e.biblioteca_por_estado(&todo).is_empty());
    assert_eq!(e.biblioteca_por_estado(&Filtros { explorado: Some(2027), ..todo.clone() }).len(), 1);
    assert!(e.biblioteca_por_estado(&Filtros { explorado: Some(2026), ..todo }).is_empty());
    assert_eq!(e.biblioteca_anios_explorables().into_iter().collect::<Vec<_>>(), [(2027, 1)]);
    let enero = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
    let e = crate::Espacio::con_reloj(e.estado.clone(), enero);
    assert_eq!(e.biblioteca_por_estado(&pendientes).len(), 1);
}

#[test]
fn la_migracion_de_series_conserva_progreso_portada_y_objetivo() {
    use todo_dominio::enumerados::EstadoBiblioteca;
    let mut e = espacio(
        r#"{
        "libraryItems":[{"id":"serie","type":"movieSeries","mediaType":"series","title":"Serie","status":"inProgress",
            "seasonCount":3,"progressSeason":2,"progressCurrent":4,"progressTotal":8,"coverUrl":"portada.jpg","linkedGoalId":"objetivo"}],
        "libraryGoals":[{"id":"objetivo","type":"movieSeries","mediaType":"series","title":"Serie","targetYear":2027,"linkedLibraryItemId":"serie"}]
    }"#,
    );
    assert!(e.desglosar_series_guardadas());
    assert!(!e.desglosar_series_guardadas());
    let obras = &e.estado.biblioteca;
    assert_eq!(obras.iter().map(|o| o.estado).collect::<Vec<_>>(), [EstadoBiblioteca::Completado, EstadoBiblioteca::EnCurso, EstadoBiblioteca::Pendiente]);
    assert_eq!(obras.iter().map(|o| o.progreso_actual).collect::<Vec<_>>(), [None, Some(4), None]);
    assert!(obras.iter().all(|o| o.portada.as_deref() == Some("portada.jpg") && o.completado.is_none()));
    assert_eq!(obras[1].id, "serie");
    assert_eq!(obras[1].titulo, "Serie · Temporada 2");
    assert_eq!(e.estado.propositos.len(), 3);
    for obra in obras {
        let g = e.proposito_de(&obra.id).unwrap();
        assert_eq!((g.anio, g.temporada), (Some(2027), obra.temporada));
    }
}

#[test]
fn alta_de_serie_y_propositos_permite_contar_las_temporadas_por_separado() {
    use super::editor::DatosObra;
    use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca, TipoMedio};
    let mut e = espacio("{}");
    let mut d = DatosObra::nuevo(TipoBiblioteca::PeliSerie, EstadoBiblioteca::Completado);
    d.medio = TipoMedio::Serie;
    d.titulo = "Serie".into();
    d.temporadas = "2".into();
    let id = e.crear_obra(&d);
    assert_eq!(e.obra(&id).unwrap().temporada, Some(2));
    assert_eq!(e.estado.biblioteca[0].anio(), Some(2026));
    assert!(e.estado.biblioteca[0].completado.is_none());
    d.titulo = "Otra serie".into();
    d.estado = EstadoBiblioteca::Pendiente;
    e.crear_proposito(&d, 2027);
    assert_eq!(e.estado.propositos.iter().map(|p| p.temporada).collect::<Vec<_>>(), [Some(1), Some(2)]);
    assert_eq!(e.estado.biblioteca.len(), 4);
    assert!(!e.desglosar_series_guardadas());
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

#[test]
fn marcar_episodio_solo_incrementa_una_temporada_abierta() {
    use todo_dominio::enumerados::EstadoBiblioteca;
    let mut e = espacio(
        r#"{"libraryItems":[{
        "id":"t1","type":"movieSeries","mediaType":"series","title":"Serie · Temporada 1","seasonNumber":1,
        "status":"completed","completedDate":"2026-10-14T00:00:00","progressCurrent":4,"progressTotal":6
    }]}"#,
    );
    assert!(!super::progreso::puede_marcar_unidad(e.obra("t1").unwrap()));
    assert!(e.marcar_unidad("t1").is_none());
    assert_eq!(e.obra("t1").unwrap().progreso_actual, Some(4));
    e.poner_estado_obra("t1", EstadoBiblioteca::EnCurso, None);
    assert!(e.marcar_unidad("t1").is_some());
    assert_eq!(e.obra("t1").unwrap().progreso_actual, Some(5));
}
#[test]
fn la_portada_muestra_el_total_editorial_antes_de_registrar_progreso() {
    let e = espacio(r#"{"libraryItems":[{"id":"l","type":"book","title":"Falsos dioses","status":"inProgress","pages":"400"}]}"#);
    let franja = super::progreso::franja(e.obra("l").unwrap(), None).unwrap();
    assert_eq!(franja.texto, "0 / 400 páginas");
    assert_eq!(franja.porcentaje(), Some(0));
}

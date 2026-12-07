//! Pruebas de las estadísticas de lectura.

use super::*;
use serde_json::json;

fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, dia).unwrap_or_default()
}

#[test]
fn duraciones_como_flutter() {
    assert_eq!(duracion(0), "0 min");
    assert_eq!(duracion(30), "<1 min");
    assert_eq!(duracion(125), "2 min");
    assert_eq!(duracion(7200), "2 h");
    assert_eq!(duracion(7500), "2 h 5 min");
    assert_eq!(corta(1800), "30 m");
    assert_eq!(corta(9000), "2.5 h");
}

#[test]
fn racha_y_unidad() {
    let mut r = Resumen::default();
    for dia in [1, 2, 3, 5, 6] {
        r.diarios.insert(d(2026, 3, dia), 60);
    }
    assert_eq!(r.mejor_racha(), 3);
    let f = |u, p| Fuente { unidad: u, periodos: vec![Periodo { inicio: 0, segundos: 1, paginas: p }] };
    assert_eq!(unidad_comun(&[f("estimated_page", 1), f("page", 2)]), "page");
    assert_eq!(unidad_comun(&[f("screen", 1), f("page", 2)]), "unknown");
    assert_eq!(unidad_comun(&[f("screen", 0)]), "page");
}

#[test]
fn lee_las_horas_del_libro() {
    let e: ElementoBiblioteca = serde_json::from_value(json!({"id": "l", "type": "book", "title": "L", "status": "inProgress", "reading": {
        "statistics": {"a": {"observedAt": 1, "pageUnit": "page", "periods": [{"start": 1_794_974_400, "seconds": 600, "pages": 6}, {"start": 1_794_978_000, "seconds": 0, "pages": 0}]}}
    }}))
    .unwrap_or_default();
    let s = Estadisticas::de(&e, d(2026, 11, 28));
    assert_eq!(s.resumen.segundos, 600);
    assert_eq!(s.cifras()[1], ("Páginas leídas", "6".to_owned()));
    assert_eq!(s.notas()[0].1, "100 s / página");
    assert_eq!(s.por_dias(d(2026, 11, 28)).valores.len(), 14);
}

#[test]
fn por_dias_incluye_la_finalizacion_sin_inventar_lectura() {
    let libro: ElementoBiblioteca = serde_json::from_value(json!({
        "id": "l", "type": "book", "title": "L", "status": "completed", "completedDate": "2026-03-08T12:00:00"
    }))
    .unwrap();
    let hoy = d(2026, 3, 10);
    let mut estadisticas = Estadisticas::de(&libro, hoy);
    estadisticas.resumen.diarios.insert(d(2026, 3, 3), 60);
    let grafica = estadisticas.por_dias(hoy);
    assert_eq!(grafica.etiquetas.last().map(String::as_str), Some("8"));
    assert_eq!(grafica.valores.last(), Some(&0));
    let dias = grafica.dias.unwrap();
    assert_eq!(dias.hitos.en(d(2026, 3, 3)).collect::<Vec<_>>(), [MarcaLectura::Inicio]);
    assert_eq!(dias.hitos.en(d(2026, 3, 8)).collect::<Vec<_>>(), [MarcaLectura::Fin]);
    assert_eq!(dias.hitos.intervalo(&estadisticas.resumen.diarios, hoy), (d(2026, 3, 3), d(2026, 3, 8)));
    assert_eq!(dias.hitos.en(d(2026, 3, 9)).count(), 0);
}

#[test]
fn admite_inicio_y_fin_el_mismo_dia_y_solo_marca_obras_completadas() {
    let mut libro: ElementoBiblioteca = serde_json::from_value(json!({
        "id": "l", "type": "book", "title": "L", "status": "inProgress", "completedDate": "2026-03-08T12:00:00"
    }))
    .unwrap();
    let dia = d(2026, 3, 8);
    assert_eq!(Estadisticas::de(&libro, dia).hitos().fechas().count(), 0);
    libro.estado = EstadoBiblioteca::Completado;
    let mut estadisticas = Estadisticas::de(&libro, dia);
    assert_eq!(estadisticas.hitos().en(dia).collect::<Vec<_>>(), [MarcaLectura::Fin]);
    estadisticas.resumen.diarios.insert(dia, 60);
    assert_eq!(estadisticas.hitos().en(dia).collect::<Vec<_>>(), [MarcaLectura::Inicio, MarcaLectura::Fin]);
}

#[test]
fn por_meses_marca_el_inicio_y_el_fin_aunque_cambie_el_anio() {
    let mut datos = Estadisticas { anio: 2026, fin: Some(d(2027, 1, 2)), ..Estadisticas::default() };
    datos.resumen.diarios.insert(d(2026, 12, 31), 600);
    let (_, meses) = datos.por_meses();
    assert_eq!(
        meses.iter().map(|m| (m.fecha, m.segundos, m.marca)).collect::<Vec<_>>(),
        [(d(2026, 12, 1), 600, Some(MarcaLectura::Inicio)), (d(2027, 1, 1), 0, Some(MarcaLectura::Fin))]
    );
}

#[test]
fn por_meses_solo_marca_fechas_en_meses_distintos() {
    let mut datos = Estadisticas { anio: 2026, fin: Some(d(2026, 11, 30)), ..Estadisticas::default() };
    datos.resumen.diarios.insert(d(2026, 11, 28), 600);
    let (hitos, meses) = datos.por_meses();
    assert_eq!(hitos.fechas().count(), 0);
    assert_eq!(meses.len(), 12);
    assert_eq!((meses[10].segundos, meses[10].marca), (600, None));
    datos.fin = Some(d(2026, 12, 4));
    let (hitos, meses) = datos.por_meses();
    assert_eq!(hitos.fechas().count(), 2);
    assert_eq!(meses[10].marca, Some(MarcaLectura::Inicio));
    assert_eq!((meses[11].segundos, meses[11].marca), (0, Some(MarcaLectura::Fin)));
}

#[test]
fn calendario_de_seis_semanas_al_menos() {
    let mut diarios = BTreeMap::new();
    diarios.insert(d(2026, 11, 25), 60);
    let c = Calor::new(&diarios, None, d(2026, 11, 28));
    assert_eq!((c.lunes, c.semanas), (d(2026, 11, 23), 6));
    let m = c.medidas((600.0, 300.0), false);
    assert_eq!(m.mostradas, 6);
    assert!(m.ancho_celda <= 46.0);
}

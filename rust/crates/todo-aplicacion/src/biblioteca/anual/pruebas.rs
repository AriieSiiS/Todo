//! Pruebas del resumen anual.

use super::*;

#[test]
fn escalas_y_numeros() {
    assert_eq!(escala(1234.0, 5.0), (500, 3));
    assert_eq!(escala(7.0, 4.0), (2, 4));
    assert_eq!(numero(1234), "1234");
    assert_eq!(numero(12345), "12.345");
    assert_eq!(cantidad(1234), "1\u{202f}234");
    assert_eq!(decimal(2.0), "2");
    assert_eq!(decimal(2.46), "2,5");
    assert_eq!(comparar(110.0, 100.0, 2026), Some(("+10 % que en 2025".to_owned(), true)));
}

#[test]
fn indices_del_eje() {
    let d = |m, dia| NaiveDate::from_ymd_opt(2026, m, dia).unwrap_or_default();
    assert_eq!(indice_dia(d(1, 1)), 0);
    assert_eq!(indice_dia(d(3, 1)), 60);
    assert_eq!(dia_del_eje(60), NaiveDate::from_ymd_opt(2000, 3, 1).unwrap_or_default());
}

#[test]
fn proposito_a_buen_ritmo() {
    let g = |hecho: bool| PropositoBiblioteca {
        tipo: TipoBiblioteca::Libro,
        anio: Some(2026),
        estado: if hecho { EstadoProposito::Completado } else { EstadoProposito::Pendiente },
        ..Default::default()
    };
    let hoy = NaiveDate::from_ymd_opt(2026, 10, 27).unwrap_or_default();
    assert_eq!(proposito(&[g(true), g(false)], 2026, hoy).2, "Vas a buen ritmo");
    assert_eq!(proposito(&[g(false), g(false)], 2026, hoy).2, "Vas 2 libros por detrás");
    assert_eq!(proposito(&[], 2026, hoy).0, "Propósito");
}

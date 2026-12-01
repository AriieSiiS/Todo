use chrono::{NaiveDate, NaiveDateTime};
use todo_dominio::estado::Estado;
use todo_dominio::gastos::FrecuenciaPago;

use crate::gastos::*;
use crate::Espacio;

fn dia(texto: &str) -> NaiveDate {
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").unwrap_or_default()
}

fn espacio() -> Espacio {
    let json = r#"{
        "expenseCategories":[
            {"id":"super","name":"Supermercado","iconCodePoint":61811,"colorValue":4292585005},
            {"id":"ocio","name":"Ocio"},
            {"id":"casa","name":"Casa","isActive":false}],
        "paymentMethods":[{"id":"tarjeta","name":"Tarjeta"},{"id":"bizum","name":"Bizum"}],
        "projects":[{"id":"p1","name":"Mudanza"}],
        "expenses":[
            {"id":"a","date":"2026-11-03T00:00:00.000","concept":"Compra","amount":46.5,"categoryId":"super","paymentMethodId":"tarjeta","note":"Mercadona"},
            {"id":"b","date":"2026-11-20T00:00:00.000","concept":"Cine","amount":12,"categoryId":"ocio","paymentMethodId":"bizum","isRecurringInstance":true},
            {"id":"c","date":"2026-10-15T00:00:00.000","concept":"Compra","amount":30,"categoryId":"super","projectIds":["p1"]},
            {"id":"d","date":"2025-11-15T00:00:00.000","concept":"Viejo","amount":99,"categoryId":"ocio"}],
        "fixedPayments":[
            {"id":"luz","name":"Luz","amount":40,"categoryId":"casa","frequency":"monthly","nextPaymentDate":"2026-12-03T00:00:00.000","anchorDay":31,"reminderDaysBefore":3},
            {"id":"gym","name":"Gimnasio","amount":30,"categoryId":"ocio","frequency":"custom","customInterval":"cada 15 días","nextPaymentDate":"2026-12-20T00:00:00.000","isActive":false},
            {"id":"seg","name":"Seguro","amount":120,"categoryId":"casa","frequency":"yearly","nextPaymentDate":"2026-12-01T00:00:00.000","reminderDaysBefore":0}]}"#;
    let estado: Estado = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
    let ahora = NaiveDateTime::parse_from_str("2026-12-01 12:00", "%Y-%m-%d %H:%M").unwrap_or_default();
    Espacio::con_reloj(estado, ahora)
}

fn ids(lista: &[&todo_dominio::gastos::Gasto]) -> Vec<String> {
    lista.iter().map(|g| g.id.clone()).collect()
}

#[test]
fn formatos_como_dart() {
    assert_eq!(dinero(1234.5), "1234,50 €");
    assert_eq!(dinero_con_signo(3.0), "+3,00 €");
    assert_eq!(dinero_con_signo(-3.0), "-3,00 €");
    assert_eq!((compacto(0.0), compacto(40.0), compacto(46.5)), ("0".into(), "40".into(), "46,50".into()));
    assert_eq!((compacto_o_guion(0.0), compacto_con_signo(5.0), compacto_con_signo(-5.0)), ("–".into(), "+5".into(), "-5".into()));
    assert_eq!(fecha_corta(dia("2026-03-05")), "05/03/2026");
    assert_eq!((texto_importe(40.0), texto_importe(12.5)), ("40,0".into(), "12,5".into()));
    assert_eq!((texto_aviso(0), texto_aviso(1), texto_aviso(7)), ("No avisar".into(), "1 día antes".into(), "7 días antes".into()));
    assert_eq!(
        (cuando_cobro(-2), cuando_cobro(0), cuando_cobro(1), cuando_cobro(4)),
        ("vencido hace 2 d".into(), "hoy".into(), "mañana".into(), "en 4 días".into())
    );
    assert_eq!((nombre_mes(9), mes_corto(12)), ("Septiembre", "Dic"));
    assert_eq!(leer_importe(" 12,5 "), Some(12.5));
}

#[test]
fn totales_y_filtros() {
    let e = espacio();
    assert_eq!(ids(&e.gastos_del_mes(2026, 11)), ["b", "a"]);
    assert_eq!(e.total_mes(2026, 11), 58.5);
    assert_eq!(e.total_categoria("super", 2026, None), 76.5);
    assert_eq!(e.total_anio(2025), 99.0);
    let mercadona = FiltroGastos { texto: "MERCADONA".into(), ..Default::default() };
    assert_eq!(ids(&e.gastos_filtrados(2026, 11, &mercadona)), ["a"]);
    let recurrentes = FiltroGastos { solo_recurrentes: true, ..Default::default() };
    assert_eq!(ids(&e.gastos_filtrados(2026, 11, &recurrentes)), ["b"]);
    let bizum = FiltroGastos { metodo: Some("bizum".into()), categoria: Some("ocio".into()), ..Default::default() };
    assert_eq!(ids(&e.gastos_filtrados(2026, 11, &bizum)), ["b"]);
}

#[test]
fn resumenes() {
    let e = espacio();
    let r = e.resumen_mes(2026, 11);
    assert_eq!((r.mayor_categoria.as_str(), r.diferencia, r.registrados), ("Supermercado", 28.5, 2));
    assert!((r.promedio_diario - 1.95).abs() < 1e-9);
    assert_eq!(e.resumen_mes(2026, 1).mayor_categoria, "-");
    let a = e.resumen_anio(2026);
    assert_eq!((a.total, a.mes_mayor, a.mes_menor, a.mayor_categoria.as_str()), (88.5, 11, 1, "Supermercado"));
    let c = e.gasto("c").cloned().unwrap_or_else(|| panic!());
    assert_eq!(e.proyectos_del_gasto(&c), "Mudanza");
    assert_eq!(e.pestanas_gastos().len(), 5);
}

#[test]
fn pagos_fijos() {
    let mut e = espacio();
    assert_eq!(e.total_mensual_fijos(), 50.0);
    let gym = e.pago_fijo("gym").cloned().unwrap_or_else(|| panic!());
    assert!((coste_mensual(&gym) - 30.0 * 365.0 / 12.0 / 15.0).abs() < 1e-9);
    assert_eq!(siguiente_cobro(&gym, dia("2026-12-20")), dia("2027-01-04"));
    let orden: Vec<&str> = e.pagos_fijos_ordenados().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(orden, ["seg", "luz", "gym"]);
    let cerca: Vec<&str> = e.cobros_cercanos(dia("2026-12-01")).iter().map(|p| p.id.as_str()).collect();
    assert_eq!(cerca, ["luz"]);
    assert_eq!(e.marcar_pago_pagado("luz").as_deref(), Some("Luz"));
    let luz = e.pago_fijo("luz").cloned().unwrap_or_else(|| panic!());
    assert_eq!(luz.proximo.dia(), dia("2027-01-31"));
    let nuevo = e.gastos_del_mes(2026, 12)[0].clone();
    assert_eq!((nuevo.concepto.as_str(), nuevo.recurrente, nuevo.pago_fijo.as_deref()), ("Luz", true, Some("luz")));
    let seguro = e.pago_fijo("seg").cloned().unwrap_or_else(|| panic!());
    assert_eq!(siguiente_cobro(&seguro, dia("2026-12-01")), dia("2027-12-01"));
}

#[test]
fn crea_edita_y_borra() {
    let mut e = espacio();
    let datos = DatosGasto {
        fecha: dia("2026-12-02"),
        concepto: "  ".into(),
        importe: 9.99,
        categoria: "ocio".into(),
        metodo: None,
        proyecto: Some("p1".into()),
        nota: " ".into(),
        recurrente: false,
    };
    let id = e.crear_gasto(&datos);
    let g = e.gasto(&id).cloned().unwrap_or_else(|| panic!());
    assert_eq!((g.concepto.as_str(), g.nota.clone(), g.fecha.texto()), ("Gasto", None, "2026-12-02T00:00:00.000"));
    e.editar_gasto(&id, &DatosGasto { concepto: "Libro".into(), proyecto: None, ..datos });
    e.duplicar_gasto(&id);
    assert_eq!(e.gastos_del_mes(2026, 12).iter().filter(|g| g.concepto == "Libro copia").count(), 1);
    e.borrar_gasto(&id);
    assert!(e.gasto(&id).is_none());
    let pago = DatosPagoFijo {
        nombre: " Agua ".into(),
        importe: 20.0,
        categoria: "casa".into(),
        metodo: Some("tarjeta".into()),
        frecuencia: FrecuenciaPago::Mensual,
        intervalo: "3".into(),
        proximo: dia("2026-12-10"),
        antelacion: 99,
    };
    let id = e.crear_pago_fijo(&pago);
    let p = e.pago_fijo(&id).cloned().unwrap_or_else(|| panic!());
    assert_eq!((p.nombre.as_str(), p.intervalo.clone(), p.antelacion, p.dia_fijo), ("Agua", None, 60, Some(10)));
    e.editar_pago_fijo(&id, &DatosPagoFijo { proximo: dia("2026-12-15"), ..pago });
    assert_eq!(e.pago_fijo(&id).and_then(|p| p.dia_fijo), Some(15));
    e.alternar_pago_fijo(&id);
    assert_eq!(e.pago_fijo(&id).map(|p| p.activo), Some(false));
    e.crear_categoria_gasto(" Viajes ");
    e.alternar_categoria_gasto("casa");
    assert_eq!(e.categoria_gasto("casa").map(|c| c.activa), Some(true));
    assert_eq!(e.estado.categorias_gasto.last().map(|c| c.nombre.as_str()), Some("Viajes"));
}

#[test]
fn exporta() {
    let e = espacio();
    let csv = e.exportar_gastos_csv();
    assert!(csv.starts_with("\"fecha\",\"concepto\""));
    assert!(csv.contains("\"2026-11-03\",\"Compra\",\"46.50\",\"Supermercado\",\"Tarjeta\",\"Mercadona\""));
    let json: serde_json::Value = serde_json::from_str(&e.exportar_gastos_json()).unwrap_or_default();
    assert_eq!(json["expenses"].as_array().map(Vec::len), Some(4));
    assert!(json["generatedAt"].is_string());
}

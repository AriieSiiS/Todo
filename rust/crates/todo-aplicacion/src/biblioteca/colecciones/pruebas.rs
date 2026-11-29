use super::*;

fn catalogo() -> Catalogo {
    let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/colecciones/colecciones.json");
    Catalogo::desde_json(&std::fs::read_to_string(ruta).unwrap_or_default())
}

#[test]
fn lee_el_catalogo_con_universos() {
    let cat = catalogo();
    assert_eq!(cat.colecciones.len(), 41);
    let agatha = cat.por_id("agatha-christie").expect("Agatha Christie");
    let nombres: Vec<&str> = agatha.grupos.iter().map(|g| g.nombre.as_str()).collect();
    assert!(nombres.contains(&"Hércules Poirot · Novelas"), "{nombres:?}");
    assert_eq!(agatha.obras().len(), 48 + 37);
    let w40k = cat.por_id("warhammer-40000").expect("Warhammer");
    assert!(w40k.grupos.iter().any(|g| g.nombre == "Inquisidor Eisenhorn"));
    assert_eq!(cat.por_nombre("dark souls").map(|c| c.id.as_str()), Some("souls"));
    let obra = &cat.obras[cat.por_id("28-dias-despues").expect("28").grupos[0].obras[1]];
    assert_eq!(obra.claves_catalogo, vec!["28-dias-despues/28-semanas-despues".to_owned()]);
    assert_eq!(obra.saga.as_deref(), Some("28 días después"));
    assert!(obra.ver_numero_saga);
}

#[test]
fn ordena_y_lee_fechas() {
    let orden = vec!["c".to_owned(), "a".to_owned()];
    assert_eq!(segun_orden(vec!["a", "b", "c"], Some(&orden), |s| (*s).to_owned()), vec!["c", "a", "b"]);
    assert_eq!(dia_de_salida("Prevista el 18 de febrero de 2027."), chrono::NaiveDate::from_ymd_opt(2027, 2, 18));
    assert_eq!(dia_de_salida("Otoño de 2027"), None);
}

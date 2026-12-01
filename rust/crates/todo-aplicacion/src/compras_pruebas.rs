use chrono::NaiveDateTime;
use todo_dominio::compras::{EstadoCompra, OfertaCompra};
use todo_dominio::estado::Estado;

use crate::compras::*;
use crate::Espacio;

fn espacio() -> Espacio {
    let json = r#"{"shoppingItems":[
        {"id":"a","name":"Tablet","category":"Electrónica","subcategory":"Tablets","createdAt":"2026-01-01T00:00:00.000","updatedAt":"2026-01-01T00:00:00.000"},
        {"id":"b","name":"iPad","category":"Electrónica","subcategory":"Tablets ","priority":true,"createdAt":"2026-01-02T00:00:00.000","updatedAt":"2026-01-02T00:00:00.000"},
        {"id":"c","name":"Sartén","category":"Cocina","retailer":"Ikea","status":"purchased","createdAt":"2026-01-03T00:00:00.000","updatedAt":"2026-01-03T00:00:00.000"},
        {"id":"d","name":"Mando","category":"Gaming","offers":[{"name":"Pack doble","sourceUrl":"https://ejemplo.es"}],"createdAt":"2026-01-04T00:00:00.000","updatedAt":"2026-01-04T00:00:00.000"},
        {"id":"e","name":"Viejo","category":"Otros","archived":true,"createdAt":"2026-01-05T00:00:00.000","updatedAt":"2026-01-05T00:00:00.000"}]}"#;
    let estado: Estado = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
    let ahora = NaiveDateTime::parse_from_str("2026-12-01 12:00", "%Y-%m-%d %H:%M").unwrap_or_default();
    Espacio::con_reloj(estado, ahora)
}

fn filtro() -> FiltroCompras {
    FiltroCompras { categoria: TODAS.into(), subcategoria: TODAS.into(), ..Default::default() }
}

fn ids(lista: &[&todo_dominio::compras::ArticuloCompra]) -> Vec<String> {
    lista.iter().map(|a| a.id.clone()).collect()
}

#[test]
fn filtra_por_estado_busqueda_y_ordena_por_prioridad() {
    let e = espacio();
    assert_eq!(ids(&e.compras_filtradas(&filtro())), ["b", "d", "a"]);
    let comprados = FiltroCompras { vista: Vista::Comprados, ..filtro() };
    assert_eq!(ids(&e.compras_filtradas(&comprados)), ["c"]);
    let ikea = FiltroCompras { vista: Vista::Todos, consulta: "IKEA".into(), ..filtro() };
    assert_eq!(ids(&e.compras_filtradas(&ikea)), ["c"]);
    let pack = FiltroCompras { consulta: "pack".into(), ..filtro() };
    assert_eq!(ids(&e.compras_filtradas(&pack)), ["d"]);
    assert_eq!(e.compras_pendientes(), 3);
    assert_eq!(e.categorias_compras(), ["Cocina", "Electrónica", "Gaming"]);
}

#[test]
fn junta_las_carpetas_de_dos_o_mas() {
    let mut e = espacio();
    let lista = e.compras_filtradas(&filtro());
    let casillas = e.casillas_compras(&lista);
    let carpeta = Casilla::Carpeta { categoria: "Electrónica".into(), subcategoria: "Tablets".into(), ids: vec!["b".into(), "a".into()] };
    assert_eq!(casillas, [carpeta, Casilla::Articulo("d".into())]);
    e.agrupar_compras("Electrónica", "Tablets", false);
    let lista = e.compras_filtradas(&filtro());
    assert_eq!(e.casillas_compras(&lista).len(), 3);
    let tablet = e.compra("a").cloned().unwrap_or_else(|| panic!());
    assert!(e.compra_reagrupable(&tablet));
}

#[test]
fn crea_edita_y_borra() {
    let mut e = espacio();
    let datos = DatosCompra {
        nombre: " Cafetera ".into(),
        categoria: "Cocina".into(),
        enlace: "https://a.es".into(),
        ofertas: vec![OfertaCompra { nombre: "Grande".into(), enlace: " https://b.es ".into() }],
        precio_objetivo: Some(40.0),
        ..Default::default()
    };
    let id = e.crear_compra(&datos);
    let a = e.compra(&id).cloned().unwrap_or_else(|| panic!());
    assert_eq!((a.nombre.as_str(), a.enlace.as_str(), a.agrupado), ("Cafetera", "https://b.es", true));
    e.alternar_comprado(&id);
    assert_eq!(e.compra(&id).map(|a| a.estado), Some(EstadoCompra::Comprado));
    e.alternar_comprado(&id);
    assert_eq!(e.compra(&id).map(|a| a.estado), Some(EstadoCompra::Guardado));
    assert!(e.poner_imagen_compra(&id, ("images/x.png", "thumbnails/x.png", "s")).is_empty());
    assert_eq!(e.poner_imagen_compra(&id, ("images/y.png", "thumbnails/y.png", "t")), ["images/x.png", "thumbnails/x.png"]);
    assert_eq!(e.borrar_compra(&id), ["images/y.png", "thumbnails/y.png"]);
    assert!(e.compra(&id).is_none());
}

#[test]
fn dinero_y_enlaces() {
    assert_eq!(dinero(12.5), "12,50 €");
    assert_eq!(texto_precio(Some(3.0)), "3,00");
    assert!(enlace_valido("https://x.es") && !enlace_valido("ftp://x") && !enlace_valido("hola"));
    assert_eq!(espacio().categorias_sugeridas_compras().len(), 5);
}

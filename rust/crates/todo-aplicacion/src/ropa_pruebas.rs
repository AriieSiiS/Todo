use chrono::{NaiveDate, NaiveDateTime};
use todo_dominio::ropa::{Clima, EstadoLavado};
use todo_dominio::Estado;

use crate::ropa::{rol_visual, texto_usos, FiltroArmario, Rol};
use crate::ropa_cambios::{DatosConjunto, DatosPrenda};
use crate::ropa_taxonomia::{categorias_con_antigua, normalizar_categoria, normalizar_colores};
use crate::Espacio;

fn momento(texto: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M").unwrap_or_default()
}

fn espacio() -> Espacio {
    let json = r#"{
      "wardrobeItems": [
        {"id":"p1","name":"Camiseta blanca","category":"Camisetas","colors":["blanco"],"favorite":false,"laundryStatus":"available","useCount":3,"price":13.0},
        {"id":"p2","name":"Vaquero azul","category":"Vaqueros","colors":["azul"],"favorite":true,"laundryStatus":"toWash"},
        {"id":"p3","name":"Zapatillas","category":"Calzado","archived":true},
        {"id":"p4","name":"Abrigo largo","category":"Abrigos","material":"lana"}
      ],
      "wardrobeOutfits": [{"id":"c1","name":"Diario","itemIds":["p1","p2"],"occasion":"diario","renderImagePath":"outfits/c1.png"}],
      "wardrobePackingLists": [{"id":"m1","name":"Playa","startDate":"2026-12-01T00:00:00.000","endDate":"2026-12-04T00:00:00.000","entries":[{"itemId":"p1","quantity":1,"packed":true}],"discardedItemIds":["p4"]}],
      "wardrobeDisplaySettings": {"showUsageCount": true}
    }"#;
    let estado: Estado = serde_json::from_str(json).unwrap_or_else(|e| panic!("estado de prueba: {e}"));
    Espacio::con_reloj(estado, momento("2026-11-27 12:00"))
}

fn ids(lista: &[&todo_dominio::ropa::Prenda]) -> Vec<String> {
    lista.iter().map(|p| p.id.clone()).collect()
}

#[test]
fn filtros_del_armario() {
    let e = espacio();
    let mut f = FiltroArmario::default();
    assert_eq!(ids(&e.prendas_armario(&f)), ["p2", "p1", "p4"]);
    f.consulta = "LANA".into();
    assert_eq!(ids(&e.prendas_armario(&f)), ["p4"]);
    f.consulta.clear();
    f.pulsar_categoria("Camisetas");
    assert_eq!(ids(&e.prendas_armario(&f)), ["p2", "p4"]);
    let categorias = crate::ropa::categorias_de(e.prendas_activas());
    assert_eq!(categorias, ["Camisetas", "Vaqueros", "Abrigos"]);
    f.pulsar_todo(&categorias);
    assert!(f.excluidas.is_empty());
    f.pulsar_todo(&categorias);
    assert!(e.prendas_armario(&f).is_empty());
    f.favoritas = true;
    assert_eq!(ids(&e.prendas_armario(&f)), ["p2"]);
    assert!(e.mostrar_usos());
    assert_eq!(texto_usos(&e.estado.prendas[0]), "3 usos · 4.33 €/uso");
}

#[test]
fn taxonomia() {
    assert_eq!(normalizar_categoria(" jeans "), "Vaqueros");
    assert_eq!(normalizar_categoria(""), "Otros");
    assert_eq!(normalizar_categoria("Capas"), "Capas");
    assert_eq!(normalizar_colores(["Burdeos", "granate", " Azul "]), ["granate", "azul"]);
    let lista = categorias_con_antigua(Some("Capas"));
    assert_eq!(&lista[lista.len() - 2..], ["Capas", "Otros"]);
    let zapas = &espacio().estado.prendas[2];
    assert_eq!(rol_visual(zapas), Rol::Calzado);
}

#[test]
fn prendas_y_conjuntos() {
    let mut e = espacio();
    e.alternar_favorita("p1");
    assert!(e.prenda("p1").is_some_and(|p| p.favorita));
    e.poner_lavado("p1", EstadoLavado::Lavando);
    let datos = DatosPrenda { nombre: " Polo ".into(), categoria: "polo".into(), colores: vec!["Oliva".into()], ..Default::default() };
    let (id, sobrantes) = e.guardar_prenda(None, &datos);
    assert!(sobrantes.is_empty());
    let polo = e.prenda(&id).cloned();
    assert_eq!(polo.as_ref().map(|p| (p.nombre.as_str(), p.categoria.as_str())), Some(("Polo", "Polos")));
    assert_eq!(polo.map(|p| p.colores), Some(vec!["verde oliva".to_owned()]));
    let quitado =
        e.editar_conjunto("c1", &DatosConjunto { nombre: "Diario".into(), prendas: vec!["p1".into()], ocasion: " casa ".into(), etiquetas: Vec::new() });
    assert_eq!(quitado.as_deref(), Some("outfits/c1.png"));
    e.registrar_uso("c1");
    assert_eq!(e.prenda("p1").map(|p| p.usos), Some(4));
    e.planificar(NaiveDate::from_ymd_opt(2026, 11, 25).unwrap_or_default(), "c1", Clima::Frio);
    let semana = e.semana_ropa(NaiveDate::from_ymd_opt(2026, 11, 27).unwrap_or_default());
    assert!(semana[2].1.is_some_and(|d| d.clima == Clima::Frio && d.ocasion == "casa"));
    e.borrar_prenda("p1");
    assert!(e.estado.conjuntos[0].prendas.is_empty());
    assert!(e.estado.maletas[0].prendas.is_empty());
}

#[test]
fn maletas() {
    let mut e = espacio();
    assert_eq!(e.anadir_conjunto_a_maleta("m1", "c1"), 1);
    assert_eq!(e.anadir_conjunto_a_maleta("m1", "c1"), 0);
    e.descartar_de_maleta("m1", "p2");
    assert!(e.maleta("m1").is_some_and(|m| !m.incluye("p2") && m.descartadas.contains(&"p2".to_owned())));
    e.anadir_a_maleta("m1", "p4");
    assert!(e.maleta("m1").is_some_and(|m| m.incluye("p4") && !m.descartadas.contains(&"p4".to_owned())));
    e.alternar_preparada("m1", "p1");
    assert_eq!(e.maleta("m1").map(|m| m.preparadas()), Some(0));
    let copia = e.duplicar_maleta("m1", "", (momento("2026-12-10 00:00"), momento("2026-12-13 00:00")), true);
    let copia = copia.and_then(|id| e.maleta(&id).cloned());
    assert_eq!(copia.as_ref().map(|m| m.nombre.as_str()), Some("Playa · otro viaje"));
    assert_eq!(copia.map(|m| m.descartadas), Some(vec!["p2".to_owned()]));
    let nueva = e.crear_maleta("  ");
    assert_eq!(e.maleta(&nueva).map(|m| m.nombre.as_str()), Some("Nuevo viaje"));
}

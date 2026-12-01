use chrono::NaiveDate;
use todo_dominio::enumerados::OrigenTarea;
use todo_dominio::recetas::{DiaMenu, IngredienteReceta, TipoComida, TipoIngrediente};
use todo_dominio::Estado;

use crate::recetas::{duracion, euros, DatosReceta, FiltroRecetas};
use crate::Espacio;

fn espacio(json: &str) -> Espacio {
    let estado: Estado = serde_json::from_str(json).expect("estado");
    let ahora = NaiveDate::from_ymd_opt(2026, 12, 1).and_then(|d| d.and_hms_opt(10, 0, 0)).expect("fecha");
    Espacio::con_reloj(estado, ahora)
}

const DATOS: &str = r#"{"recipes": [
    {"id": "r1", "title": "Tortilla", "category": "Cena", "servings": 2, "prepMinutes": 10, "cookMinutes": 15,
     "ingredients": ["4 huevos", {"text": "Sal", "group": "", "kind": "condiment"}, "  "], "instructions": ["Batir", "Cuajar"], "otro": 1},
    {"id": "r2", "title": "avena", "category": "Desayuno", "favorite": true, "ingredients": [{"text": "Avena"}, {"text": "Leche"}]},
    {"id": "r3", "title": "Vieja", "archived": true}
], "weeklyMenus": [
    {"id": "m1", "title": "Menú 01", "people": 2, "totalPriceCents": 2250, "recipeIds": ["r1", "r2"],
     "shoppingItems": [{"name": "Huevos", "group": "Huevos y lácteos", "priceCents": 250}, {"name": "Avena", "group": "Despensa"}]}
]}"#;

#[test]
fn lee_y_reescribe_sin_perder_nada() {
    let e = espacio(DATOS);
    let r = e.receta("r1").expect("receta");
    assert_eq!(r.ingredientes.len(), 2);
    assert_eq!(r.ingredientes[1].tipo, TipoIngrediente::Condimento);
    assert_eq!(e.receta("r3").map(|r| r.categoria.as_str()), Some("Sin categoría"));
    let json = serde_json::to_value(&e.estado).expect("json");
    assert_eq!(json["recipes"][0]["otro"], 1);
    assert_eq!(json["recipes"][0]["ingredients"][0]["kind"], "ingredient");
}

#[test]
fn menu_antiguo_sin_comidas() {
    let e = espacio(DATOS);
    let m = e.menu_semanal("m1").expect("menú");
    let entradas = m.entradas();
    assert_eq!(entradas.len(), 2);
    assert_eq!((entradas[1].id.as_str(), entradas[1].dia, entradas[1].comida), ("legacy-2", DiaMenu::Martes, TipoComida::Comida));
    assert_eq!(m.recetas_lista(), vec!["r1", "r2"]);
}

#[test]
fn catalogo_favoritas_primero_y_busqueda() {
    let e = espacio(DATOS);
    let todas =
        |consulta, categoria| e.catalogo_recetas(&FiltroRecetas { consulta, categoria, favoritas: false }).iter().map(|r| r.id.clone()).collect::<Vec<_>>();
    assert_eq!(todas("", None), vec!["r2", "r1"]);
    assert_eq!(todas("HUEVOS", None), vec!["r1"]);
    assert_eq!(todas("", Some("Cena")), vec!["r1"]);
    assert_eq!(e.categorias_recetas(), vec!["Cena", "Desayuno"]);
    assert_eq!(e.cuantas_favoritas(), 1);
    let desayuno: Vec<&str> = e.recetas_para_comida("", TipoComida::Desayuno).iter().map(|r| r.id.as_str()).collect();
    assert_eq!(desayuno, vec!["r2", "r1"]);
}

#[test]
fn crea_edita_y_borra() {
    let mut e = espacio(DATOS);
    let datos = DatosReceta {
        titulo: "  Gazpacho ".into(),
        raciones: 0,
        minutos_preparacion: 20_000,
        ingredientes: vec![IngredienteReceta::nuevo(" Tomates "), IngredienteReceta::nuevo("Aceite de oliva")],
        etiquetas: vec!["verano".into(), "verano".into(), " ".into()],
        ..Default::default()
    };
    let id = e.crear_receta(datos.clone());
    let r = e.receta(&id).expect("receta").clone();
    assert_eq!((r.titulo.as_str(), r.categoria.as_str(), r.raciones, r.minutos_preparacion), ("Gazpacho", "Sin categoría", 1, 10080));
    assert_eq!(r.ingredientes[0].texto, "Tomates");
    assert!(r.ingredientes[1].es_condimento());
    assert_eq!(r.etiquetas, vec!["verano"]);
    e.editar_receta(&id, DatosReceta { titulo: "Gazpacho andaluz".into(), categoria: "Comida".into(), raciones: 4, ..datos });
    assert_eq!(e.receta(&id).map(|r| (r.titulo.as_str(), r.raciones)), Some(("Gazpacho andaluz", 4)));
    let viejas = e.poner_imagen_receta(&id, ("images/a.jpg", "thumbnails/a.jpg", "sha"), None);
    assert!(viejas.is_empty());
    let viejas = e.poner_imagen_receta(&id, ("images/b.jpg", "thumbnails/b.jpg", "sha2"), None);
    assert_eq!(viejas, vec!["images/a.jpg", "thumbnails/a.jpg"]);
    e.alternar_receta_favorita(&id);
    assert!(e.receta(&id).is_some_and(|r| r.favorita));
    assert_eq!(e.borrar_receta(&id), vec!["images/b.jpg", "thumbnails/b.jpg"]);
    assert!(e.receta(&id).is_none());
}

#[test]
fn compra_y_cocina_de_una_receta() {
    let mut e = espacio(DATOS);
    let id = e.comprar_receta("r1").expect("compra");
    let t = e.estado.tarea(&id).expect("tarea").clone();
    assert_eq!(t.titulo, "Comprar ingredientes para Tortilla");
    assert_eq!(t.descripcion.as_deref(), Some("Lista generada desde Recetas · 2 raciones."));
    assert_eq!(t.origen, OrigenTarea::ListaCompra);
    let hijas: Vec<&str> = t.subtareas.iter().filter_map(|s| e.estado.tarea(s)).map(|s| s.titulo.as_str()).collect();
    assert_eq!(hijas, vec!["4 huevos", "Sal"]);
    let compras = e.estado.categorias.iter().find(|c| c.nombre == "Compras").expect("categoría");
    assert_eq!((compras.color, compras.descripcion.as_str()), (0xFFDB_A62D, "Creada automáticamente desde Recetas."));
    let cocina = e.cocinar_receta("r1").expect("cocina");
    let t = e.estado.tarea(&cocina).expect("tarea").clone();
    assert_eq!(t.descripcion.as_deref(), Some("Tiempo estimado: 25 min. · 2 raciones."));
    assert_eq!(e.estado.tarea(&t.subtareas[1]).map(|s| s.titulo.as_str()), Some("2. Cuajar"));
    assert!(e.comprar_receta("r3").is_err());
    assert_eq!(e.estado.categorias.iter().filter(|c| c.nombre == "Compras").count(), 1);
}

#[test]
fn compra_del_menu_entero_y_de_una_seleccion() {
    let mut e = espacio(DATOS);
    let id = e.comprar_menu("m1", &[]).expect("menú");
    let t = e.estado.tarea(&id).expect("tarea").clone();
    assert_eq!(t.titulo, "Comprar Menú 01");
    assert_eq!(t.descripcion.as_deref(), Some("Lista de compra del menú para 2 personas · semana completa · Presupuesto aproximado: 22,50 €."));
    assert_eq!(e.estado.tarea(&t.subtareas[0]).and_then(|s| s.descripcion.clone()).as_deref(), Some("Huevos y lácteos · Precio orientativo: 2,50 €"));
    let id = e.comprar_menu("m1", &["legacy-2".into()]).expect("selección");
    let t = e.estado.tarea(&id).expect("tarea").clone();
    assert_eq!(t.titulo, "Comprar selección de Menú 01");
    assert_eq!(t.descripcion.as_deref(), Some("Lista de compra del menú para 2 personas · 1 comida · 1 día"));
    let hijas: Vec<String> =
        t.subtareas.iter().filter_map(|s| e.estado.tarea(s)).map(|s| format!("{}|{}", s.titulo, s.descripcion.clone().unwrap_or_default())).collect();
    assert_eq!(hijas, vec!["Avena|avena", "Leche|avena"]);
    assert!(e.lista_a_mano("  ", "pan").is_err());
    let id = e.lista_a_mano("Súper", "pan\n\n leche ").expect("lista");
    assert_eq!(e.estado.tarea(&id).map(|t| t.subtareas.len()), Some(2));
}

#[test]
fn cambia_las_comidas_del_menu() {
    let mut e = espacio(DATOS);
    e.poner_comida("m1", DiaMenu::Lunes, TipoComida::Cena, Some("r2"));
    e.poner_comida("m1", DiaMenu::Martes, TipoComida::Comida, None);
    e.poner_comida("m1", DiaMenu::Lunes, TipoComida::Desayuno, Some("no-existe"));
    let m = e.menu_semanal("m1").expect("menú");
    let comidas: Vec<(DiaMenu, TipoComida, String)> = m.entradas().into_iter().map(|x| (x.dia, x.comida, x.receta)).collect();
    assert_eq!(comidas, vec![(DiaMenu::Lunes, TipoComida::Comida, "r1".into()), (DiaMenu::Lunes, TipoComida::Cena, "r2".into())]);
    assert_eq!(m.recetas(), vec!["r1", "r2"]);
}

#[test]
fn textos_de_tiempo_y_precio() {
    let e = espacio(DATOS);
    assert_eq!(duracion(e.receta("r1").expect("r1")), "25 min");
    assert_eq!(duracion(e.receta("r2").expect("r2")), "Tiempo pendiente");
    assert_eq!((euros(2200), euros(2250), euros(67)), ("22 €".into(), "22,50 €".into(), "0,67 €".into()));
}

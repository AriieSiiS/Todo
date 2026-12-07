use super::*;

fn catalogo() -> Catalogo {
    let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/colecciones/colecciones.json");
    Catalogo::desde_json(&std::fs::read_to_string(ruta).unwrap_or_default())
}

#[test]
fn lee_el_catalogo_con_universos() {
    let cat = catalogo();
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
fn la_ficha_pendiente_de_blame_abre_los_seis_tomos() {
    let cat = catalogo();
    let mut espacio = crate::Espacio::new(
        serde_json::from_value(serde_json::json!({"libraryItems": [{
            "id": "manga", "type": "book", "title": "BLAME!", "creatorOrDirector": "Manga",
            "status": "pending", "publicationStatus": "finished"
        }]}))
        .unwrap(),
    );
    assert!(cat.desglosar_mangas(&mut espacio));
    let manga = espacio.obra("manga").unwrap();
    let coleccion = cat.coleccion_de_tomos(&espacio, manga).unwrap();
    let numeros: Vec<_> = coleccion.obras().into_iter().filter_map(|i| cat.obras[i].numero_saga).collect();
    assert_eq!(numeros, [1, 2, 3, 4, 5, 6]);
    assert_eq!(estado_obra(&espacio, &cat.obras[coleccion.obras()[0]]), Some(todo_dominio::enumerados::EstadoBiblioteca::Pendiente));
    assert!(coleccion.obras()[1..].iter().all(|&i| estado_obra(&espacio, &cat.obras[i]).is_none()));
}

#[test]
fn ghibli_tiene_portada_inicial_y_permite_usar_las_primeras_obras() {
    let cat = catalogo();
    let coleccion = cat.por_nombre("Ghibli").unwrap();
    assert_eq!(coleccion.obras().len(), 25);
    let mut espacio = crate::Espacio::new(serde_json::from_str("{}").unwrap());
    assert_eq!(cat.portada_coleccion(&espacio, coleccion).as_deref(), Some("assets/colecciones/portadas/studio-ghibli.jpg"));
    espacio.poner_portada_coleccion(coleccion, PortadaElegida::Primeras);
    assert!(cat.portada_coleccion(&espacio, coleccion).is_none());
}

#[test]
fn ordena_y_lee_fechas() {
    let orden = vec!["c".to_owned(), "a".to_owned()];
    assert_eq!(segun_orden(vec!["a", "b", "c"], Some(&orden), |s| (*s).to_owned()), vec!["c", "a", "b"]);
    assert_eq!(dia_de_salida("Prevista el 18 de febrero de 2027."), chrono::NaiveDate::from_ymd_opt(2027, 2, 18));
    assert_eq!(dia_de_salida("Otoño de 2027"), None);
}

#[test]
fn las_referencias_del_catalogo_incluyen_cada_temporada() {
    let cat = Catalogo::desde_json(
        r#"{"colecciones":[
        {"id":"a","nombre":"A","grupos":[{"nombre":"Series","obras":[
            {"id":"serie","title":"Serie","type":"movieSeries","mediaType":"series","seasonCount":2,"coverUrl":"portada.jpg"}
        ]}]},
        {"id":"b","nombre":"B","grupos":[{"nombre":"Series","obras":[{"ref":"a/serie"}]}]}
    ]}"#,
    );
    let indices = cat.por_id("b").unwrap().obras();
    assert_eq!(indices, cat.por_id("a").unwrap().obras());
    assert_eq!(indices.len(), 2);
    let segunda = &cat.obras[indices[1]];
    assert_eq!(segunda.titulo, "Serie · Temporada 2");
    assert_eq!(segunda.portada.as_deref(), Some("portada.jpg"));
    assert_eq!(segunda.claves_catalogo, ["a/serie-temporada-2"]);
}

#[test]
fn las_temporadas_conservan_su_ficha_y_portada_individual() {
    let cat = Catalogo::desde_json(
        r#"{"colecciones":[{"id":"a","nombre":"A","grupos":[{"nombre":"Series","obras":[{"id":"serie","title":"Serie","type":"movieSeries","mediaType":"series","seasonCount":2,"coverUrl":"original.jpg"}]}]}]}"#,
    );
    let espacio = crate::Espacio::new(
        serde_json::from_value(serde_json::json!({"libraryItems": [{
            "id": "personal", "type": "movieSeries", "mediaType": "series", "title": "Serie · Temporada 2",
            "seasonNumber": 2, "seasonCount": 2, "coverUrl": "nueva.jpg"
        }]}))
        .unwrap(),
    );
    let origen = espacio.obra("personal").unwrap();
    let temporadas = cat.de_temporadas(&espacio, origen).unwrap();
    let [primera, segunda] = temporadas.obras.as_slice() else { panic!("Faltan temporadas") };
    assert_eq!((primera.temporada, segunda.temporada), (Some(1), Some(2)));
    assert_eq!(primera.portada.as_deref(), Some("original.jpg"));
    assert!(obra_en_biblioteca(&espacio, primera).is_none());
    assert_eq!(obra_en_biblioteca(&espacio, segunda).unwrap().id, origen.id);
    assert_eq!(segunda.portada.as_deref(), Some("nueva.jpg"));
}

#[test]
fn la_ficha_del_manga_enlaza_sus_tomos_aunque_comparta_el_nombre() {
    let cat = catalogo();
    let mut espacio = crate::Espacio::new(
        serde_json::from_value(serde_json::json!({"libraryItems": [{
            "id": "manga", "type": "book", "title": "Dig It", "collectionName": "Dig It", "creatorOrDirector": "Manga",
            "currentVolume": 2, "readVolumes": [1], "status": "inProgress", "coverUrl": "personal.jpg"
        }]}))
        .unwrap(),
    );
    assert!(cat.desglosar_mangas(&mut espacio));
    assert!(!cat.desglosar_mangas(&mut espacio));
    let manga = espacio.obra("manga").unwrap();
    assert_eq!(manga.numero_saga, Some(2));
    assert_eq!(manga.portada.as_deref(), Some("personal.jpg"));
    assert_eq!(manga.progreso_total, Some(3));
    let coleccion = cat.coleccion_de_tomos(&espacio, manga).expect("colección de Dig It");
    assert_eq!(coleccion.id, "dig-it");
    let tomo = &cat.obras[coleccion.obras()[0]];
    let leido = obra_en_biblioteca(&espacio, tomo).unwrap();
    assert_eq!(leido.estado, todo_dominio::enumerados::EstadoBiblioteca::Completado);
    assert!(leido.completado.is_none());
    assert_ne!(leido.id, manga.id);
    assert_ne!(leido.portada, manga.portada);
    espacio.poner_coleccion_oculta(&clave_borrada(coleccion), true);
    assert!(cat.coleccion_de_tomos(&espacio, espacio.obra("manga").unwrap()).is_none());
}

#[test]
fn ignorar_un_arrastre_sin_destino_conserva_el_orden() {
    let ids = |lista: &[&str]| lista.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let original = ids(&["a", "b", "c"]);
    assert_eq!(orden_tras_soltar(original.clone(), &ids(&["b"]), "b"), original);
    assert_eq!(orden_tras_soltar(original.clone(), &ids(&["a", "c"]), "b"), original);
}

#[test]
fn coloca_la_obra_soltada() {
    let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    // «b» está oculta por un filtro y no se ve: conserva su sitio.
    let orden = ids(&["a", "b", "c", "d"]);
    assert_eq!(orden_tras_soltar(orden.clone(), &ids(&["d", "a", "c"]), "d"), ids(&["d", "a", "b", "c"]));
    assert_eq!(orden_tras_soltar(orden.clone(), &ids(&["c", "d", "a"]), "a"), ids(&["b", "c", "d", "a"]));
    assert_eq!(orden_tras_soltar(orden, &ids(&["a"]), "a"), ids(&["a", "b", "c", "d"]));
    let mut lista = vec![1, 2, 3];
    mover_a(&mut lista, &3, 0);
    assert_eq!(lista, vec![3, 1, 2]);
    mover_a(&mut lista, &3, 9);
    assert_eq!(lista, vec![1, 2, 3]);
}

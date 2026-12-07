use chrono::{NaiveDate, NaiveDateTime};
use serde_json::{json, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;

use super::juegos::{app_de_juego, DatosSteam, ResumenJuegos};
use super::libros::{racha, ResumenLibros};
use super::modelo::{listos, musica, normalizar, Ajustes, EstadoWrapped, Musica, Tipo};
use super::obras::{nombres, Entrada};
use super::pantalla::{minutos_de_obra, ResumenPantalla};
use crate::biblioteca::colecciones::Catalogo;

fn obra(v: Value) -> ElementoBiblioteca {
    serde_json::from_value(v).unwrap()
}

fn momento(texto: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M").unwrap()
}

#[test]
fn normaliza_titulos() {
    assert_eq!(normalizar("  El Señor de los Anillos: La Comunidad! "), "el senor de los anillos la comunidad");
    assert_eq!(nombres(Some("Ana y Luis / Pepe, X, Unknown")), ["Ana", "Luis", "Pepe"]);
}

#[test]
fn publicacion_y_listos() {
    let mut ajustes = Ajustes::default();
    assert_eq!(ajustes.publicacion(2026), momento("2026-12-31 10:00"));
    ajustes.mes = 1;
    ajustes.dia = 40;
    assert_eq!(ajustes.publicacion(2026), momento("2027-01-31 10:00"));
    let ajustes = Ajustes::default();
    let mut estado = EstadoWrapped::default();
    let ahora = momento("2027-01-05 12:00");
    assert_eq!(listos(ahora, &ajustes, &estado, |t, _| t == Tipo::Libros), [(Tipo::Libros, 2026)]);
    estado.marcar_visto(Tipo::Libros, 2026, ahora);
    assert!(listos(ahora, &ajustes, &estado, |_, _| true).iter().all(|l| l.0 != Tipo::Libros));
    assert!(listos(momento("2027-03-01 12:00"), &ajustes, &EstadoWrapped::default(), |_, _| true).is_empty());
}

#[test]
fn ajustes_por_anio_y_archivo() {
    let datos = json!({"libros": {"excluir": ["A"], "musica": "neon"}, "libros-2026": {"excluir": ["B"], "segundosPorDiapositiva": 50}, "propio": 1});
    let ajustes = Ajustes::desde_json(&datos);
    let a = ajustes.para(Tipo::Libros, 2026);
    assert_eq!(a.excluir, ["A", "B"]);
    assert_eq!(a.segundos, Some(30));
    assert_eq!(musica(a.musica.as_deref(), Tipo::Libros), Musica::Pista("neon.mp3"));
    assert_eq!(musica(None, Tipo::Juegos), Musica::Pista("neon.mp3"));
    let archivo = ajustes.sobre_archivo(Some(&datos));
    assert_eq!(archivo["propio"], 1);
    assert_eq!(archivo["publicacion"]["dia"], 31);
}

#[test]
fn duraciones_de_pantalla() {
    let peli = |d: &str| obra(json!({"id": "p", "type": "movieSeries", "title": "P", "mediaType": "movie", "duration": d}));
    assert_eq!(minutos_de_obra(&peli("2 h 52 min")).minutos, 172);
    assert_eq!(minutos_de_obra(&peli("137 min")).minutos, 137);
    assert!(minutos_de_obra(&peli("")).estimado);
    let serie = obra(json!({"id": "s", "type": "movieSeries", "title": "S", "mediaType": "series", "duration": "41-61 min, 24 episodios"}));
    let m = minutos_de_obra(&serie);
    assert_eq!((m.minutos, m.episodios, m.estimado), (51 * 24, 24, false));
    let anime = obra(json!({"id": "a", "type": "movieSeries", "title": "A", "mediaType": "series", "country": "Japón", "seasonCount": 2}));
    assert_eq!(minutos_de_obra(&anime).minutos, 24 * 24);
}

#[test]
fn temporadas_completas_y_episodios_por_anio() {
    let primera = obra(
        json!({"id": "s1", "type": "movieSeries", "title": "Serie · Temporada 1", "mediaType": "series", "seasonNumber": 1, "seasonCount": 2, "status": "completed", "completedDate": "2025-11-05", "progressTotal": 8, "duration": "45 min, 20 episodios"}),
    );
    let segunda = obra(
        json!({"id": "s2", "type": "movieSeries", "title": "Serie · Temporada 2", "mediaType": "series", "seasonNumber": 2, "seasonCount": 2, "status": "completed", "completedDate": "2026-03-03", "progressTotal": 12, "duration": "45 min, 20 episodios"}),
    );
    let catalogo = Catalogo::default();
    let calcular = |biblioteca, anio| ResumenPantalla::calcular(Entrada { biblioteca, propositos: &[], catalogo: &catalogo, anio }, Default::default());
    let biblioteca = [primera.clone(), segunda.clone()];
    let resumen = calcular(&biblioteca, 2026);
    assert_eq!(resumen.episodios, 12);
    let [serie] = resumen.series_vistas.as_slice() else { panic!("Falta la serie completa") };
    assert_eq!((serie.titulo, serie.temporadas, serie.episodios), ("Serie", 2, Some(20)));
    assert!(calcular(&biblioteca, 2025).series_vistas.is_empty());
    assert!(calcular(&biblioteca[..1], 2025).series_vistas.is_empty());

    let mut segunda = segunda;
    segunda.progreso_total = None;
    assert_eq!(minutos_de_obra(&segunda).episodios, 0);
    let biblioteca = [primera, segunda];
    assert_eq!(calcular(&biblioteca, 2026).series_vistas[0].episodios, None);
}

#[test]
fn wrapped_separa_tomos_de_libros_y_detecta_el_manga_completo() {
    let catalogo = Catalogo::desde_json(
        r#"{"colecciones":[{"id":"manga","nombre":"Manga","grupos":[{"nombre":"Tomos","obras":[
        {"id":"m1","title":"Manga 1","type":"book","creatorOrDirector":"Manga","collectionNumber":1,"progressTotal":7},
        {"id":"m2","title":"Manga 2","type":"book","creatorOrDirector":"Manga","collectionNumber":2,"progressTotal":8}
    ]}]}]}"#,
    );
    let tomo = |numero, fecha| {
        obra(json!({
            "id": format!("t{numero}"), "type": "book", "title": format!("Manga {numero}"), "creatorOrDirector": "Manga",
            "collectionName": "Manga", "collectionNumber": numero, "status": "completed", "publicationStatus": "finished", "completedDate": fecha
        }))
    };
    let biblioteca =
        [tomo(1, "2025-11-05"), tomo(2, "2026-03-03"), obra(json!({"id":"l","type":"book","title":"Libro","status":"completed","completedDate":"2026-04-04"}))];
    let calcular = |biblioteca, anio| ResumenLibros::calcular(Entrada { biblioteca, propositos: &[], catalogo: &catalogo, anio }, Default::default());
    let resumen = calcular(&biblioteca, 2026);
    assert_eq!((resumen.libros_terminados(), resumen.tomos, resumen.capitulos), (1, 1, 8));
    let [manga] = resumen.mangas_al_dia.as_slice() else { panic!("Falta el manga completo") };
    assert_eq!((manga.titulo, manga.tomos, manga.capitulos, manga.terminado), ("Manga", 2, Some(15), true));
    assert!(calcular(&biblioteca[..1], 2025).mangas_al_dia.is_empty());
}

#[test]
fn racha_de_dias() {
    let d = |n| NaiveDate::from_ymd_opt(2026, 3, n).unwrap();
    let r = racha([d(1), d(2), d(4), d(5), d(6), d(9)].into_iter());
    assert_eq!((r.dias, r.inicio, r.fin), (3, Some(d(4)), Some(d(6))));
}

#[test]
fn resumen_de_libros_y_pantalla() {
    let libro = |id: &str, nota: f64, fin: &str| {
        obra(
            json!({"id": id, "type": "book", "title": id, "status": "completed", "completedDate": fin, "rating": nota, "author": "Ana y Luis", "genre": "Fantasía, Aventura", "collectionName": "Saga", "collectionNumber": 1}),
        )
    };
    let biblioteca = vec![
        libro("uno", 5.0, "2026-02-01T10:00:00"),
        libro("dos", 3.0, "2026-05-01T10:00:00"),
        libro("tres", 4.5, "2026-05-01T12:00:00"),
        libro("viejo", 4.0, "2025-05-01T12:00:00"),
        obra(
            json!({"id": "peli", "type": "movieSeries", "title": "Peli", "status": "completed", "completedDate": "2026-07-01T22:00:00", "duration": "100 min", "country": "Japon y Francia"}),
        ),
    ];
    let catalogo = Catalogo::default();
    let entrada = Entrada { biblioteca: &biblioteca, propositos: &[], catalogo: &catalogo, anio: 2026 };
    let r = ResumenLibros::calcular(entrada, Default::default());
    assert_eq!(r.comun.terminados.len(), 3);
    assert_eq!(r.comun.terminados_anterior, 1);
    assert_eq!(r.comun.destacado.map(|d| d.id.as_str()), Some("uno"));
    assert_eq!(r.comun.peor_valorado.map(|d| d.id.as_str()), Some("dos"));
    assert_eq!(r.comun.creadores.iter().map(|c| (c.nombre.as_str(), c.obras.len(), c.nuevo)).collect::<Vec<_>>(), [("Ana", 3, false), ("Luis", 3, false)]);
    assert_eq!(r.comun.generos[0], ("Fantasía".to_owned(), 3));
    assert_eq!(r.comun.terminados_dia_record.len(), 2);
    assert_eq!(r.comun.sagas[0].leidos.len(), 3);
    let p = ResumenPantalla::calcular(entrada, Default::default());
    assert_eq!(p.minutos_totales(), 100);
    assert_eq!(p.paises, [("Francia".to_owned(), 1), ("Japón".to_owned(), 1)]);
}

#[test]
fn logros_de_steam() {
    let juego =
        obra(json!({"id": "j", "type": "game", "title": "J", "status": "inProgress", "externalUrl": "https://store.steampowered.com/app/620/Portal_2/"}));
    assert_eq!(app_de_juego(&juego), Some(620));
    let logros = json!({"achievements": [
        {"name": "A", "unlocked": true, "unlock_time": 1_780_000_000, "global_percent": 3.5},
        {"name": "B", "unlocked": true, "unlock_time": 1_780_050_000, "global_percent": 50.0},
        {"name": "C", "unlocked": false}
    ], "playtime_minutes": 300});
    let steam = DatosSteam { logros: [(620, logros)].into_iter().collect(), ..DatosSteam::default() };
    let biblioteca = vec![juego];
    let catalogo = Catalogo::default();
    let entrada = Entrada { biblioteca: &biblioteca, propositos: &[], catalogo: &catalogo, anio: 2026 };
    let r = ResumenJuegos::calcular(entrada, &steam, Default::default());
    assert_eq!(r.logros.len(), 2);
    assert_eq!(r.logro_mas_raro.as_ref().map(|l| l.nombre.as_str()), Some("A"));
    assert_eq!(r.minutos_jugados(), 300.0);
    assert!(r.completados.is_empty());
}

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

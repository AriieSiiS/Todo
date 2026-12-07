//! Las curiosidades («¿A que no lo adivinas?») de cada tipo de Wrapped.

use super::*;

pub(super) fn curiosidades_libros(l: &ResumenLibros<'_>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    for manga in &l.mangas_al_dia {
        let detalle = if manga.terminado { "Terminaste el manga" } else { "Leíste todos los tomos registrados" };
        let capitulos = manga.capitulos.map_or_else(String::new, |n| format!(" · {n} capítulos"));
        lista.push((format!("«{}» al día", manga.titulo), format!("{detalle}. {} tomos{capitulos}.", manga.tomos), Icono::Libros));
    }
    if l.fisicos > 0 && l.digitales > 0 {
        let gana = if l.fisicos >= l.digitales { "El papel sigue ganando" } else { "La pantalla se impone" };
        lista.push((format!("{} · {}", l.fisicos, l.digitales), format!("en papel y en pantalla. {gana}."), Icono::Capas));
    }
    if let Some(libro) = l.libro_mas_rapido.filter(|_| l.dias_libro_mas_rapido <= 21) {
        let n = l.dias_libro_mas_rapido;
        lista.push((format!("{n} {}", if n == 1 { "día" } else { "días" }), format!("tardaste en devorar «{}».", libro.titulo), Icono::Rayo));
    }
    lista
}

/// Las de libros que van detrás de «añadidos».
pub(super) fn curiosidades_libros_final(l: &ResumenLibros<'_>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    let n = l.citas.len();
    if n > 0 {
        lista.push((n.to_string(), plural(n, "cita subrayada en el Kindle.", "citas subrayadas en el Kindle.").to_owned(), Icono::Cita));
    }
    let n = l.comun.en_curso.len();
    if n > 0 && l.comun.terminados.len() < 3 {
        lista.push((n.to_string(), plural(n, "lectura a medias ahora mismo.", "lecturas a medias ahora mismo.").to_owned(), Icono::Marcador));
    }
    lista
}

pub(super) fn curiosidades_pantalla(p: &ResumenPantalla<'_>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    for serie in &p.series_vistas {
        let episodios = serie.episodios.map_or_else(String::new, |n| format!(" · {n} {}", if n == 1 { "episodio" } else { "episodios" }));
        let temporadas = if serie.temporadas == 1 { "temporada" } else { "temporadas" };
        lista.push((
            format!("«{}» al día", serie.titulo),
            format!("Viste todas las temporadas disponibles. {} {temporadas}{episodios}.", serie.temporadas),
            Icono::Cine,
        ));
    }
    let n = p.estrenos.len();
    if n > 0 {
        lista.push((
            format!("{n} {}", plural(n, "estreno", "estrenos")),
            format!("de {}: viste lo más nuevo casi recién salido.", p.comun.anio),
            Icono::Estreno,
        ));
    }
    if let Some(primera) = p.en_cine.first() {
        let texto = if p.en_cine.len() == 1 { format!("«{}», en pantalla grande.", primera.titulo) } else { "con butaca y palomitas.".to_owned() };
        lista.push((format!("{} en el cine", p.en_cine.len()), texto, Icono::Cine));
    }
    if let Some(primera) = p.repetidas.first() {
        let n = p.repetidas.len();
        lista.push((format!("{n} {}", plural(n, "repetida", "repetidas")), format!("porque «{}» merecía otra vuelta.", primera.titulo), Icono::Repetir));
    }
    lista
}

pub(super) fn curiosidades_juegos(j: &ResumenJuegos<'_>, maraton: Option<Curiosidad>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    if let (Some(dia), Some(juego)) = (j.dia_record.filter(|_| j.logros_dia_record >= 3), j.juego_dia_record) {
        lista.push((
            format!("{} logros", j.logros_dia_record),
            format!("en un solo día, el {}, con «{}».", fecha_larga(dia, false), juego.titulo),
            Icono::Trofeo,
        ));
    }
    lista.extend(maraton);
    if let Some(primero) = j.completados.first() {
        let texto =
            if j.completados.len() == 1 { format!("«{}», con todos sus logros.", primero.juego.titulo) } else { "juegos con todos sus logros.".to_owned() };
        lista.push((format!("{} al 100 %", j.completados.len()), texto, Icono::Medalla));
    }
    lista
}

pub(super) fn curiosidades_general(g: &ResumenGeneral<'_>) -> Vec<Curiosidad> {
    let mut lista = vec![(format!("{} días", g.dias_con_final), "del año en los que terminaste algo.".to_owned(), Icono::Calendario)];
    if let Some(u) = g.universos.first() {
        lista.push((u.nombre.clone(), format!("te acompañó en {} formatos distintos.", u.tipos().len()), Icono::Mundo));
    }
    lista
}

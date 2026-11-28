//! Textos de Biblioteca (`_libraryTypePluralLabel`, `_libraryStatus…`).

use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca, TipoMedio};
use todo_dominio::fecha::FechaHora;

use crate::formato::mes_corto;

pub fn tipo_plural(tipo: TipoBiblioteca) -> &'static str {
    match tipo {
        TipoBiblioteca::Juego => "Juegos",
        TipoBiblioteca::Libro => "Libros",
        TipoBiblioteca::PeliSerie => "Pelis y series",
    }
}

pub fn tipo_singular(tipo: TipoBiblioteca) -> &'static str {
    match tipo {
        TipoBiblioteca::Juego => "Juego",
        TipoBiblioteca::Libro => "Libro",
        TipoBiblioteca::PeliSerie => "Película o serie",
    }
}

/// «Serie» o «Película» en vez de «Película o serie» (`_libraryTypeSingularLabel`).
pub fn tipo_de(e: &ElementoBiblioteca) -> &'static str {
    match (e.tipo, e.ficha.medio) {
        (TipoBiblioteca::PeliSerie, Some(TipoMedio::Serie)) => "Serie",
        (TipoBiblioteca::PeliSerie, _) => "Película",
        (tipo, _) => tipo_singular(tipo),
    }
}

pub fn estado_plural(estado: Option<EstadoBiblioteca>) -> &'static str {
    match estado {
        Some(EstadoBiblioteca::Pendiente) => "Pendientes",
        Some(EstadoBiblioteca::EnCurso) => "En curso",
        Some(EstadoBiblioteca::Completado) => "Completados",
        None => "Todo",
    }
}

pub fn estado_singular(estado: Option<EstadoBiblioteca>) -> &'static str {
    match estado {
        Some(EstadoBiblioteca::Pendiente) => "Pendiente",
        Some(EstadoBiblioteca::EnCurso) => "En curso",
        Some(EstadoBiblioteca::Completado) => "Completado",
        None => "Contenido",
    }
}

/// «pendientes», «completado»… según la cuenta.
pub fn estado_cuenta(estado: Option<EstadoBiblioteca>, cuenta: usize) -> &'static str {
    let uno = cuenta == 1;
    match estado {
        Some(EstadoBiblioteca::Pendiente) if uno => "pendiente",
        Some(EstadoBiblioteca::Pendiente) => "pendientes",
        Some(EstadoBiblioteca::EnCurso) => "en curso",
        Some(EstadoBiblioteca::Completado) if uno => "completado",
        Some(EstadoBiblioteca::Completado) => "completados",
        None if uno => "elemento",
        None => "elementos",
    }
}

pub fn vacio(estado: Option<EstadoBiblioteca>) -> &'static str {
    match estado {
        Some(EstadoBiblioteca::Pendiente) => "No hay contenido pendiente para este filtro.",
        Some(EstadoBiblioteca::EnCurso) => "No hay contenido en curso para este filtro.",
        Some(EstadoBiblioteca::Completado) => "No hay contenido completado para este filtro.",
        None => "No hay contenido en la biblioteca.",
    }
}

/// «Ver los 12 libros completados» (`_librarySeeAllLabel`).
pub fn ver_todos(tipo: TipoBiblioteca, cuenta: usize, estado: Option<EstadoBiblioteca>) -> String {
    let estado = estado_cuenta(estado, cuenta);
    match tipo {
        TipoBiblioteca::Juego => format!("Ver los {cuenta} juegos {estado}"),
        TipoBiblioteca::Libro => format!("Ver los {cuenta} libros {estado}"),
        TipoBiblioteca::PeliSerie => format!("Ver las {cuenta} películas y series {estado}"),
    }
}

/// «24 nov 2026» (`_libraryDate`).
pub fn fecha(f: &FechaHora) -> String {
    let dia = f.dia();
    format!("{} {} {}", chrono::Datelike::day(&dia), mes_corto(dia), chrono::Datelike::year(&dia))
}

/// Fecha de finalización o el estado (`_libraryItemStatusMeta`).
pub fn meta_estado(e: &ElementoBiblioteca) -> String {
    match (&e.completado, e.estado) {
        (Some(f), EstadoBiblioteca::Completado) => fecha(f),
        _ => estado_singular(Some(e.estado)).to_owned(),
    }
}

/// «4» o «3.5» (`_formatRating`).
pub fn valoracion(v: f64) -> String {
    let redondo = v.round();
    if (v - redondo).abs() < 0.05 {
        format!("{}", redondo as i64)
    } else {
        format!("{v:.1}")
    }
}

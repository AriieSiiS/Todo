//! Progreso que se pinta en las portadas (`_libraryCardProgress`), el
//! progreso manual de series y mangas (`textoProgresoManual`…) y las chapas
//! de colección (`_libraryCollectionLabels`).

use todo_dominio::biblioteca::{ElementoBiblioteca, Lectura};
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca, TipoMedio};
use todo_dominio::fecha::FechaHora;

/// Franja de progreso de una portada.
#[derive(Clone, Debug, PartialEq)]
pub struct Franja {
    pub texto: String,
    /// De 0 a 1, si se puede calcular.
    pub fraccion: Option<f64>,
}

impl Franja {
    pub fn porcentaje(&self) -> Option<i64> {
        self.fraccion.map(|f| (f * 100.0).round() as i64)
    }
}

/// ¿Admite el elemento un progreso manual de episodios o capítulos?
pub fn admite_manual(e: &ElementoBiblioteca) -> bool {
    match e.tipo {
        TipoBiblioteca::PeliSerie => e.ficha.medio == Some(TipoMedio::Serie),
        TipoBiblioteca::Libro => e.ficha.creador.as_deref() == Some("Manga"),
        TipoBiblioteca::Juego => false,
    }
}

/// Una ficha terminada conserva su progreso y ya no admite incrementos.
pub fn puede_marcar_unidad(e: &ElementoBiblioteca) -> bool {
    e.estado != EstadoBiblioteca::Completado && admite_manual(e)
}

/// Episodio o capítulo actual: si está en curso sin anotar, el primero.
pub fn actual_efectivo(e: &ElementoBiblioteca) -> i64 {
    e.progreso_actual.unwrap_or(i64::from(e.estado == EstadoBiblioteca::EnCurso))
}

fn total_manual(e: &ElementoBiblioteca) -> Option<i64> {
    e.progreso_total.filter(|t| *t > 0)
}

/// «T1 · 3 / 9 episodios» o «24 / 86 capítulos».
pub fn texto_manual(e: &ElementoBiblioteca) -> Option<String> {
    if !admite_manual(e) || (e.progreso_actual.is_none() && e.progreso_total.is_none() && e.estado != EstadoBiblioteca::EnCurso) {
        return None;
    }
    let actual = actual_efectivo(e);
    let total = total_manual(e);
    let manga = e.tipo == TipoBiblioteca::Libro;
    if super::colecciones::es_tomo(e) && e.estado != EstadoBiblioteca::EnCurso && (e.estado == EstadoBiblioteca::Completado || actual == 0) {
        return total.map(|n| format!("{n} {}", if n == 1 { "capítulo" } else { "capítulos" }));
    }
    let singular = total.is_none() && actual == 1;
    let unidad = match (manga, singular) {
        (true, true) => "capítulo",
        (true, false) => "capítulos",
        (false, true) => "episodio",
        (false, false) => "episodios",
    };
    let temporada = e.progreso_temporada.filter(|_| !manga).map_or(String::new(), |t| format!("T{t} · "));
    let cuenta = total.map_or(actual.to_string(), |t| format!("{actual} / {t}"));
    Some(format!("{temporada}{cuenta} {unidad}"))
}

pub fn fraccion_manual(e: &ElementoBiblioteca) -> Option<f64> {
    let total = total_manual(e).filter(|_| admite_manual(e))?;
    Some((actual_efectivo(e) as f64 / total as f64).clamp(0.0, 1.0))
}

/// Páginas del libro (`bookPageTotal`): las del lector si pagina por su
/// cuenta; si no, las de la edición («320 páginas») o las del lector.
pub fn paginas_libro(paginas: Option<&str>, lectura: Option<Lectura<'_>>, manual: bool) -> Option<i64> {
    if let Some(l) = lectura.filter(|l| !manual && l.paginacion_propia()) {
        return Some(l.paginas_totales()).filter(|t| *t > 0);
    }
    if let Some(editorial) = paginas.and_then(paginas_de_edicion) {
        return Some(editorial);
    }
    if manual && lectura.is_some_and(|l| l.paginacion_propia()) {
        return None;
    }
    lectura.map(|l| l.paginas_totales()).filter(|t| *t > 0)
}

/// Número inicial de «320», «320 páginas» o «320 págs. (tapa blanda)».
fn paginas_de_edicion(texto: &str) -> Option<i64> {
    let texto = texto.trim_start();
    let cifras: String = texto.chars().take_while(char::is_ascii_digit).collect();
    if cifras.is_empty() || cifras.len() > 7 {
        return None;
    }
    let resto = texto[cifras.len()..].trim_start();
    let resto = ["páginas", "página", "págs.", "págs", "pág.", "pág"]
        .iter()
        .find_map(|p| resto.get(..p.len()).filter(|r| r.to_lowercase() == *p).map(|_| resto[p.len()..].trim_start()))
        .unwrap_or(resto);
    if !(resto.is_empty() || resto.starts_with('(')) {
        return None;
    }
    cifras.parse().ok().filter(|n| *n > 0)
}

/// Unidad que se muestra (`effectivePageUnit`).
pub fn unidad_efectiva(l: Lectura<'_>) -> &'static str {
    match l.unidad() {
        "screen" => "screen",
        "page" => "page",
        "estimated_page" => "estimated_page",
        _ if l.posicion().is_empty() => "page",
        _ => "unknown",
    }
}

/// «Página», «Pantalla» o «Posición en KOReader» (`pageLabel`).
pub fn etiqueta_pagina(l: Lectura<'_>) -> &'static str {
    match unidad_efectiva(l) {
        "screen" => "Pantalla",
        "page" | "estimated_page" => "Página",
        _ => "Posición en KOReader",
    }
}

/// `readingPageUnitLabel`.
pub fn nombre_unidad(unidad: &str, plural: bool) -> &'static str {
    match (unidad, plural) {
        ("screen", false) => "pantalla",
        ("screen", true) => "pantallas",
        ("page" | "estimated_page", false) => "página",
        ("page" | "estimated_page", true) => "páginas",
        (_, false) => "posición",
        (_, true) => "posiciones",
    }
}

/// Franja de la portada: solo con datos reales. `logros` son los guardados
/// en local (desbloqueados, total).
pub fn franja(e: &ElementoBiblioteca, logros: Option<(usize, usize)>) -> Option<Franja> {
    if e.estado == EstadoBiblioteca::Completado {
        return None;
    }
    let en_curso = e.estado == EstadoBiblioteca::EnCurso;
    let vacio = en_curso && admite_manual(e) && e.progreso_actual.is_none() && total_manual(e).is_none();
    let unidad = if e.tipo == TipoBiblioteca::Libro { "capítulos" } else { "episodios" };
    let manual_real = || {
        (actual_efectivo(e) >= 1 || (en_curso && super::colecciones::es_tomo(e) && total_manual(e).is_some()))
            .then(|| texto_manual(e))
            .flatten()
            .map(|texto| Franja { texto, fraccion: fraccion_manual(e) })
    };
    let manual = || if vacio { Some(Franja { texto: format!("0 / 0 {unidad}"), fraccion: Some(0.0) }) } else { manual_real() };
    match e.tipo {
        TipoBiblioteca::Juego => {
            if !en_curso {
                return None;
            }
            // En curso siempre hay franja: sin logros guardados, 0 / 0.
            let (hechos, total) = logros.filter(|(_, t)| *t > 0).unwrap_or((0, 0));
            let fraccion = if total > 0 { (hechos as f64 / total as f64).clamp(0.0, 1.0) } else { 0.0 };
            Some(Franja { texto: format!("{hechos} / {total} logros"), fraccion: Some(fraccion) })
        }
        TipoBiblioteca::PeliSerie => match manual() {
            Some(f) => Some(f),
            // Una serie en curso siempre lleva su franja, aunque sea 0 / 0.
            None if en_curso && admite_manual(e) => Some(Franja { texto: "0 / 0 episodios".into(), fraccion: Some(0.0) }),
            None => None,
        },
        TipoBiblioteca::Libro => match e.lectura().filter(|_| en_curso) {
            Some(l) => Some(Franja { texto: texto_lectura(e, l), fraccion: Some(l.progreso()) }),
            None => match manual() {
                Some(f) => Some(f),
                None if en_curso => {
                    let total = paginas_libro(e.ficha.pages.as_deref(), None, false).unwrap_or(0);
                    Some(Franja { texto: format!("0 / {total} páginas"), fraccion: Some(0.0) })
                }
                None => None,
            },
        },
    }
}

fn texto_lectura(e: &ElementoBiblioteca, l: Lectura<'_>) -> String {
    let pagina = l.pagina().trim();
    if pagina.is_empty() {
        let total = paginas_libro(e.ficha.pages.as_deref(), Some(l), false).unwrap_or(0);
        return format!("0 / {total} {}", nombre_unidad(unidad_efectiva(l), true));
    }
    match paginas_libro(e.ficha.pages.as_deref(), Some(l), false) {
        Some(total) => format!("{pagina} / {total} {}", nombre_unidad(unidad_efectiva(l), true)),
        None => format!("{} {pagina}", etiqueta_pagina(l)),
    }
}

/// Veces vista: `rewatchCount` o la marca antigua `[rewatch:xN]` de la nota.
pub fn veces_vista(e: &ElementoBiblioteca) -> i64 {
    let nota = e.ficha.note.as_deref().unwrap_or("").to_lowercase();
    let antigua = nota.find("[rewatch:x").and_then(|i| {
        let resto = &nota[i + 10..];
        let cifras: String = resto.chars().take_while(char::is_ascii_digit).collect();
        (resto[cifras.len()..].starts_with(']')).then(|| cifras.parse().ok()).flatten()
    });
    e.veces.unwrap_or(1).max(antigua.unwrap_or(1))
}

/// Chapas de colección de una ficha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chapas {
    pub saga: String,
    /// «#3», solo si la saga numera sus entregas.
    pub entrega: Option<String>,
    pub universo: Option<String>,
}

fn clave(valor: Option<&str>) -> String {
    valor.unwrap_or("").trim().to_lowercase()
}

/// Título del manga sin el número que se muestra en su propia etiqueta.
pub fn titulo_tomo(e: &ElementoBiblioteca) -> &str {
    let sufijo = format!(" {}", e.numero_saga.unwrap_or_default());
    e.titulo.strip_suffix(&sufijo).unwrap_or(&e.titulo)
}

/// `_libraryCollectionLabels`: saga (o universo si no hay), entrega y universo.
pub fn chapas<'a>(e: &ElementoBiblioteca, todos: impl IntoIterator<Item = &'a ElementoBiblioteca>) -> Option<Chapas> {
    let titulo = clave(Some(&e.titulo));
    let tomo = super::colecciones::es_tomo(e);
    let clave_tomo = |nombre: &str| crate::busqueda::normalizar(nombre.trim_matches(|c: char| !c.is_alphanumeric()));
    let titulo_tomo = tomo.then(|| clave_tomo(titulo_tomo(e)));
    let limpio = |v: Option<&str>| {
        v.map(str::trim)
            .filter(|v| {
                !v.is_empty()
                    && clave(Some(v)) != titulo
                    && titulo_tomo.as_ref().is_none_or(|t| {
                        let nombre = clave_tomo(v);
                        nombre.strip_prefix("saga ").unwrap_or(&nombre) != t.as_str()
                    })
            })
            .map(str::to_owned)
    };
    let universo = e.universo.as_deref().map(str::trim).filter(|u| !u.is_empty());
    let Some(nombre) = limpio(e.saga.as_deref()) else {
        return limpio(universo).map(|saga| Chapas { saga, entrega: None, universo: None });
    };
    let clave_saga = clave(Some(&nombre));
    let mut numeros: Vec<i64> =
        todos.into_iter().filter(|c| c.tipo == e.tipo && clave(c.saga.as_deref()) == clave_saga).filter_map(|c| c.numero_saga).collect();
    numeros.sort_unstable();
    numeros.dedup();
    let entrega = e.numero_saga.filter(|_| !tomo && (numeros.len() >= 2 || e.ver_numero_saga)).map(|n| format!("#{n}"));
    let saga = if nombre.to_lowercase().starts_with("saga ") { nombre[5..].trim().to_owned() } else { nombre };
    let universo = universo.filter(|u| clave(Some(u)) != clave(Some(&saga))).map(str::to_owned);
    Some(Chapas { saga, entrega, universo })
}

/// Última actividad (`recentActivityAt`): la anotada, la finalización o la
/// creación; si la finalización era de medianoche (fichas antiguas) y se
/// cambió ese día, el cambio; y si se está leyendo, la última lectura si es
/// posterior.
pub fn momento_reciente(e: &ElementoBiblioteca) -> Option<FechaHora> {
    let mut actividad = e.actividad.clone().or_else(|| e.completado.clone()).or_else(|| e.creado.clone());
    if let (None, Some(fin), Some(cambio)) = (&e.actividad, &e.completado, &e.actualizado) {
        let fin = fin.en_local();
        if fin.time() == chrono::NaiveTime::MIN && cambio.en_local().date() == fin.date() {
            actividad = Some(cambio.clone());
        }
    }
    let lectura = e.lectura().filter(|_| e.estado == EstadoBiblioteca::EnCurso).and_then(|l| chrono::DateTime::from_timestamp(l.observada(), 0));
    match (lectura, &actividad) {
        (Some(l), Some(a)) if l <= a.instante() => actividad,
        (Some(l), _) => Some(FechaHora::local(l.with_timezone(&chrono::Local).naive_local())),
        (None, _) => actividad,
    }
}

/// `momento_reciente` en milisegundos, para ordenar.
pub fn actividad_reciente(e: &ElementoBiblioteca) -> i64 {
    momento_reciente(e).map_or(0, |f| f.instante().timestamp_millis())
}

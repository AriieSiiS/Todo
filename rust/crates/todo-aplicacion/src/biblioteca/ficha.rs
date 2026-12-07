//! Filas de la ficha de una obra (`_detailFields`).

use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoPublicacion, TipoBiblioteca, TipoMedio};

use super::{progreso, textos};

/// Etiqueta y valor de una fila.
pub type Campo = (&'static str, String);

fn texto(valor: Option<&str>) -> Option<String> {
    valor.filter(|v| !v.is_empty()).map(str::to_owned)
}

/// Filas de cualquier tipo: estado, colección, progreso, fecha, año…
fn comunes(e: &ElementoBiblioteca) -> Vec<Campo> {
    let f = &e.ficha;
    let mut lista: Vec<Campo> = vec![("Estado", textos::estado_singular(Some(e.estado)).to_owned())];
    lista.extend(texto(e.universo.as_deref()).map(|u| ("Universo", u)));
    lista.extend(texto(e.saga.as_deref()).map(|s| ("Saga / colección", s)));
    let entrega = if super::colecciones::es_tomo(e) { "Tomo" } else { "Número de entrega" };
    lista.extend(e.numero_saga.map(|n| (entrega, format!("#{n}"))));
    lista.extend(e.veces.filter(|v| *v > 1).map(|v| ("Rewatch", format!("x{v}"))));
    // Siempre en series y mangas, para que la ficha no cambie de tamaño.
    if progreso::admite_manual(e) {
        let etiqueta = if e.tipo == TipoBiblioteca::Libro { "Capítulos" } else { "Progreso" };
        lista.push((etiqueta, progreso::texto_manual(e).unwrap_or_else(|| "Sin empezar".into())));
    }
    lista.extend(e.completado.as_ref().map(|c| ("Fecha completado", textos::fecha(c))));
    lista.extend(f.anio_salida.map(|a| ("Año", a.to_string())));
    if e.tipo != TipoBiblioteca::Juego {
        lista.extend(texto(f.format.as_deref()).map(|v| ("Formato", v)));
    }
    lista.extend(texto(f.genre.as_deref()).map(|v| ("Género", v)));
    lista.extend(texto(f.note.as_deref()).map(|v| ("Notas", v)));
    lista
}

/// Valoración como la escribe Dart (`4.0`, `3.5`).
fn valoracion(e: &ElementoBiblioteca) -> Option<Campo> {
    e.valoracion.map(|v| ("Valoración", if v.fract() == 0.0 { format!("{v:.1}") } else { v.to_string() }))
}

/// Progreso, tipo, publicación, tomos y páginas de un libro.
fn de_libro(e: &ElementoBiblioteca) -> Vec<Campo> {
    let f = &e.ficha;
    let mut lista = Vec::new();
    if !super::colecciones::es_tomo(e) || e.lectura().is_some() {
        lista.push(("Progreso", progreso_libro(e)));
    }
    lista.extend(texto(f.creador.as_deref()).map(|v| ("Tipo", v)));
    if f.creador.as_deref() == Some("Manga") {
        let publicacion = e.publicacion.map(|p| if p == EstadoPublicacion::EnEmision { "En publicación" } else { "Finalizado" });
        lista.extend(publicacion.map(|p| ("Publicación", p.to_owned())));
    }
    if !e.tomos_leidos.is_empty() {
        lista.push(("Tomos leídos", tomos(&e.tomos_leidos)));
    }
    lista.extend(e.tomo_actual.map(|t| ("Leyendo", format!("Tomo {t}"))));
    lista.extend(texto(f.pages.as_deref()).map(|v| ("Páginas / volúmenes", v)));
    lista
}

/// Todas las filas; `horas` son las de Steam («12,5 h»), si las hay.
pub fn campos(e: &ElementoBiblioteca, horas: Option<String>) -> Vec<Campo> {
    let f = &e.ficha;
    let mut lista = Vec::new();
    match e.tipo {
        TipoBiblioteca::Juego => {
            lista.extend(texto(f.platform.as_deref()).map(|v| ("Plataforma", v)));
            lista.extend(comunes(e));
            lista.extend(texto(f.developer.as_deref()).map(|v| ("Desarrollador", v)));
            lista.extend(horas.or_else(|| texto(f.duration.as_deref())).map(|v| ("Horas jugadas", v)));
        }
        TipoBiblioteca::Libro => {
            lista.extend(texto(f.author.as_deref()).map(|v| ("Autor", v)));
            lista.extend(comunes(e));
            lista.extend(de_libro(e));
        }
        TipoBiblioteca::PeliSerie => {
            let serie = f.medio == Some(TipoMedio::Serie);
            lista.push(("Tipo", if serie { "Serie" } else { "Película" }.to_owned()));
            lista.extend(comunes(e));
            if serie {
                lista.extend(e.temporadas.map(|t| ("Temporadas disponibles", t.to_string())));
                if e.nueva_temporada {
                    lista.push(("Próxima temporada", "Confirmada".into()));
                }
            }
            lista.extend(texto(f.creador.as_deref()).map(|v| ("Director / creador", v)));
            lista.extend(texto(f.duration.as_deref()).map(|v| ("Duración", v)));
            lista.extend(texto(f.country.as_deref()).map(|v| ("País de origen", v)));
        }
    }
    lista.extend(valoracion(e));
    lista
}

/// «Página 120 de 320 · 37 %» (`_bookProgressLabel`).
pub fn progreso_libro(e: &ElementoBiblioteca) -> String {
    if e.estado == EstadoBiblioteca::Completado {
        return "100 %".into();
    }
    let lectura = e.lectura();
    let Some(total) = progreso::paginas_libro(e.ficha.pages.as_deref(), lectura, false) else {
        return "Indica el total de páginas en Editar".into();
    };
    let pagina = lectura.map(|l| l.pagina()).filter(|p| !p.is_empty()).unwrap_or("0");
    let etiqueta = lectura.map_or("Página", progreso::etiqueta_pagina);
    format!("{etiqueta} {pagina} de {total} · {} %", porcentaje_leido(e))
}

/// `readingPercent`: completado es 100.
pub fn porcentaje_leido(e: &ElementoBiblioteca) -> i64 {
    if e.estado == EstadoBiblioteca::Completado {
        100
    } else {
        e.lectura().map_or(0, |l| l.porcentaje())
    }
}

/// Tomos como «1–3, 5»: los consecutivos se agrupan (`_textoTomos`).
pub fn tomos(lista: &[i64]) -> String {
    let mut orden = lista.to_vec();
    orden.sort_unstable();
    let mut partes: Vec<String> = Vec::new();
    let mut i = 0;
    while i < orden.len() {
        let inicio = orden[i];
        let mut fin = inicio;
        while i + 1 < orden.len() && orden[i + 1] == fin + 1 {
            i += 1;
            fin = orden[i];
        }
        partes.push(if fin > inicio { format!("{inicio}–{fin}") } else { inicio.to_string() });
        i += 1;
    }
    partes.join(", ")
}

/// Horas de Steam como «12,5 h».
pub fn horas(minutos: f64) -> String {
    format!("{:.1} h", minutos / 60.0).replace('.', ",")
}

/// Goodreads, Letterboxd o Steam (`nombreFichaExterna`).
pub fn nombre_ficha_externa(tipo: TipoBiblioteca) -> &'static str {
    match tipo {
        TipoBiblioteca::Libro => "Goodreads",
        TipoBiblioteca::PeliSerie => "Letterboxd",
        TipoBiblioteca::Juego => "Steam",
    }
}

/// Enlace web válido (`normalizarEnlaceExterno`): sin esquema se le pone
/// `https://`; solo http(s) y con un punto en el servidor.
pub fn enlace_externo(valor: Option<&str>) -> Option<String> {
    let texto = valor?.trim();
    if texto.is_empty() {
        return None;
    }
    let completo = if texto.contains("://") { texto.to_owned() } else { format!("https://{texto}") };
    let (esquema, resto) = completo.split_once("://")?;
    let servidor = resto.split(['/', '?', '#']).next().unwrap_or("");
    let valido = matches!(esquema.to_lowercase().as_str(), "http" | "https") && servidor.contains('.') && !servidor.contains(' ');
    valido.then_some(completo)
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn tomos_agrupados() {
        assert_eq!(super::tomos(&[5, 1, 2, 3, 7, 8]), "1–3, 5, 7–8");
        assert_eq!(super::tomos(&[4]), "4");
    }

    #[test]
    fn enlaces() {
        assert_eq!(super::enlace_externo(Some(" goodreads.com/book/1 ")).as_deref(), Some("https://goodreads.com/book/1"));
        assert_eq!(super::enlace_externo(Some("ftp://x.com")), None);
        assert_eq!(super::enlace_externo(Some("localhost")), None);
    }

    #[test]
    fn horas_con_coma() {
        assert_eq!(super::horas(750.0), "12,5 h");
    }
}

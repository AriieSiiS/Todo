//! Cifras y frases de cada tipo (`_chipsDestacado`, `_datosResumen`,
//! `_curiosidades`, `_perfil` y `_momento`).

use todo_dominio::enumerados::TipoBiblioteca;

use super::general::ResumenGeneral;
use super::juegos::ResumenJuegos;
use super::libros::ResumenLibros;
use super::obras::{Comun, Obra};
use super::pantalla::ResumenPantalla;
use super::textos::{comunes, decimal, duracion_larga, es_serie, fecha_larga, miles, Icono, Rotulos};
use super::Resumen;

mod curiosidades;
mod rasgos;

use curiosidades::{curiosidades_general, curiosidades_juegos, curiosidades_libros, curiosidades_libros_final, curiosidades_pantalla};
pub use rasgos::{momento, momento_de, perfil, rotulos};

/// Una curiosidad: valor grande, explicación e icono.
pub type Curiosidad = (String, String, Icono);

fn plural<'t>(n: usize, uno: &'t str, varios: &'t str) -> &'t str {
    if n == 1 {
        uno
    } else {
        varios
    }
}

fn titulos(obras: &[Obra<'_>], cuantos: usize) -> String {
    obras.iter().take(cuantos).map(|o| format!("«{}»", o.titulo)).collect::<Vec<_>>().join(", ")
}

impl Resumen<'_> {
    /// Etiquetas de la obra destacada.
    pub fn chips(&self, o: Obra<'_>) -> Vec<String> {
        match self {
            Resumen::Libros(l) => chips_libro(l, o),
            Resumen::Pantalla(p) => chips_pantalla(p, o),
            Resumen::Juegos(j) => chips_juego(j, o),
            Resumen::General(g) => {
                let (tipo, propios) = match o.tipo {
                    TipoBiblioteca::Libro => ("Libro", chips_libro(&g.libros, o)),
                    TipoBiblioteca::PeliSerie => (if es_serie(o) { "Serie" } else { "Película" }, chips_pantalla(&g.pantalla, o)),
                    TipoBiblioteca::Juego => ("Videojuego", chips_juego(&g.juegos, o)),
                };
                std::iter::once(tipo.to_owned()).chain(propios.into_iter().filter(|c| c != "Serie" && c != "Película").take(2)).collect()
            }
        }
    }

    /// Cifras de la última diapositiva.
    pub fn datos_resumen(&self) -> Vec<(String, String)> {
        let c = self.comun();
        let comunes = comunes(c, self.rotulos());
        match self {
            Resumen::Libros(l) => datos_libros(l, comunes),
            Resumen::Pantalla(p) => datos_pantalla(p, comunes),
            Resumen::Juegos(j) => datos_juegos(j, comunes),
            Resumen::General(g) => datos_general(g, comunes),
        }
    }

    pub fn curiosidades(&self) -> Vec<Curiosidad> {
        let c = self.comun();
        let r = self.rotulos();
        let anadidos = c
            .dia_mas_anadidos
            .filter(|_| c.anadidos_dia_record >= 3)
            .map(|d| (format!("{} {}", c.anadidos_dia_record, r.varios), format!("añadiste de golpe el {}.", fecha_larga(d, false)), Icono::Anadir));
        let maraton = c.dia_mas_terminados.filter(|_| c.terminados_dia_record.len() >= 2).map(|d| {
            (
                format!("{} en un día", c.terminados_dia_record.len()),
                format!("el {} terminaste {}.", fecha_larga(d, false), titulos(&c.terminados_dia_record, 3)),
                Icono::Fuego,
            )
        });
        let mut lista = match self {
            Resumen::Libros(l) => curiosidades_libros(l),
            Resumen::Pantalla(p) => maraton.into_iter().chain(curiosidades_pantalla(p)).collect(),
            Resumen::Juegos(j) => curiosidades_juegos(j, maraton),
            Resumen::General(g) => maraton.into_iter().chain(anadidos.clone()).chain(curiosidades_general(g)).collect(),
        };
        if !matches!(self, Resumen::General(_)) {
            lista.extend(anadidos);
        }
        if let Resumen::Libros(l) = self {
            lista.extend(curiosidades_libros_final(l));
        }
        lista
    }
}

fn chips_libro(l: &ResumenLibros<'_>, o: Obra<'_>) -> Vec<String> {
    let segundos = l.segundos_de(o);
    let citas = l.citas.iter().filter(|c| c.libro.id == o.id).count();
    let paginas = l.paginas_por_libro.iter().find(|(e, _)| e.id == o.id).map(|(_, n)| *n);
    let mut lista = Vec::new();
    if segundos > 0 {
        lista.push(duracion_larga(segundos));
    }
    if let Some(n) = paginas {
        lista.push(format!("{} págs.", miles(n)));
    }
    if citas > 0 {
        lista.push(format!("{citas} {}", plural(citas, "cita", "citas")));
    }
    lista
}

fn chips_pantalla(p: &ResumenPantalla<'_>, o: Obra<'_>) -> Vec<String> {
    let mut lista = vec![if es_serie(o) { "Serie" } else { "Película" }.to_owned()];
    if let Some(m) = p.minutos.get(o.id.as_str()) {
        lista.push(format!("{}{}", if m.estimado { "≈ " } else { "" }, duracion_larga(m.minutos * 60)));
    }
    if let Some(c) = o.ficha.creador.as_deref().filter(|c| !c.is_empty()) {
        lista.push(c.to_owned());
    }
    lista
}

fn chips_juego(j: &ResumenJuegos<'_>, o: Obra<'_>) -> Vec<String> {
    let logros = j.logros_de(o);
    let mut lista = Vec::new();
    if logros > 0 {
        lista.push(format!("{logros} logros este año"));
    }
    if let Some(m) = j.minutos_de(o).filter(|m| *m > 0.0) {
        lista.push(format!("{} h en Steam", (m / 60.0).round() as i64));
    }
    if let Some(d) = o.ficha.developer.as_deref().filter(|d| !d.is_empty()) {
        lista.push(d.split(',').next().unwrap_or(d).to_owned());
    }
    lista
}

fn par(valor: impl ToString, texto: &str) -> (String, String) {
    (valor.to_string(), texto.to_owned())
}

fn datos_libros(l: &ResumenLibros<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let c = &l.comun;
    let mut d = Vec::new();
    lecturas(&mut d, l);
    if l.capitulos > 0 {
        d.push(par(l.capitulos, "capítulos registrados"));
    }
    if l.paginas > 0 {
        d.push(par(miles(l.paginas), "páginas"));
    }
    if l.hay_kindle() {
        d.push(par(format!("{} h", (l.segundos as f64 / 3600.0).round() as i64), "en el Kindle"));
    }
    if l.racha.dias > 1 {
        d.push(par(l.racha.dias, "días de racha"));
    }
    if let Some(nota) = c.nota_media {
        d.push(par(format!("{} ★", decimal(nota, 1)), "nota media"));
    }
    if !l.citas.is_empty() {
        d.push(par(l.citas.len(), plural(l.citas.len(), "cita", "citas")));
    }
    let saltar = usize::from(c.nota_media.is_some());
    d.extend(comunes.into_iter().skip(saltar));
    d
}

fn datos_pantalla(p: &ResumenPantalla<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut d = Vec::new();
    if !p.peliculas.is_empty() {
        d.push(par(p.peliculas.len(), "películas"));
    }
    if !p.series.is_empty() {
        d.push(par(p.series.len(), plural(p.series.len(), "temporada", "temporadas")));
    }
    if p.minutos_totales() > 0 {
        let horas = (p.minutos_totales() as f64 / 60.0).round() as i64;
        d.push(par(format!("{}{horas} h", if p.hay_estimaciones { "≈" } else { "" }), "frente a la pantalla"));
    }
    if p.episodios > 0 {
        d.push(par(p.episodios, "episodios registrados"));
    }
    if !p.paises.is_empty() {
        d.push(par(p.paises.len(), plural(p.paises.len(), "país", "países")));
    }
    d.extend(comunes);
    d
}

fn datos_juegos(j: &ResumenJuegos<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut d = Vec::new();
    if !j.comun.terminados.is_empty() {
        d.push(par(j.comun.terminados.len(), "completados"));
    }
    if j.hay_logros() {
        d.push(par(miles(j.logros.len() as i64), "logros"));
    }
    if !j.completados.is_empty() {
        d.push(par(j.completados.len(), "al 100 %"));
    }
    if j.racha.dias > 1 {
        d.push(par(j.racha.dias, "días de racha"));
    }
    if !j.por_horas.is_empty() {
        d.push(par(format!("{} h", (j.minutos_jugados() / 60.0).round() as i64), "en Steam"));
    }
    d.extend(comunes);
    d
}

fn datos_general(g: &ResumenGeneral<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut d = vec![par(g.comun.terminados.len(), "obras")];
    lecturas(&mut d, &g.libros);
    for (tipo, texto) in [(TipoBiblioteca::PeliSerie, "series y pelis"), (TipoBiblioteca::Juego, "juegos")] {
        if g.cuantos(tipo) > 0 {
            d.push(par(g.cuantos(tipo), texto));
        }
    }
    if g.minutos_historias() > 0 {
        d.push(par(format!("{} h", (g.minutos_historias() as f64 / 60.0).round() as i64), "de historias"));
    }
    if g.juegos.hay_logros() {
        d.push(par(miles(g.juegos.logros.len() as i64), "logros"));
    }
    d.extend(comunes);
    d
}

fn lecturas(datos: &mut Vec<(String, String)>, l: &ResumenLibros<'_>) {
    for (n, singular, plural_) in [(l.libros_terminados(), "libro", "libros"), (l.tomos, "tomo de manga", "tomos de manga"), (l.mangas, "manga", "mangas")] {
        if n > 0 {
            datos.push(par(n, plural(n, singular, plural_)));
        }
    }
}

//! Textos de las diapositivas (`wrapped_diapositivas.dart` y
//! `wrapped_piezas.dart`): rótulos de cada tipo, cifras del resumen,
//! curiosidades, perfil y formatos de número y fecha.

use chrono::{Datelike, NaiveDate};
use todo_dominio::enumerados::{TipoBiblioteca, TipoMedio};

use super::juegos::ResumenJuegos;
use super::libros::ResumenLibros;
use super::obras::{Comun, Obra};
use super::Resumen;

/// «1.234».
pub fn miles(n: i64) -> String {
    let cifras = n.unsigned_abs().to_string();
    let mut salida = String::new();
    for (i, c) in cifras.chars().enumerate() {
        if i > 0 && (cifras.len() - i).is_multiple_of(3) {
            salida.push('.');
        }
        salida.push(c);
    }
    if n < 0 {
        format!("-{salida}")
    } else {
        salida
    }
}

/// «45 min», «3 h» o «3 h 20 min».
pub fn duracion_larga(segundos: i64) -> String {
    let minutos = (segundos as f64 / 60.0).round() as i64;
    if minutos < 60 {
        return format!("{minutos} min");
    }
    match (minutos / 60, minutos % 60) {
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// «4» o «4,3» (sin decimales si está a menos de 0,05 de un entero).
pub fn decimal(valor: f64, digitos: usize) -> String {
    let redondo = valor.round();
    if (valor - redondo).abs() < 0.05 {
        return format!("{}", redondo as i64);
    }
    format!("{valor:.digitos$}").replace('.', ",")
}

const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const DIAS: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];

pub fn nombre_mes(indice: usize) -> &'static str {
    MESES[indice % 12]
}

pub fn nombre_dia(indice: usize) -> &'static str {
    DIAS[indice % 7]
}

/// «3 de marzo» o, con el día, «martes 3 de marzo».
pub fn fecha_larga(d: NaiveDate, con_dia: bool) -> String {
    let dia = if con_dia { format!("{} ", DIAS[d.weekday().num_days_from_monday() as usize]) } else { String::new() };
    format!("{dia}{} de {}", d.day(), MESES[d.month0() as usize])
}

pub fn capitalizar(s: &str) -> String {
    let mut letras = s.chars();
    letras.next().map_or_else(String::new, |p| p.to_uppercase().chain(letras).collect())
}

/// Palabras que cambian según el tipo de Wrapped.
#[derive(Clone, Copy, Debug)]
pub struct Rotulos {
    pub seccion: &'static str,
    pub uno: &'static str,
    pub varios: &'static str,
    pub terminaste: &'static str,
    pub titulo_inicio: &'static str,
    pub creador: &'static str,
    pub destacado: &'static str,
    pub espera_uno: &'static str,
    pub esperan_varios: &'static str,
    pub en_resumen: &'static str,
    pub sin_datos: &'static str,
    pub firma: &'static str,
    pub firmas: &'static str,
    pub nueva: &'static str,
    pub nuevas: &'static str,
    pub avance: &'static str,
}

const LIBROS: Rotulos = Rotulos {
    seccion: "Libros",
    uno: "lectura",
    varios: "lecturas",
    terminaste: "Este año terminaste",
    titulo_inicio: "Tu año en libros",
    creador: "La pluma de tu año",
    destacado: "Y tu lectura del año es…",
    espera_uno: "lectura te espera en la estantería",
    esperan_varios: "lecturas te esperan en la estantería",
    en_resumen: "en libros",
    sin_datos: "Este año aún no hay lecturas terminadas ni lectura en el Kindle.",
    firma: "firma",
    firmas: "firmas",
    nueva: "nueva",
    nuevas: "nuevas",
    avance: "leído",
};

const PANTALLA: Rotulos = Rotulos {
    seccion: "Series y pelis",
    uno: "título",
    varios: "títulos",
    terminaste: "Este año viste",
    titulo_inicio: "Tu año en series y películas",
    creador: "Detrás de la cámara",
    destacado: "Y lo mejor que viste fue…",
    espera_uno: "título te espera en tu lista",
    esperan_varios: "títulos te esperan en tu lista",
    en_resumen: "en pantalla",
    sin_datos: "Este año aún no hay series ni películas terminadas.",
    avance: "visto",
    ..LIBROS
};

const JUEGOS: Rotulos = Rotulos {
    seccion: "Videojuegos",
    uno: "juego",
    varios: "juegos",
    terminaste: "Este año completaste",
    titulo_inicio: "Tu año jugando",
    creador: "El estudio de tu año",
    destacado: "Y tu juego del año es…",
    espera_uno: "juego te espera en la biblioteca",
    esperan_varios: "juegos te esperan en la biblioteca",
    en_resumen: "jugando",
    sin_datos: "Este año aún no hay juegos completados ni logros.",
    firma: "estudio",
    firmas: "estudios",
    nueva: "nuevo",
    nuevas: "nuevos",
    avance: "completado",
};

const GENERAL: Rotulos = Rotulos {
    seccion: "Biblioteca",
    uno: "obra",
    varios: "obras",
    terminaste: "Este año terminaste",
    titulo_inicio: "Tu año en Biblioteca",
    creador: "El nombre de tu año",
    destacado: "Y lo mejor de tu año fue…",
    espera_uno: "obra te espera en Biblioteca",
    esperan_varios: "obras te esperan en Biblioteca",
    en_resumen: "en Biblioteca",
    sin_datos: "Este año aún no hay nada terminado en Biblioteca.",
    ..LIBROS
};

/// Iconos que la interfaz traduce a su fuente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icono {
    Libros,
    Pelicula,
    Mando,
    Biblioteca,
    Capas,
    Rayo,
    Anadir,
    Cita,
    Marcador,
    Fuego,
    Estreno,
    Cine,
    Repetir,
    Trofeo,
    Medalla,
    Calendario,
    Mundo,
    Amanecer,
    Sol,
    Atardecer,
    Luna,
}

impl<'a> Resumen<'a> {
    pub fn rotulos(&self) -> &'static Rotulos {
        match self {
            Resumen::Libros(_) => &LIBROS,
            Resumen::Pantalla(_) => &PANTALLA,
            Resumen::Juegos(_) => &JUEGOS,
            Resumen::General(_) => &GENERAL,
        }
    }

    pub fn icono(&self) -> Icono {
        match self {
            Resumen::Libros(_) => Icono::Libros,
            Resumen::Pantalla(_) => Icono::Pelicula,
            Resumen::Juegos(_) => Icono::Mando,
            Resumen::General(_) => Icono::Biblioteca,
        }
    }

    /// Obras para portadas y mosaicos: las terminadas (de la última a la
    /// primera) y, según el tipo, las que tuvieron Kindle o logros.
    pub fn destacables(&self) -> Vec<Obra<'a>> {
        match self {
            Resumen::Libros(l) => destacables_libros(l),
            Resumen::Juegos(j) => destacables_juegos(j),
            Resumen::Pantalla(p) => sin_repetir(p.comun.terminados.iter().rev().copied().collect()),
            Resumen::General(g) => {
                let pantalla = g.pantalla.comun.terminados.iter().rev().copied().collect();
                sin_repetir(intercalar(&[destacables_libros(&g.libros), sin_repetir(pantalla), destacables_juegos(&g.juegos)]))
            }
        }
    }

    /// Peso de un mes para desempatar el «mes del año».
    pub fn peso_mes(&self, mes: usize) -> f64 {
        match self {
            Resumen::Libros(l) => l.segundos_por_mes[mes] as f64,
            Resumen::Juegos(j) => j.logros_por_mes[mes] as f64,
            Resumen::General(g) => g.libros.segundos_por_mes[mes] as f64 / 60.0 + g.juegos.logros_por_mes[mes] as f64 * 10.0,
            Resumen::Pantalla(_) => 0.0,
        }
    }

    pub fn detalle_mes(&self, mes: usize, n: usize) -> String {
        let plural = |uno: &str, varios: &str| format!("{n} {}", if n == 1 { uno } else { varios });
        let base = match self {
            Resumen::Pantalla(_) => plural("título visto", "títulos vistos"),
            Resumen::Juegos(_) => plural("juego completado", "juegos completados"),
            Resumen::General(_) => plural("obra terminada", "obras terminadas"),
            Resumen::Libros(_) => plural("lectura terminada", "lecturas terminadas"),
        };
        let extra = match self {
            Resumen::Libros(l) if l.segundos_por_mes[mes] > 0 => format!(" y {} en el Kindle", duracion_larga(l.segundos_por_mes[mes])),
            Resumen::Juegos(j) if j.logros_por_mes[mes] > 0 => format!(" y {} logros", j.logros_por_mes[mes]),
            _ => String::new(),
        };
        format!("{base}{extra}.")
    }
}

fn destacables_libros<'a>(l: &ResumenLibros<'a>) -> Vec<Obra<'a>> {
    sin_repetir(l.comun.terminados.iter().rev().copied().chain(l.por_tiempo.iter().map(|e| e.libro)).collect())
}

fn destacables_juegos<'a>(j: &ResumenJuegos<'a>) -> Vec<Obra<'a>> {
    sin_repetir(j.comun.terminados.iter().rev().copied().chain(j.por_logros.iter().map(|e| e.juego)).collect())
}

fn sin_repetir(lista: Vec<Obra<'_>>) -> Vec<Obra<'_>> {
    let mut vistos = std::collections::HashSet::new();
    lista.into_iter().filter(|o| vistos.insert(o.id.as_str())).collect()
}

fn intercalar<'a>(listas: &[Vec<Obra<'a>>]) -> Vec<Obra<'a>> {
    let maximo = listas.iter().map(Vec::len).max().unwrap_or(0);
    (0..maximo).flat_map(|i| listas.iter().filter_map(move |l| l.get(i).copied())).collect()
}

/// Avance de una obra a medias, si se conoce.
pub fn porcentaje(o: Obra<'_>) -> Option<i64> {
    match o.tipo {
        TipoBiblioteca::Libro => o.lectura().map(|l| l.porcentaje()),
        TipoBiblioteca::PeliSerie => {
            let total = o.progreso_total.unwrap_or(0);
            (total > 0).then(|| ((o.progreso_actual.unwrap_or(0) as f64 / total as f64 * 100.0).round() as i64).clamp(0, 100))
        }
        TipoBiblioteca::Juego => None,
    }
}

pub fn es_serie(o: Obra<'_>) -> bool {
    o.ficha.medio == Some(TipoMedio::Serie)
}

/// Cuántas obras de la lista terminaron, en singular o plural.
pub fn cuantas(n: usize, r: &Rotulos) -> String {
    format!("{n} {}", if n == 1 { r.uno } else { r.varios })
}

/// Datos comunes del resumen (`_datosResumen`, parte común).
pub fn comunes(c: &Comun<'_>, r: &Rotulos) -> Vec<(String, String)> {
    let mut lista = Vec::new();
    if let Some(nota) = c.nota_media {
        lista.push((format!("{} ★", decimal(nota, 1)), "nota media".to_owned()));
    }
    if !c.sagas.is_empty() {
        lista.push((c.sagas.len().to_string(), if c.sagas.len() == 1 { "saga" } else { "sagas" }.to_owned()));
    }
    if !c.creadores.is_empty() {
        lista.push((c.creadores.len().to_string(), r.firmas.to_owned()));
    }
    lista
}

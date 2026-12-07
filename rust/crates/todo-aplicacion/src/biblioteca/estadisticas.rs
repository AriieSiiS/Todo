//! Estadísticas de lectura de KOReader (`ReadingStatisticsSummary`,
//! `BookStatisticsPanel` y sus gráficas).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Timelike};
use serde_json::Value;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;

mod calor;
mod libro;

pub use calor::{tono, Calor, MedidasCalor};
pub use libro::Estadisticas;

/// Una hora de lectura (`ReadingPeriod`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Periodo {
    pub inicio: i64,
    pub segundos: i64,
    pub paginas: i64,
}

impl Periodo {
    fn de(v: &Value) -> Option<Self> {
        let n = |clave: &str| v.get(clave).and_then(Value::as_i64).filter(|n| *n >= 0);
        Some(Self { inicio: n("start")?, segundos: n("seconds")?, paginas: n("pages")? })
    }

    pub fn local(&self) -> DateTime<Local> {
        DateTime::from_timestamp(self.inicio, 0).unwrap_or_default().with_timezone(&Local)
    }
}

/// Las horas de un documento (`BookReadingStatistics`).
#[derive(Clone, Debug, Default)]
pub struct Fuente {
    pub unidad: &'static str,
    pub periodos: Vec<Periodo>,
}

fn unidad(v: Option<&str>) -> &'static str {
    match v {
        Some("screen") => "screen",
        Some("page") => "page",
        Some("estimated_page") => "estimated_page",
        _ => "unknown",
    }
}

/// Las estadísticas guardadas en la lectura del libro, con su clave y
/// cuándo se leyeron (`observedAt`).
pub fn fuentes_con_clave(e: &ElementoBiblioteca) -> Vec<(String, i64, Fuente)> {
    let Some(mapa) = e.lectura().and_then(|l| l.0.get("statistics")).and_then(Value::as_object) else { return Vec::new() };
    mapa.iter()
        .map(|(clave, f)| {
            let fuente = Fuente {
                unidad: unidad(f.get("pageUnit").and_then(Value::as_str)),
                periodos: f.get("periods").and_then(Value::as_array).map(|l| l.iter().filter_map(Periodo::de).collect()).unwrap_or_default(),
            };
            (clave.clone(), f.get("observedAt").and_then(Value::as_i64).unwrap_or(0), fuente)
        })
        .collect()
}

/// Las estadísticas guardadas en la lectura del libro.
pub fn fuentes(e: &ElementoBiblioteca) -> Vec<Fuente> {
    fuentes_con_clave(e).into_iter().map(|(_, _, f)| f).collect()
}

/// Cada fuente una sola vez, la del libro que la vio por última vez
/// (`latestReadingSources`), en el orden en que aparecen.
pub fn recientes<'a>(libros: &[&'a ElementoBiblioteca]) -> Vec<(&'a ElementoBiblioteca, Fuente)> {
    let mut lista: Vec<(String, i64, &ElementoBiblioteca, Fuente)> = Vec::new();
    for &libro in libros {
        for (clave, visto, fuente) in fuentes_con_clave(libro) {
            match lista.iter_mut().find(|(c, ..)| *c == clave) {
                Some(hueco) if visto >= hueco.1 => *hueco = (clave, visto, libro, fuente),
                Some(_) => {}
                None => lista.push((clave, visto, libro, fuente)),
            }
        }
    }
    lista.into_iter().map(|(_, _, libro, fuente)| (libro, fuente)).collect()
}

/// Si la fuente tiene mapa de páginas (`readingStatisticsHasPageMap`).
pub fn con_mapa(f: &Fuente) -> bool {
    matches!(f.unidad, "page" | "estimated_page")
}

/// La unidad común de las fuentes con páginas (`_statisticsPageUnit`).
pub fn unidad_comun(fuentes: &[Fuente]) -> &'static str {
    let unidades: BTreeSet<&str> =
        fuentes.iter().filter(|f| f.periodos.iter().any(|p| p.paginas > 0)).map(|f| if f.unidad == "estimated_page" { "page" } else { f.unidad }).collect();
    match unidades.len() {
        0 => "page",
        1 => unidades.into_iter().next().unwrap_or("page"),
        _ => "unknown",
    }
}

/// `_statisticsPageTitle`.
pub fn titulo_paginas(unidad: &str) -> &'static str {
    match unidad {
        "screen" => "Pantallas leídas",
        "page" | "estimated_page" => "Páginas leídas",
        _ => "Posiciones registradas",
    }
}

/// `readingPageUnitLabel`.
pub fn etiqueta_unidad(unidad: &str, plural: bool) -> &'static str {
    match (unidad, plural) {
        ("screen", false) => "pantalla",
        ("screen", true) => "pantallas",
        ("page" | "estimated_page", false) => "página",
        ("page" | "estimated_page", true) => "páginas",
        (_, false) => "posición",
        (_, true) => "posiciones",
    }
}

/// `readingDuration`: «0 min», «<1 min», «12 min», «2 h 5 min».
pub fn duracion(segundos: i64) -> String {
    match segundos {
        0 => "0 min".to_owned(),
        s if s < 60 => "<1 min".to_owned(),
        s if s < 3600 => format!("{} min", s / 60),
        s => {
            let minutos = s / 60;
            if minutos % 60 == 0 {
                format!("{} h", minutos / 60)
            } else {
                format!("{} h {} min", minutos / 60, minutos % 60)
            }
        }
    }
}

/// Duración corta de las barras por meses: «45 m», «2 h», «2.5 h».
pub fn corta(segundos: i64) -> String {
    let minutos = (segundos as f64 / 60.0).round() as i64;
    if minutos < 60 {
        format!("{minutos} m")
    } else if minutos % 60 == 0 {
        format!("{} h", minutos / 60)
    } else {
        format!("{:.1} h", minutos as f64 / 60.0)
    }
}

/// `_readingDate`: día/mes/año.
pub fn fecha(d: NaiveDate) -> String {
    format!("{}/{}/{}", d.day(), d.month(), d.year())
}

/// `ReadingStatisticsSummary`.
#[derive(Clone, Debug, Default)]
pub struct Resumen {
    pub segundos: i64,
    pub paginas: i64,
    pub diarios: BTreeMap<NaiveDate, i64>,
    pub mensuales: [i64; 12],
}

impl Resumen {
    pub fn de(fuentes: &[Fuente], anio: Option<i32>) -> Self {
        let mut r = Self::default();
        for p in fuentes.iter().flat_map(|f| &f.periodos).filter(|p| p.segundos > 0) {
            let momento = p.local();
            if anio.is_some_and(|a| a != momento.year()) {
                continue;
            }
            r.segundos += p.segundos;
            r.paginas += p.paginas;
            *r.diarios.entry(momento.date_naive()).or_default() += p.segundos;
            r.mensuales[momento.month0() as usize] += p.segundos;
        }
        r
    }

    pub fn dias(&self) -> usize {
        self.diarios.len()
    }

    pub fn mejor_racha(&self) -> usize {
        let (mut mejor, mut actual, mut anterior) = (0, 0, None::<NaiveDate>);
        for &d in self.diarios.keys() {
            actual = if anterior.is_some_and(|a| a + Duration::days(1) == d) { actual + 1 } else { 1 };
            mejor = mejor.max(actual);
            anterior = Some(d);
        }
        mejor
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarcaLectura {
    Inicio,
    Fin,
}

impl MarcaLectura {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Inicio => "Primera lectura",
            Self::Fin => "Lectura terminada",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HitosLectura {
    pub inicio: Option<NaiveDate>,
    pub fin: Option<NaiveDate>,
}

impl HitosLectura {
    pub fn fechas(self) -> impl Iterator<Item = (MarcaLectura, NaiveDate)> {
        [(MarcaLectura::Inicio, self.inicio), (MarcaLectura::Fin, self.fin)].into_iter().filter_map(|(marca, dia)| dia.map(|dia| (marca, dia)))
    }

    pub fn en(self, dia: NaiveDate) -> impl Iterator<Item = MarcaLectura> {
        self.fechas().filter_map(move |(marca, fecha)| (fecha == dia).then_some(marca))
    }

    /// La finalización puede quedar fuera de las sesiones registradas.
    pub fn intervalo(self, diarios: &BTreeMap<NaiveDate, i64>, hoy: NaiveDate) -> (NaiveDate, NaiveDate) {
        let fechas = [diarios.keys().next().copied(), diarios.keys().next_back().copied(), self.fin].into_iter().flatten();
        (fechas.clone().min().unwrap_or(hoy), fechas.max().unwrap_or(hoy))
    }
}

#[derive(Clone, Debug)]
pub struct DiasMarcados {
    pub fechas: Vec<NaiveDate>,
    pub hitos: HitosLectura,
}

/// Una gráfica de barras (`_ReadingBars`).
#[derive(Clone, Debug, Default)]
pub struct Barras {
    pub titulo: &'static str,
    pub valores: Vec<i64>,
    pub etiquetas: Vec<String>,
    pub avisos: Vec<String>,
    /// Se rotula una de cada tantas barras.
    pub cada: usize,
    pub dias: Option<DiasMarcados>,
}

pub struct MesLectura {
    pub fecha: NaiveDate,
    pub segundos: i64,
    pub marca: Option<MarcaLectura>,
}

fn primer_dia_del_mes(dia: NaiveDate) -> NaiveDate {
    dia - Duration::days(i64::from(dia.day0()))
}

#[cfg(test)]
mod pruebas;

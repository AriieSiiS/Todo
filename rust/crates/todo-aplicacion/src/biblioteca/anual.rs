//! «Tu año de lectura» (`AnnualReadingStatisticsDialog`,
//! `AnnualReadingDetails` y `ReadingRhythm`): todo lo que se calcula.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, Timelike};
use todo_dominio::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoProposito, TipoBiblioteca};

use super::estadisticas::{self as est, Fuente, Resumen};
use super::progreso;

mod ritmo;

pub use ritmo::{Detalles, Ritmo, RitmoLibro, Semana};

pub const DIAS_SEMANA: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];

fn dia_terminado(e: &ElementoBiblioteca) -> Option<NaiveDate> {
    e.completado.as_ref().map(|f| f.dia())
}

/// Variación respecto al año anterior (`_compare`): «+12 % que en 2025».
/// Texto de la variación y si sube.
pub type Comparacion = Option<(String, bool)>;

pub fn comparar(actual: f64, anterior: f64, anio: i32) -> Comparacion {
    if anterior <= 0.0 {
        return None;
    }
    let cambio = ((actual - anterior) / anterior * 100.0).round() as i64;
    Some((format!("{}{cambio} % que en {}", if cambio >= 0 { "+" } else { "" }, anio - 1), cambio >= 0))
}

/// Lo que pinta el diálogo para un año.
pub struct Anual<'a> {
    pub anio: i32,
    pub unidad: &'static str,
    pub resumen: Resumen,
    pub anterior: Resumen,
    /// De más reciente a más antiguo.
    pub anios: Vec<i32>,
    pub terminados: Vec<&'a ElementoBiblioteca>,
    pub terminados_antes: usize,
    /// Libros con tiempo este año, de más a menos.
    pub activos: Vec<(&'a ElementoBiblioteca, i64)>,
    pub paginas_diarias: BTreeMap<NaiveDate, i64>,
    pub horas: [i64; 24],
    pub dias_semana: [i64; 7],
}

fn terminados_en<'a>(libros: &[&'a ElementoBiblioteca], anio: i32) -> Vec<&'a ElementoBiblioteca> {
    let mut lista: Vec<&ElementoBiblioteca> =
        libros.iter().copied().filter(|b| b.estado == EstadoBiblioteca::Completado && dia_terminado(b).is_some_and(|d| d.year() == anio)).collect();
    lista.sort_by_key(|b| b.completado.as_ref().map(|f| f.instante()));
    lista
}

impl<'a> Anual<'a> {
    pub fn new(libros: &[&'a ElementoBiblioteca], anio: i32, hoy: NaiveDate) -> Self {
        let fuentes: Vec<Fuente> = est::recientes(libros).into_iter().map(|(_, f)| f).collect();
        let mut anios: Vec<i32> = vec![hoy.year()];
        anios.extend(fuentes.iter().flat_map(|f| &f.periodos).map(|p| p.local().year()));
        anios.extend(libros.iter().filter_map(|b| dia_terminado(b)).map(|d| d.year()));
        anios.sort_unstable_by(|a, b| b.cmp(a));
        anios.dedup();
        let mut activos: Vec<(&ElementoBiblioteca, i64)> =
            libros.iter().map(|&b| (b, Resumen::de(&est::fuentes(b), Some(anio)).segundos)).filter(|(_, s)| *s > 0).collect();
        activos.sort_by_key(|a| std::cmp::Reverse(a.1));
        let mut a = Self {
            anio,
            unidad: est::unidad_comun(&fuentes),
            resumen: Resumen::de(&fuentes, Some(anio)),
            anterior: Resumen::de(&fuentes, Some(anio - 1)),
            anios,
            terminados: terminados_en(libros, anio),
            terminados_antes: terminados_en(libros, anio - 1).len(),
            activos,
            paginas_diarias: BTreeMap::new(),
            horas: [0; 24],
            dias_semana: [0; 7],
        };
        for p in fuentes.iter().flat_map(|f| &f.periodos).filter(|p| p.segundos > 0) {
            let momento = p.local();
            if momento.year() != anio {
                continue;
            }
            a.horas[momento.hour() as usize] += p.segundos;
            a.dias_semana[momento.weekday().num_days_from_monday() as usize] += p.segundos;
            *a.paginas_diarias.entry(momento.date_naive()).or_default() += p.paginas;
        }
        a
    }

    /// Las cuatro cifras con su comparación con el año anterior.
    pub fn cifras(&self) -> [(&'static str, String, Comparacion); 4] {
        let (r, a, anio) = (&self.resumen, &self.anterior, self.anio);
        let terminados = self.terminados.len();
        [
            ("Tiempo leído", est::duracion(r.segundos), comparar(r.segundos as f64, a.segundos as f64, anio)),
            ("Días de lectura", r.dias().to_string(), comparar(r.dias() as f64, a.dias() as f64, anio)),
            (est::titulo_paginas(self.unidad), r.paginas.to_string(), comparar(r.paginas as f64, a.paginas as f64, anio)),
            ("Libros terminados", terminados.to_string(), comparar(terminados as f64, self.terminados_antes as f64, anio)),
        ]
    }
}

/// `_ReadingGoalProgress`: título, parte hecha y cómo vas.
pub fn proposito(propositos: &[PropositoBiblioteca], anio: i32, hoy: NaiveDate) -> (String, f32, String) {
    let del_anio: Vec<&PropositoBiblioteca> = propositos.iter().filter(|g| g.tipo == TipoBiblioteca::Libro && g.anio == Some(i64::from(anio))).collect();
    let total = del_anio.len();
    let hechos = del_anio.iter().filter(|g| g.estado == EstadoProposito::Completado).count();
    let estado = if total == 0 {
        format!("Sin propósito de libros para {anio}")
    } else if hechos >= total {
        "¡Propósito cumplido!".to_owned()
    } else if anio < hoy.year() {
        format!("Faltaron {}", total - hechos)
    } else if anio > hoy.year() {
        "Aún no ha empezado".to_owned()
    } else {
        let dias = if NaiveDate::from_ymd_opt(anio, 2, 29).is_some() { 366.0 } else { 365.0 };
        let esperado = total as f64 * f64::from(hoy.ordinal()) / dias;
        let falta = (esperado - hechos as f64).ceil() as i64;
        if hechos as f64 >= esperado.floor() {
            "Vas a buen ritmo".to_owned()
        } else {
            format!("Vas {falta} {} por detrás", if falta == 1 { "libro" } else { "libros" })
        }
    };
    let titulo = if total == 0 { "Propósito".to_owned() } else { format!("Propósito: {hechos} de {total} {}", if total == 1 { "libro" } else { "libros" }) };
    let parte = if total == 0 { 0.0 } else { (hechos as f32 / total as f32).min(1.0) };
    (titulo, parte, estado)
}

/// Un récord o un hábito: etiqueta, valor y la obra que abre, si hay.
pub struct Record {
    pub etiqueta: &'static str,
    pub valor: String,
    pub obra: Option<String>,
}

fn record(etiqueta: &'static str, valor: Option<String>, obra: Option<&ElementoBiblioteca>) -> Record {
    Record { etiqueta, valor: valor.unwrap_or_else(|| "—".to_owned()), obra: obra.map(|e| e.id.clone()) }
}

fn dias(n: i64) -> String {
    format!("{n} {}", if n == 1 { "día" } else { "días" })
}

/// Días desde la primera lectura hasta terminarlo (`_daysToFinish`).
fn dias_hasta_terminar(e: &ElementoBiblioteca) -> Option<i64> {
    let primera = est::fuentes(e).iter().flat_map(|f| &f.periodos).filter(|p| p.segundos > 0).map(|p| p.local().date_naive()).min()?;
    Some((dia_terminado(e)? - primera).num_days() + 1)
}

/// El primero con la mejor puntuación.
fn mejor<'a>(libros: &[&'a ElementoBiblioteca], puntuar: impl Fn(&ElementoBiblioteca) -> Option<i64>, menor: bool) -> Option<(&'a ElementoBiblioteca, i64)> {
    let mut mejor: Option<(&ElementoBiblioteca, i64)> = None;
    for &b in libros {
        let Some(v) = puntuar(b) else { continue };
        if mejor.is_none_or(|(_, m)| if menor { v < m } else { v > m }) {
            mejor = Some((b, v));
        }
    }
    mejor
}

/// «4» o «4,5».
fn nota(v: f64) -> String {
    if v % 1.0 == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}").replace('.', ",")
    }
}

impl Anual<'_> {
    /// Récords (`_ReadingRecords`, columna izquierda).
    pub fn records(&self) -> [Record; 5] {
        let r = &self.resumen;
        let mut dia: Option<(NaiveDate, i64)> = None;
        for (&d, &s) in &r.diarios {
            if dia.is_none_or(|(_, m)| s > m) {
                dia = Some((d, s));
            }
        }
        let rapido = mejor(&self.terminados, dias_hasta_terminar, true);
        let largo = mejor(&self.terminados, |b| progreso::paginas_libro(b.ficha.pages.as_deref(), None, true), false);
        let mut favorito: Option<&ElementoBiblioteca> = None;
        for &b in &self.terminados {
            if b.valoracion.is_some() && favorito.is_none_or(|f| b.valoracion > f.valoracion) {
                favorito = Some(b);
            }
        }
        [
            record("Día que más leíste", dia.map(|(d, s)| format!("{} · {}", est::fecha(d), est::duracion(s))), None),
            record("Libro más rápido", rapido.map(|(b, n)| format!("{} · {}", b.titulo, dias(n))), rapido.map(|(b, _)| b)),
            record("Libro más largo", largo.map(|(b, n)| format!("{} · {n} páginas", b.titulo)), largo.map(|(b, _)| b)),
            record("Mejor valorado", favorito.map(|b| format!("{} · {} ★", b.titulo, nota(b.valoracion.unwrap_or(0.0)))), favorito),
            record("Mejor racha", Some(dias(r.mejor_racha() as i64)), None),
        ]
    }

    /// Hábitos (`_ReadingRecords`, columna derecha).
    pub fn habitos(&self) -> [Record; 4] {
        let r = &self.resumen;
        let con_tiempo = r.segundos > 0;
        let primero_mayor = |v: &[i64]| v.iter().enumerate().fold(0, |m, (i, x)| if *x > v[m] { i } else { m });
        let hora = primero_mayor(&self.horas);
        let dia = primero_mayor(&self.dias_semana);
        let ritmo = (r.paginas > 0).then(|| format!("{} s / {}", (r.segundos as f64 / r.paginas as f64).round(), est::etiqueta_unidad(self.unidad, false)));
        [
            record("Hora favorita", con_tiempo.then(|| format!("{hora}:00 – {}:00", hora + 1)), None),
            record("Día favorito", con_tiempo.then(|| DIAS_SEMANA[dia].to_owned()), None),
            record("Media por día de lectura", con_tiempo.then(|| est::duracion((r.segundos as f64 / r.dias() as f64).round() as i64)), None),
            record("Ritmo medio", ritmo, None),
        ]
    }

    /// «Tiempo por hora del día».
    pub fn barras_horas(&self) -> est::Barras {
        est::Barras {
            titulo: "Tiempo por hora del día",
            valores: self.horas.to_vec(),
            etiquetas: (0..24).map(|h| h.to_string()).collect(),
            avisos: (0..24).map(|h| format!("{h}:00 – {}:00 · {}", h + 1, est::duracion(self.horas[h]))).collect(),
            cada: 3,
            dias: None,
        }
    }
}

/// Día del año en un calendario bisiesto (`AnnualReadingDetails.dayIndex`).
pub fn indice_dia(d: NaiveDate) -> usize {
    NaiveDate::from_ymd_opt(2000, d.month(), d.day()).map_or(0, |x| x.ordinal0() as usize)
}

/// Fecha del eje (año 2000) de un índice.
pub fn dia_del_eje(indice: usize) -> NaiveDate {
    NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or_default() + Duration::days(indice as i64)
}

/// Paso de una escala «bonita» (1, 2 o 5 por potencia de diez) para unas
/// `partes` del máximo; devuelve el paso y las rayas.
pub fn escala(maximo: f64, partes: f64) -> (i64, i64) {
    let objetivo = maximo / partes;
    let mut paso: i64 = 1;
    while ((paso * 5) as f64) < objetivo {
        paso *= 10;
    }
    paso *= if objetivo <= paso as f64 {
        1
    } else if objetivo <= (paso * 2) as f64 {
        2
    } else {
        5
    };
    (paso, ((maximo / paso as f64).ceil() as i64).max(2))
}

/// Miles con punto a partir de 10 000 (`formatDecimal` en español).
pub fn numero(n: i64) -> String {
    let texto = n.abs().to_string();
    if n.abs() < 10_000 {
        return n.to_string();
    }
    let mut con_puntos = String::new();
    for (i, c) in texto.chars().enumerate() {
        if i > 0 && (texto.len() - i).is_multiple_of(3) {
            con_puntos.push('.');
        }
        con_puntos.push(c);
    }
    if n < 0 {
        format!("-{con_puntos}")
    } else {
        con_puntos
    }
}

/// Miles con espacio fino (`_cantidad` del ritmo).
pub fn cantidad(n: i64) -> String {
    let texto = n.to_string();
    let mut salida = String::new();
    for (i, c) in texto.chars().enumerate() {
        if i > 0 && (texto.len() - i).is_multiple_of(3) && c.is_ascii_digit() {
            salida.push('\u{202f}');
        }
        salida.push(c);
    }
    salida
}

/// «1,5» sin «,0» (`toStringAsFixed(1)` sin el cero).
pub fn decimal(v: f64) -> String {
    let texto = format!("{v:.1}");
    texto.strip_suffix(".0").unwrap_or(&texto).replace('.', ",")
}

#[cfg(test)]
mod pruebas;

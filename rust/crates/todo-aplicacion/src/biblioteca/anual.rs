//! «Tu año de lectura» (`AnnualReadingStatisticsDialog`,
//! `AnnualReadingDetails` y `ReadingRhythm`): todo lo que se calcula.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, Timelike};
use todo_dominio::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoProposito, TipoBiblioteca};

use super::estadisticas::{self as est, Fuente, Resumen};
use super::progreso;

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

/// Ritmo de un libro (`AnnualBookPace`).
#[derive(Clone, Debug)]
pub struct RitmoLibro {
    pub obra: String,
    pub titulo: String,
    pub portada: Option<String>,
    pub paginas: i64,
    pub con_mapa: i64,
    pub total: i64,
}

impl RitmoLibro {
    pub fn por_hora(&self) -> f64 {
        self.paginas as f64 * 3600.0 / self.con_mapa.max(1) as f64
    }
}

/// Sumas de `Detalles` mientras se recorren las fuentes.
struct Acumulado {
    anio: i32,
    dias: usize,
    diarias: Vec<i64>,
    previas: Vec<i64>,
    habitos: [[i64; 24]; 7],
    por_libro: Vec<RitmoLibro>,
}

impl Acumulado {
    fn sumar(&mut self, libro: &ElementoBiblioteca, fuente: &Fuente) {
        let mapa = est::con_mapa(fuente);
        let (mut paginas, mut con_mapa, mut total) = (0, 0, 0);
        for p in fuente.periodos.iter().filter(|p| p.segundos > 0) {
            let momento = p.local();
            let (a, i) = (momento.year(), indice_dia(momento.date_naive()));
            if a < self.anio - 1 || a > self.anio || i >= self.dias {
                continue;
            }
            if a == self.anio - 1 {
                self.previas[i] += if mapa { p.paginas } else { 0 };
                continue;
            }
            self.habitos[momento.weekday().num_days_from_monday() as usize][momento.hour() as usize] += p.segundos;
            total += p.segundos;
            if mapa {
                self.diarias[i] += p.paginas;
                con_mapa += p.segundos;
                paginas += p.paginas;
            }
        }
        let i = self.por_libro.iter().position(|r| r.obra == libro.id).unwrap_or_else(|| {
            self.por_libro.push(RitmoLibro {
                obra: libro.id.clone(),
                titulo: libro.titulo.clone(),
                portada: libro.portada.clone(),
                paginas: 0,
                con_mapa: 0,
                total: 0,
            });
            self.por_libro.len() - 1
        });
        let r = &mut self.por_libro[i];
        (r.paginas, r.con_mapa, r.total) = (r.paginas + paginas, r.con_mapa + con_mapa, r.total + total);
    }
}

/// `AnnualReadingDetails`.
pub struct Detalles {
    pub anio: i32,
    /// Páginas acumuladas por día del eje, este año y el anterior.
    pub paginas: Vec<i64>,
    pub previas: Vec<i64>,
    /// Segundos por día de la semana (lunes primero) y hora.
    pub habitos: [[i64; 24]; 7],
    pub ritmos: Vec<RitmoLibro>,
}

fn acumular(diarias: &[i64]) -> Vec<i64> {
    diarias
        .iter()
        .scan(0, |suma, p| {
            *suma += p;
            Some(*suma)
        })
        .collect()
}

impl Detalles {
    pub fn new(libros: &[&ElementoBiblioteca], anio: i32, hoy: NaiveDate) -> Self {
        let dias = match anio.cmp(&hoy.year()) {
            std::cmp::Ordering::Greater => 0,
            std::cmp::Ordering::Less => 366,
            std::cmp::Ordering::Equal => indice_dia(hoy) + 1,
        };
        let mut a = Acumulado { anio, dias, diarias: vec![0; dias], previas: vec![0; dias], habitos: [[0; 24]; 7], por_libro: Vec::new() };
        for (libro, fuente) in est::recientes(libros) {
            a.sumar(libro, &fuente);
        }
        let Acumulado { diarias, previas, habitos, por_libro, .. } = a;
        let mut ritmos: Vec<RitmoLibro> = por_libro.into_iter().filter(|r| r.paginas > 0).collect();
        ritmos.sort_by(|a, b| b.por_hora().total_cmp(&a.por_hora()).then_with(|| a.titulo.cmp(&b.titulo)));
        Self { anio, paginas: acumular(&diarias), previas: acumular(&previas), habitos, ritmos }
    }
}

/// Una semana del ritmo (`ReadingRhythmWeek`).
#[derive(Clone, Debug)]
pub struct Semana {
    pub inicio: NaiveDate,
    pub dias: i64,
    /// Obra, título y páginas, de más a menos.
    pub libros: Vec<(String, String, i64)>,
    pub total: i64,
}

impl Semana {
    pub fn fin(&self) -> NaiveDate {
        self.inicio + Duration::days(self.dias - 1)
    }

    pub fn ritmo(&self) -> f64 {
        self.total as f64 / self.dias as f64
    }
}

/// Cada semana con sus libros de más a menos páginas.
fn semanas(semanales: Vec<Vec<(String, String, i64)>>, inicio: NaiveDate, pasados: i64) -> Vec<Semana> {
    semanales
        .into_iter()
        .enumerate()
        .map(|(i, mut libros)| {
            libros.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
            let total = libros.iter().map(|l| l.2).sum();
            Semana { inicio: inicio + Duration::days(7 * i as i64), dias: (pasados - 7 * i as i64).clamp(1, 7), libros, total }
        })
        .collect()
}

/// `ReadingRhythm`: páginas por semana del año.
#[derive(Clone, Debug)]
pub struct Ritmo {
    pub anio: i32,
    pub semanas: Vec<Semana>,
    pub paginas: i64,
    pub libros: usize,
    pub primer_mes: u32,
    pub ultimo_mes: u32,
}

impl Ritmo {
    pub fn new(libros: &[&ElementoBiblioteca], anio: i32, hoy: NaiveDate) -> Self {
        let inicio = NaiveDate::from_ymd_opt(anio, 1, 1).unwrap_or_default();
        let dias_anio = (NaiveDate::from_ymd_opt(anio + 1, 1, 1).unwrap_or_default() - inicio).num_days();
        let pasados = ((hoy - inicio).num_days() + 1).clamp(0, dias_anio);
        let mut semanales: Vec<Vec<(String, String, i64)>> = vec![Vec::new(); ((pasados + 6) / 7) as usize];
        let mut leidos: Vec<String> = Vec::new();
        let (mut primero, mut ultimo) = (12, 1);
        for (libro, fuente) in est::recientes(libros).into_iter().filter(|(_, f)| est::con_mapa(f)) {
            for p in fuente.periodos.iter().filter(|p| p.segundos > 0 && p.paginas > 0) {
                let dia = p.local().date_naive();
                let i = (dia - inicio).num_days();
                if i < 0 || i >= pasados {
                    continue;
                }
                let semana = &mut semanales[(i / 7) as usize];
                match semana.iter_mut().find(|(id, ..)| *id == libro.id) {
                    Some(l) => l.2 += p.paginas,
                    None => semana.push((libro.id.clone(), libro.titulo.clone(), p.paginas)),
                }
                if !leidos.contains(&libro.id) {
                    leidos.push(libro.id.clone());
                }
                primero = primero.min(dia.month());
                ultimo = ultimo.max(dia.month());
            }
        }
        let semanas = semanas(semanales, inicio, pasados);
        let vacio = leidos.is_empty();
        Self {
            anio,
            paginas: semanas.iter().map(|s| s.total).sum(),
            semanas,
            libros: leidos.len(),
            primer_mes: if vacio { 1 } else { primero },
            ultimo_mes: if vacio { 12 } else { ultimo },
        }
    }

    /// Primer día del primer mes con lectura y el del mes siguiente al último.
    pub fn tramo(&self) -> (NaiveDate, NaiveDate) {
        let inicio = NaiveDate::from_ymd_opt(self.anio, self.primer_mes, 1).unwrap_or_default();
        let fin = if self.ultimo_mes == 12 { NaiveDate::from_ymd_opt(self.anio + 1, 1, 1) } else { NaiveDate::from_ymd_opt(self.anio, self.ultimo_mes + 1, 1) };
        (inicio, fin.unwrap_or_default())
    }

    /// Las semanas que tocan el tramo.
    pub fn semanas_del_tramo(&self) -> Vec<&Semana> {
        let (inicio, fin) = self.tramo();
        self.semanas.iter().filter(|s| s.fin() >= inicio && s.inicio < fin).collect()
    }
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
mod pruebas {
    use super::*;

    #[test]
    fn escalas_y_numeros() {
        assert_eq!(escala(1234.0, 5.0), (500, 3));
        assert_eq!(escala(7.0, 4.0), (2, 4));
        assert_eq!(numero(1234), "1234");
        assert_eq!(numero(12345), "12.345");
        assert_eq!(cantidad(1234), "1\u{202f}234");
        assert_eq!(decimal(2.0), "2");
        assert_eq!(decimal(2.46), "2,5");
        assert_eq!(comparar(110.0, 100.0, 2026), Some(("+10 % que en 2025".to_owned(), true)));
    }

    #[test]
    fn indices_del_eje() {
        let d = |m, dia| NaiveDate::from_ymd_opt(2026, m, dia).unwrap_or_default();
        assert_eq!(indice_dia(d(1, 1)), 0);
        assert_eq!(indice_dia(d(3, 1)), 60);
        assert_eq!(dia_del_eje(60), NaiveDate::from_ymd_opt(2000, 3, 1).unwrap_or_default());
    }

    #[test]
    fn proposito_a_buen_ritmo() {
        let g = |hecho: bool| PropositoBiblioteca {
            tipo: TipoBiblioteca::Libro,
            anio: Some(2026),
            estado: if hecho { EstadoProposito::Completado } else { EstadoProposito::Pendiente },
            ..Default::default()
        };
        let hoy = NaiveDate::from_ymd_opt(2026, 10, 27).unwrap_or_default();
        assert_eq!(proposito(&[g(true), g(false)], 2026, hoy).2, "Vas a buen ritmo");
        assert_eq!(proposito(&[g(false), g(false)], 2026, hoy).2, "Vas 2 libros por detrás");
        assert_eq!(proposito(&[], 2026, hoy).0, "Propósito");
    }
}

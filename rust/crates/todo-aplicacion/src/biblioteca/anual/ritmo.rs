//! Ritmo del año: horas por día acumuladas, semanas y ritmo de cada libro.

use super::*;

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
pub(super) struct Acumulado {
    anio: i32,
    dias: usize,
    diarias: Vec<i64>,
    previas: Vec<i64>,
    habitos: [[i64; 24]; 7],
    por_libro: Vec<RitmoLibro>,
}

impl Acumulado {
    pub(super) fn sumar(&mut self, libro: &ElementoBiblioteca, fuente: &Fuente) {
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

pub(super) fn acumular(diarias: &[i64]) -> Vec<i64> {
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
pub(super) fn semanas(semanales: Vec<Vec<(String, String, i64)>>, inicio: NaiveDate, pasados: i64) -> Vec<Semana> {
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

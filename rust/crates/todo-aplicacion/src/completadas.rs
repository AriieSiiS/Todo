//! Pantalla Completadas (`completed_page.dart` y `completedTasks`).

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use todo_dominio::enumerados::EstadoTarea;
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Categoria;

use crate::formato;
use crate::hoy::{ocurrencias, Completada};
use crate::Espacio;

/// Tareas que cuentan como objetivo semanal en el anillo de progreso.
pub const OBJETIVO_SEMANAL: usize = 7;

/// Lo que muestra la pantalla, calculado una vez por pintado.
pub struct ResumenCompletadas<'a> {
    /// Todas, de la más reciente a la más antigua (`completedTasks()`).
    pub todas: Vec<Completada<'a>>,
    /// Índices en `todas` de Hoy, Esta semana y Más antiguas.
    pub secciones: [Vec<usize>; 3],
    pub hoy: NaiveDate,
    pub inicio_semana: NaiveDate,
    pub en_semana: usize,
    pub total: usize,
    pub racha: usize,
    /// Completadas por día de la semana (lunes primero).
    pub actividad: [usize; 7],
    pub destacada: Option<(&'a Categoria, usize)>,
}

impl ResumenCompletadas<'_> {
    pub fn progreso(&self) -> f32 {
        self.en_semana.min(OBJETIVO_SEMANAL) as f32 / OBJETIVO_SEMANAL as f32
    }

    /// `_completedProductiveDay`: el último día con el máximo de la semana.
    pub fn dia_productivo(&self) -> &'static str {
        let maximo = self.actividad.iter().copied().max().unwrap_or(0);
        if maximo == 0 {
            return "Sin datos";
        }
        let indice = self.actividad.iter().rposition(|&v| v == maximo).unwrap_or(0);
        formato::dia_largo(lunes_de_referencia() + Duration::days(indice as i64))
    }
}

/// «3 días» / «1 día».
pub fn texto_dias(n: usize) -> String {
    format!("{n} {}", if n == 1 { "día" } else { "días" })
}

/// «23 – 28 de noviembre» o «30 de noviembre – 2 de diciembre».
pub fn rango_semana(inicio: NaiveDate, fin: NaiveDate) -> String {
    if inicio.month() == fin.month() {
        return format!("{} – {} de {}", inicio.day(), fin.day(), formato::mes_largo(fin));
    }
    format!("{} de {} – {} de {}", inicio.day(), formato::mes_largo(inicio), fin.day(), formato::mes_largo(fin))
}

/// «Viernes, 27 de noviembre de 2026».
pub fn fecha_de_hoy(hoy: NaiveDate) -> String {
    format!("{} de {}", formato::fecha_larga(hoy), hoy.year())
}

fn lunes_de_referencia() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 1, 5).unwrap_or_default()
}

/// `completedAt ?? scheduledAt`, con los componentes que vería Dart.
fn sello(c: &Completada<'_>) -> Option<NaiveDateTime> {
    c.momento.as_ref().map(FechaHora::componentes).or(c.programada)
}

/// `_completedTaskTimeLabel`: hora si fue hoy o ayer; si no, «Jue 26, 10:30».
pub fn etiqueta_hora(c: &Completada<'_>, hoy: NaiveDate) -> String {
    let Some(sello) = sello(c) else {
        return "-".to_owned();
    };
    let sin_hora = c.momento.is_none() && c.programada.is_some_and(|p| !formato::tiene_hora(p) && p.and_utc().timestamp_subsec_nanos() == 0);
    let hora = if sin_hora { "-".to_owned() } else { formato::hora(sello) };
    let dia = sello.date();
    if dia == hoy || dia == hoy - Duration::days(1) {
        return hora;
    }
    format!("{} {}, {hora}", formato::dia_corto(dia), dia.day())
}

impl Espacio {
    /// `completedTasks()`: tareas principales completadas y ocurrencias de
    /// rutinas, de la más reciente a la más antigua.
    pub fn completadas(&self) -> Vec<Completada<'_>> {
        let mut lista: Vec<Completada<'_>> = Vec::new();
        for tarea in self.estado.tareas.iter().filter(|t| !t.es_subtarea()) {
            if tarea.estado == EstadoTarea::Completada {
                let programada = tarea.programada.as_ref().map(FechaHora::componentes);
                lista.push(Completada { id: tarea.id.clone(), tarea, momento: tarea.completada_en.clone(), programada });
            }
        }
        for tarea in self.estado.tareas.iter().filter(|t| !t.es_subtarea() && t.recurrencia.es_recurrente()) {
            lista.extend(ocurrencias(tarea));
        }
        let clave = |c: &Completada<'_>| match &c.momento {
            Some(m) => m.instante(),
            None => c.programada.map(|p| FechaHora::local(p).instante()).unwrap_or_default(),
        };
        lista.sort_by_key(|c| std::cmp::Reverse(clave(c)));
        lista
    }

    /// Día lógico en que se completó (`logicalDate(completedAt ?? scheduledAt ?? hoy)`).
    fn dia_completada(&self, c: &Completada<'_>, hoy: NaiveDate) -> NaiveDate {
        match (&c.momento, c.programada) {
            (Some(m), _) => self.dia_logico_de(m.en_local()),
            (None, Some(p)) => self.dia_logico_de(p),
            (None, None) => hoy,
        }
    }

    pub fn resumen_completadas(&self) -> ResumenCompletadas<'_> {
        let hoy = self.dia_logico();
        let inicio = hoy - Duration::days(i64::from(hoy.weekday().num_days_from_monday()));
        let fin = inicio + Duration::days(7);
        let completadas = self.completadas();
        let total = completadas.len();
        let racha = racha(&completadas, hoy);
        let destacada = self.categoria_destacada(&completadas);
        let mut actividad = [0; 7];
        let mut en_semana = 0;
        let mut secciones: [Vec<usize>; 3] = Default::default();
        for (n, c) in completadas.iter().enumerate() {
            let dia = self.dia_completada(c, hoy);
            if dia >= inicio && dia < fin {
                en_semana += 1;
                if sello(c).is_some() {
                    actividad[dia.weekday().num_days_from_monday() as usize] += 1;
                }
            }
            let seccion = if dia == hoy {
                0
            } else if dia >= inicio && dia < hoy {
                1
            } else {
                2
            };
            secciones[seccion].push(n);
        }
        ResumenCompletadas { todas: completadas, secciones, hoy, inicio_semana: inicio, en_semana, total, racha, actividad, destacada }
    }

    /// `_completedFeaturedCategory`: la primera categoría más repetida.
    fn categoria_destacada(&self, completadas: &[Completada<'_>]) -> Option<(&Categoria, usize)> {
        let mut cuentas: Vec<(&str, usize)> = Vec::new();
        for c in completadas {
            let Some(id) = c.tarea.categorias.first() else {
                continue;
            };
            if self.estado.categoria(id).is_none() {
                continue;
            }
            match cuentas.iter_mut().find(|(i, _)| *i == id.as_str()) {
                Some((_, n)) => *n += 1,
                None => cuentas.push((id, 1)),
            }
        }
        let (id, n) = cuentas.into_iter().reduce(|izq, der| if der.1 > izq.1 { der } else { izq })?;
        Some((self.estado.categoria(id)?, n))
    }
}

/// `_completedStreak`: días seguidos hasta hoy según la fecha programada.
fn racha(completadas: &[Completada<'_>], hoy: NaiveDate) -> usize {
    let mut dias: Vec<NaiveDate> = completadas.iter().map(|c| c.programada.map_or(hoy, |p| p.date())).collect();
    dias.sort_unstable_by(|a, b| b.cmp(a));
    dias.dedup();
    let mut racha = 0;
    let mut cursor = hoy;
    for dia in dias {
        if dia == cursor {
            racha += 1;
            cursor -= Duration::days(1);
        } else if dia < cursor {
            break;
        }
    }
    racha
}

#[cfg(test)]
#[path = "completadas_pruebas.rs"]
mod pruebas;

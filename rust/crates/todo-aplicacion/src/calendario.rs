//! Calendario (`calendar_page.dart` y `todo_workspace_calendario.dart`):
//! entradas que se pintan (tareas, eventos y viajes), solapamientos y
//! textos de fecha y hora.
//!
//! Los comandos (mover, reservar un bloque, eventos) están en
//! `calendario_cambios`.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde_json::Value;
use todo_dominio::calendario::EventoCalendario;
use todo_dominio::enumerados::{EstadoTarea, TipoRecurrencia};
use todo_dominio::fecha::{clave_dia, FechaHora};
use todo_dominio::tarea::Tarea;

use crate::formato;
use crate::Espacio;

/// Color de las tareas sin categoría.
const VERDE_TAREA: u32 = 0xFF8D_AA7F;

/// Icono de la entrada en las listas laterales de la agenda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconoEntrada {
    Tarea,
    Rutina,
    Evento,
    EventoDia,
    Viaje,
}

/// Lo que se pinta en el calendario (`_CalendarEntry`).
#[derive(Clone, Debug, PartialEq)]
pub struct Entrada {
    pub id: String,
    pub titulo: String,
    pub inicio: NaiveDateTime,
    pub fin: NaiveDateTime,
    pub todo_el_dia: bool,
    pub es_tarea: bool,
    pub completada: bool,
    pub rutina: bool,
    /// Colores ARGB (el fondo puede llevar transparencia).
    pub fondo: u32,
    pub tinta: u32,
    pub punto: u32,
    pub icono: IconoEntrada,
    pub categoria: Option<String>,
    pub proyecto: Option<String>,
    pub detalle: Option<String>,
    pub bloque: bool,
    pub solapes: Vec<String>,
    /// Solo los eventos se abren en su editor.
    pub abrible: bool,
}

impl Entrada {
    /// Tarea sin hora: a las 00:00 y sin bloque (`_isTaskWithoutVisibleTime`).
    pub fn sin_hora(&self) -> bool {
        self.es_tarea && !self.bloque && self.inicio.time() == NaiveTime::MIN
    }

    /// `_entryTimeLabel`.
    pub fn hora(&self) -> String {
        if self.todo_el_dia {
            return "Todo el día".into();
        }
        if self.sin_hora() {
            return "–".into();
        }
        if self.bloque {
            return format!("{}–{}", formato::hora(self.inicio), formato::hora(self.fin));
        }
        formato::hora(self.inicio)
    }

    /// Se ve en la fila «Todo el día» de la semana (`_showsAllDay`).
    pub fn de_todo_el_dia_en(&self, dia: NaiveDate) -> bool {
        if self.todo_el_dia {
            return dia >= self.inicio.date() && dia.and_time(NaiveTime::MIN) < self.fin;
        }
        self.sin_hora() && self.inicio.date() == dia
    }
}

/// `_isAllDayRange`: de medianoche a medianoche y al menos 23 horas.
pub fn es_de_todo_el_dia(inicio: NaiveDateTime, fin: NaiveDateTime) -> bool {
    let medianoche = |m: NaiveDateTime| m.hour() == 0 && m.minute() == 0;
    medianoche(inicio) && medianoche(fin) && (fin - inicio).num_hours() >= 23
}

/// Fin de un evento (Dart lo exige; si falta, una hora después).
pub fn fin_evento(evento: &EventoCalendario) -> NaiveDateTime {
    let inicio = evento.inicio.componentes();
    evento.fin.as_ref().map_or(inicio + Duration::hours(1), FechaHora::componentes)
}

/// Color con la transparencia de `withValues(alpha: …)`.
pub fn con_alfa(color: u32, alfa: f32) -> u32 {
    let a = (alfa * 255.0).round() as u32;
    (a << 24) | (color & 0x00FF_FFFF)
}

impl Espacio {
    /// `_calendarEntriesFromController`: tareas, eventos y viajes por inicio.
    pub fn entradas_calendario(&self) -> Vec<Entrada> {
        let tareas = self.estado.tareas.iter().filter(|t| self.tarea_en_calendario(t));
        let mut entradas: Vec<Entrada> = tareas.map(|t| self.entrada_tarea(t)).collect();
        entradas.extend(self.estado.eventos.iter().map(|e| self.entrada_evento(e)));
        entradas.extend(self.entradas_viajes());
        entradas.sort_by_key(|e| e.inicio);
        entradas
    }

    fn tarea_en_calendario(&self, t: &Tarea) -> bool {
        let Some(programada) = &t.programada else {
            return false;
        };
        if t.es_subtarea() || t.estado == EstadoTarea::Archivada {
            return false;
        }
        if !t.recurrencia.es_recurrente() {
            return true;
        }
        !t.ocurrencia_resuelta(&clave_dia(self.dia_logico_de(programada.componentes())))
    }

    fn entrada_tarea(&self, t: &Tarea) -> Entrada {
        let categoria = t.categorias.first().and_then(|id| self.estado.categoria(id));
        let proyecto = t.proyectos.first().and_then(|id| self.proyecto(id));
        let color = categoria.map_or(VERDE_TAREA, |c| c.color);
        let inicio = t.programada.as_ref().map_or_else(|| self.ahora(), FechaHora::componentes);
        let minutos = t.minutos_bloque.unwrap_or(0);
        let fin = inicio + Duration::minutes(t.minutos_bloque.unwrap_or(60));
        let hecha = t.estado == EstadoTarea::Completada;
        let activa_con_bloque = minutos > 0 && t.estado == EstadoTarea::Activa;
        let solapes = if activa_con_bloque { self.solapes(inicio, fin, Some(&t.id), None) } else { Vec::new() };
        let rutina = t.recurrencia.es_recurrente();
        let detalle = if rutina { Some(format!("Rutina · {}", resumen_recurrencia(t))) } else { proyecto.map(|p| p.nombre.clone()) };
        Entrada {
            id: t.id.clone(),
            titulo: t.titulo.clone(),
            inicio,
            fin,
            todo_el_dia: false,
            es_tarea: true,
            completada: hecha,
            rutina,
            fondo: if hecha { 0xFFF3_F0EA } else { con_alfa(color, 0.16) },
            tinta: if hecha { 0xFF8D_8479 } else { 0xFF2D_2A25 },
            punto: if hecha { 0xFFB9_B1A5 } else { color },
            icono: if rutina { IconoEntrada::Rutina } else { IconoEntrada::Tarea },
            categoria: categoria.map(|c| c.nombre.clone()),
            proyecto: proyecto.map(|p| format!("Proyecto: {}", p.nombre)),
            detalle,
            bloque: minutos > 0,
            solapes,
            abrible: false,
        }
    }

    fn entrada_evento(&self, e: &EventoCalendario) -> Entrada {
        let inicio = e.inicio.componentes();
        let fin = fin_evento(e);
        let dia = es_de_todo_el_dia(inicio, fin);
        let solapes = if dia { Vec::new() } else { self.solapes(inicio, fin, e.tarea_origen.as_deref(), Some(&e.id)) };
        Entrada {
            id: e.id.clone(),
            titulo: e.titulo.clone(),
            inicio,
            fin,
            todo_el_dia: dia,
            es_tarea: false,
            completada: false,
            rutina: false,
            fondo: 0xFFF0_ECFB,
            tinta: 0xFF2D_2A25,
            punto: 0xFF8F_74D3,
            icono: if dia { IconoEntrada::EventoDia } else { IconoEntrada::Evento },
            categoria: None,
            proyecto: None,
            detalle: None,
            bloque: !dia,
            solapes,
            abrible: true,
        }
    }

    /// Un viaje ocupa una entrada de día completo por cada día que dura.
    fn entradas_viajes(&self) -> Vec<Entrada> {
        let Some(viajes) = self.estado.extra.get("trips").and_then(Value::as_array) else {
            return Vec::new();
        };
        let vigentes = viajes.iter().filter(|v| !v.get("archived").and_then(Value::as_bool).unwrap_or(false));
        vigentes.flat_map(entradas_de_viaje).collect()
    }

    /// `calendarConflicts`: bloques de tareas activas y eventos con hora que
    /// se cruzan con el intervalo.
    pub fn solapes(&self, inicio: NaiveDateTime, fin: NaiveDateTime, sin_tarea: Option<&str>, sin_evento: Option<&str>) -> Vec<String> {
        let cruza = |desde: NaiveDateTime, hasta: NaiveDateTime| desde < fin && hasta > inicio;
        let mut titulos = Vec::new();
        for t in &self.estado.tareas {
            let minutos = t.minutos_bloque.unwrap_or(0);
            let Some(programada) = &t.programada else {
                continue;
            };
            if Some(t.id.as_str()) == sin_tarea || t.estado != EstadoTarea::Activa || minutos <= 0 {
                continue;
            }
            let desde = programada.componentes();
            if cruza(desde, desde + Duration::minutes(minutos)) {
                titulos.push(t.titulo.clone());
            }
        }
        for e in &self.estado.eventos {
            if Some(e.id.as_str()) == sin_evento || (sin_tarea.is_some() && e.tarea_origen.as_deref() == sin_tarea) {
                continue;
            }
            let (desde, hasta) = (e.inicio.componentes(), fin_evento(e));
            let dia = desde.hour() == 0 && desde.minute() == 0 && hasta - desde >= Duration::hours(24);
            if !dia && cruza(desde, hasta) {
                titulos.push(e.titulo.clone());
            }
        }
        titulos
    }

    /// Pestañas visibles del calendario (`visibleTabs(AppSection.calendar)`).
    pub fn pestanas_calendario(&self) -> Vec<&'static str> {
        let ocultas = self.estado.visibilidad.get("hiddenTabs").and_then(|t| t.get("calendar")).and_then(Value::as_array);
        let oculta = |p: &str| ocultas.is_some_and(|l| l.iter().any(|o| o.as_str() == Some(p)));
        let todas = ["month", "week", "agenda"];
        let visibles: Vec<&'static str> = todas.into_iter().filter(|p| !oculta(p)).collect();
        if visibles.is_empty() {
            vec![todas[0]]
        } else {
            visibles
        }
    }

    /// Hora a la que cierra el día real (`daySettings.dayEndsAtHour`).
    pub fn hora_fin_del_dia(&self) -> u32 {
        self.estado.ajustes_dia.fin_del_dia
    }
}

fn entradas_de_viaje(viaje: &Value) -> Vec<Entrada> {
    let texto = |clave: &str| viaje.get(clave).and_then(Value::as_str).unwrap_or_default().to_owned();
    let Some(inicio) = FechaHora::leer(&texto("startDate")).map(|f| f.dia()) else {
        return Vec::new();
    };
    let dias = viaje.get("durationDays").and_then(Value::as_i64).unwrap_or(1);
    let destino = texto("destination");
    (0..dias.clamp(1, 60))
        .map(|n| {
            let medianoche = (inicio + Duration::days(n)).and_time(NaiveTime::MIN);
            let detalle = if destino.is_empty() { format!("Día {} de {dias}", n + 1) } else { format!("{destino} · día {}", n + 1) };
            Entrada {
                id: format!("trip:{}:{n}", texto("id")),
                titulo: texto("name"),
                inicio: medianoche,
                fin: medianoche + Duration::days(1),
                todo_el_dia: true,
                es_tarea: false,
                completada: false,
                rutina: false,
                fondo: 0xFFE6_F1EC,
                tinta: 0xFF2D_2A25,
                punto: 0xFF4F_8F6B,
                icono: IconoEntrada::Viaje,
                categoria: Some("Viaje".into()),
                proyecto: None,
                detalle: Some(detalle),
                bloque: false,
                solapes: Vec::new(),
                abrible: false,
            }
        })
        .collect()
}

/// `_recurrenceSummary`.
pub fn resumen_recurrencia(t: &Tarea) -> String {
    let n = t.recurrencia.intervalo;
    match t.recurrencia.tipo {
        TipoRecurrencia::Ninguna => "Sin repetición".into(),
        TipoRecurrencia::Diaria => "Diaria".into(),
        TipoRecurrencia::CadaXDias => format!("Cada {n} días"),
        TipoRecurrencia::Semanal => "Semanal".into(),
        TipoRecurrencia::Mensual if n == 1 => "Mensual".into(),
        TipoRecurrencia::Mensual => format!("Cada {n} meses"),
        TipoRecurrencia::Anual => "Anual".into(),
    }
}

/// Lunes de la semana del día.
pub fn inicio_semana(dia: NaiveDate) -> NaiveDate {
    dia - Duration::days(i64::from(dia.weekday().num_days_from_monday()))
}

/// Domingo a las 23:59:59 (`_endOfWeek`).
pub fn fin_semana(dia: NaiveDate) -> NaiveDateTime {
    fin_del_dia(inicio_semana(dia) + Duration::days(6))
}

/// `_endOfDay`.
pub fn fin_del_dia(dia: NaiveDate) -> NaiveDateTime {
    dia.and_hms_opt(23, 59, 59).unwrap_or_default()
}

/// Las 42 casillas del mes, empezando en lunes (`_monthGridDays`).
pub fn dias_rejilla(mes: NaiveDate) -> Vec<NaiveDate> {
    let inicio = inicio_semana(mes.with_day(1).unwrap_or(mes));
    (0..42).map(|n| inicio + Duration::days(n)).collect()
}

/// Primer día del mes desplazado `meses` (`_shiftMonth`).
pub fn mover_mes(mes: NaiveDate, meses: i32) -> NaiveDate {
    let total = mes.year() * 12 + mes.month0() as i32 + meses;
    NaiveDate::from_ymd_opt(total.div_euclid(12), total.rem_euclid(12) as u32 + 1, 1).unwrap_or(mes)
}

/// «noviembre 2026».
pub fn titulo_mes(mes: NaiveDate) -> String {
    format!("{} {}", formato::mes_largo(mes), mes.year())
}

/// «Jueves 26 de noviembre».
pub fn titulo_dia(dia: NaiveDate) -> String {
    format!("{} {} de {}", formato::dia_largo(dia), dia.day(), formato::mes_largo(dia))
}

/// Rango de la agenda: «2 – 6 dic» o «30 nov – 6 dic».
pub fn rango(desde: NaiveDate, hasta: NaiveDate) -> String {
    if desde.month() == hasta.month() {
        return format!("{} – {} {}", desde.day(), hasta.day(), formato::mes_corto(hasta));
    }
    format!("{} {} – {} {}", desde.day(), formato::mes_corto(desde), hasta.day(), formato::mes_corto(hasta))
}

#[cfg(test)]
#[path = "calendario_pruebas.rs"]
mod pruebas;

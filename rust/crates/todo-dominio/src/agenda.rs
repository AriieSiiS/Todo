//! Reglas de agenda: día lógico, recurrencias y tareas de un día.
//! Traducción directa de `TaskAgenda` (packages/todo_core/lib/task_agenda.dart).

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Timelike};

use crate::enumerados::{EstadoTarea, OrdenHoy, TipoRecurrencia};
use crate::estado::AjustesDia;
use crate::fecha::{clave_dia, FechaHora};
use crate::tarea::Tarea;

/// Datos que necesita la agenda para decidir el día lógico.
pub struct Agenda<'a> {
    pub ajustes: &'a AjustesDia,
    /// Momento actual en hora local.
    pub ahora: NaiveDateTime,
    pub dia_manual: Option<&'a FechaHora>,
    pub dia_manual_desde: Option<&'a FechaHora>,
}

impl Agenda<'_> {
    /// Día según la regla de fin de día (antes de esa hora, cuenta el anterior).
    pub fn dia_por_regla(&self, momento: NaiveDateTime) -> NaiveDate {
        if momento.hour() < self.ajustes.fin_del_dia {
            return momento.date() - Duration::days(1);
        }
        momento.date()
    }

    /// El día manual solo vale mientras no cambie el día según la regla.
    pub fn dia_manual_activo(&self, momento: NaiveDateTime) -> Option<NaiveDate> {
        let (manual, desde) = (self.dia_manual?, self.dia_manual_desde?);
        let desde = desde.en_local();
        if momento < desde {
            return None;
        }
        (self.dia_por_regla(momento) == self.dia_por_regla(desde)).then(|| manual.dia())
    }

    pub fn dia_logico(&self) -> NaiveDate {
        self.dia_manual_activo(self.ahora).unwrap_or_else(|| self.dia_por_regla(self.ahora))
    }

    /// Tareas principales activas que tocan en `dia`.
    pub fn tareas_del_dia<'t>(&self, tareas: &'t [Tarea], dia: NaiveDate) -> Vec<&'t Tarea> {
        let hoy = self.dia_logico();
        let clave = clave_dia(dia);
        let es_hoy = dia == hoy;
        tareas.iter().filter(|t| toca_el_dia(t, dia, hoy, es_hoy, &clave)).collect()
    }
}

fn toca_el_dia(tarea: &Tarea, dia: NaiveDate, hoy: NaiveDate, es_hoy: bool, clave: &str) -> bool {
    if tarea.estado != EstadoTarea::Activa || tarea.es_subtarea() {
        return false;
    }
    if tarea.recurrencia.es_recurrente() {
        if tarea.ocurrencia_resuelta(clave) {
            return false;
        }
        if !es_hoy && tarea.recurrencia.tipo == TipoRecurrencia::Diaria {
            return false;
        }
        return se_repite_el_dia(tarea, dia);
    }
    match &tarea.programada {
        None => true,
        Some(f) => (es_hoy && f.componentes() < hoy.and_hms_opt(0, 0, 0).unwrap_or_default()) || f.dia() == dia,
    }
}

/// Si una tarea recurrente toca en `dia` (`recursOnDay` en Dart).
pub fn se_repite_el_dia(tarea: &Tarea, dia: NaiveDate) -> bool {
    let inicio = tarea.programada.as_ref().map_or(dia, FechaHora::dia);
    if dia < inicio {
        return false;
    }
    let regla = &tarea.recurrencia;
    if !regla.meses_activos.is_empty() && !regla.meses_activos.contains(&i64::from(dia.month())) {
        return false;
    }
    let intervalo = regla.intervalo_seguro();
    let dias = (dia - inicio).num_days();
    match regla.tipo {
        TipoRecurrencia::Ninguna => false,
        TipoRecurrencia::Diaria | TipoRecurrencia::CadaXDias => dias % intervalo == 0,
        TipoRecurrencia::Semanal => dias % (7 * intervalo) == 0,
        TipoRecurrencia::Mensual => toca_mensual(inicio, dia, intervalo),
        TipoRecurrencia::Anual => {
            dia.month() == inicio.month()
                && dia.day() == inicio.day()
                && i64::from(dia.year() - inicio.year()) % intervalo == 0
        }
    }
}

fn toca_mensual(inicio: NaiveDate, dia: NaiveDate, intervalo: i64) -> bool {
    let meses = i64::from(dia.year() - inicio.year()) * 12 + i64::from(dia.month()) - i64::from(inicio.month());
    meses % intervalo == 0 && dia.day() == inicio.day().min(dias_del_mes(dia))
}

fn dias_del_mes(dia: NaiveDate) -> u32 {
    let (anio, mes) = if dia.month() == 12 { (dia.year() + 1, 1) } else { (dia.year(), dia.month() + 1) };
    NaiveDate::from_ymd_opt(anio, mes, 1).and_then(|d| d.pred_opt()).map_or(31, |d| d.day())
}

/// Ordena las tareas de Hoy según el criterio elegido (`sortTasks` en Dart).
pub fn ordenar<'t>(
    mut lista: Vec<&'t Tarea>,
    orden: OrdenHoy,
    nombre_categoria: &dyn Fn(&str) -> Option<String>,
    nombre_proyecto: &dyn Fn(&str) -> Option<String>,
) -> Vec<&'t Tarea> {
    let etiqueta = |ids: &[String], nombre: &dyn Fn(&str) -> Option<String>| {
        ids.first().and_then(|id| nombre(id)).unwrap_or_else(|| "zzz".to_owned())
    };
    match orden {
        OrdenHoy::Manual => lista.sort_by(|a, b| a.orden_manual.total_cmp(&b.orden_manual)),
        OrdenHoy::Categoria => lista.sort_by_key(|t| etiqueta(&t.categorias, nombre_categoria)),
        OrdenHoy::Proyecto => lista.sort_by_key(|t| etiqueta(&t.proyectos, nombre_proyecto)),
        OrdenHoy::Hora => lista.sort_by_key(|t| t.programada.as_ref().map(FechaHora::instante)),
        OrdenHoy::Prioridad => lista.sort_by_key(|t| std::cmp::Reverse(t.prioridad)),
    }
    lista
}

#[cfg(test)]
#[path = "agenda_pruebas.rs"]
mod pruebas;

//! Consultas y comandos de la pantalla Hoy (`todo_workspace_tareas.dart`).

use chrono::{Duration, NaiveDate, NaiveDateTime, Timelike};
use serde_json::Value;
use todo_dominio::agenda;
use todo_dominio::enumerados::{EstadoNota, EstadoTarea, OrdenHoy};
use todo_dominio::fecha::{clave_dia, FechaHora};
use todo_dominio::organizacion::Nota;
use todo_dominio::tarea::Tarea;

use crate::Espacio;

/// Tarea completada tal como se lista en «completadas hoy». Las rutinas
/// aparecen una vez por cada día completado (`id::AAAA-MM-DD` en Dart).
pub struct Completada<'a> {
    pub id: String,
    pub tarea: &'a Tarea,
    pub momento: Option<FechaHora>,
    /// `scheduledAt`: la fecha de la tarea o el día de la ocurrencia.
    pub programada: Option<NaiveDateTime>,
}

impl Espacio {
    pub fn dia_logico(&self) -> NaiveDate {
        self.agenda().dia_logico()
    }

    /// Día lógico de un instante concreto (`logicalDate(instant)` en Dart).
    pub fn dia_logico_de(&self, momento: NaiveDateTime) -> NaiveDate {
        let mut agenda = self.agenda();
        agenda.ahora = momento;
        agenda.dia_logico()
    }

    pub fn tareas_del_dia(&self, dia: NaiveDate) -> Vec<&Tarea> {
        let lista = self.agenda().tareas_del_dia(&self.estado.tareas, dia);
        let categoria = |id: &str| self.estado.categoria(id).map(|c| c.nombre.clone());
        let proyecto = |id: &str| self.estado.proyectos.iter().find(|p| p.id == id).map(|p| p.nombre.clone());
        agenda::ordenar(lista, self.estado.orden_hoy, &categoria, &proyecto)
    }

    /// Número de tareas con fecha de un día (contador de «Semana activa»).
    pub fn programadas_del_dia(&self, dia: NaiveDate) -> usize {
        self.agenda().tareas_del_dia(&self.estado.tareas, dia).iter().filter(|t| t.programada.is_some()).count()
    }

    pub fn subtareas(&self, padre: &str) -> Vec<&Tarea> {
        let mut lista: Vec<&Tarea> = self.estado.tareas.iter().filter(|t| t.tarea_padre.as_deref() == Some(padre)).collect();
        lista.sort_by(|a, b| a.orden_manual.total_cmp(&b.orden_manual));
        lista
    }

    pub(crate) fn padre_recurrente(&self, tarea: &Tarea) -> Option<&Tarea> {
        let padre = self.estado.tarea(tarea.tarea_padre.as_deref()?)?;
        padre.recurrencia.es_recurrente().then_some(padre)
    }

    pub fn completada_en_dia(&self, tarea: &Tarea, dia: NaiveDate) -> bool {
        if tarea.recurrencia.es_recurrente() || self.padre_recurrente(tarea).is_some() {
            return tarea.ocurrencias_completadas.contains_key(&clave_dia(dia));
        }
        tarea.estado == EstadoTarea::Completada
    }

    /// Tareas principales completadas en `dia` (también ocurrencias de rutinas).
    pub fn completadas_del_dia(&self, dia: NaiveDate) -> Vec<Completada<'_>> {
        let mut lista: Vec<Completada<'_>> = Vec::new();
        for tarea in self.estado.tareas.iter().filter(|t| !t.es_subtarea()) {
            if tarea.estado == EstadoTarea::Completada {
                let momento = tarea.completada_en.clone().or_else(|| tarea.programada.clone());
                let programada = tarea.programada.as_ref().map(FechaHora::componentes);
                lista.push(Completada { id: tarea.id.clone(), tarea, momento, programada });
            }
            if tarea.recurrencia.es_recurrente() {
                lista.extend(ocurrencias(tarea));
            }
        }
        lista.retain(|c| c.momento.as_ref().is_some_and(|m| self.dia_logico_de(m.en_local()) == dia));
        lista.sort_by_key(|c| std::cmp::Reverse(c.momento.as_ref().map(FechaHora::instante)));
        lista
    }

    /// Rutinas archivadas en pausa (`pausedRoutines`).
    pub fn rutinas_pausadas(&self) -> Vec<&Tarea> {
        let mut lista: Vec<&Tarea> = self
            .estado
            .tareas
            .iter()
            .filter(|t| !t.es_subtarea() && t.recurrencia.es_recurrente() && t.estado == EstadoTarea::Archivada && t.rutina_pausada)
            .collect();
        lista.sort_by(|a, b| a.orden_manual.total_cmp(&b.orden_manual));
        lista
    }

    pub fn notas_bandeja(&self) -> Vec<&Nota> {
        self.estado.notas.iter().filter(|n| n.estado == EstadoNota::Bandeja).collect()
    }

    /// Marca o desmarca una tarea (`completeTask` en Dart).
    pub fn alternar_tarea(&mut self, id: &str) {
        let ahora = self.ahora();
        let clave_hoy = clave_dia(self.dia_logico());
        let Some(tarea) = self.estado.tarea(id) else {
            return;
        };
        if tarea.recurrencia.es_recurrente() || self.padre_recurrente(tarea).is_some() {
            let completada = tarea.ocurrencias_completadas.contains_key(&clave_hoy);
            self.poner_ocurrencia(id, &clave_hoy, !completada, ahora);
        } else {
            let completar = tarea.estado != EstadoTarea::Completada;
            let momento = completar.then(|| FechaHora::local(ahora));
            self.poner_completada(id, momento.clone());
            let hijas: Vec<String> = self.subtareas(id).iter().map(|t| t.id.clone()).collect();
            for hija in hijas {
                self.poner_completada(&hija, momento.clone());
            }
        }
        self.marcar_cambio();
    }

    pub(crate) fn poner_completada(&mut self, id: &str, momento: Option<FechaHora>) {
        if let Some(t) = self.estado.tareas.iter_mut().find(|t| t.id == id) {
            t.estado = if momento.is_some() { EstadoTarea::Completada } else { EstadoTarea::Activa };
            t.completada_en = momento;
        }
    }

    pub(crate) fn poner_ocurrencia(&mut self, id: &str, clave: &str, completada: bool, ahora: NaiveDateTime) {
        let Some(t) = self.estado.tareas.iter_mut().find(|t| t.id == id) else {
            return;
        };
        if completada {
            t.ocurrencias_completadas.insert(clave.to_owned(), Value::String(FechaHora::local(ahora).texto().to_owned()));
        } else {
            t.ocurrencias_completadas.remove(clave);
        }
    }

    /// Reabre una completada; `id` puede ser una ocurrencia `tarea::día`.
    pub fn reabrir(&mut self, id: &str) {
        if let Some((tarea, clave)) = id.split_once("::") {
            let ahora = self.ahora();
            self.poner_ocurrencia(tarea, clave, false, ahora);
        } else {
            self.poner_completada(id, None);
            let hijas: Vec<String> = self.subtareas(id).iter().map(|t| t.id.clone()).collect();
            for hija in hijas {
                self.poner_completada(&hija, None);
            }
        }
        self.marcar_cambio();
    }

    pub fn alternar_plegado(&mut self, id: &str) {
        if let Some(t) = self.estado.tareas.iter_mut().find(|t| t.id == id) {
            t.plegada = !t.plegada;
        }
        self.marcar_cambio();
    }

    pub fn poner_orden_hoy(&mut self, orden: OrdenHoy) {
        self.estado.orden_hoy = orden;
        self.marcar_cambio();
    }

    pub fn hay_dia_manual(&self) -> bool {
        self.agenda().dia_manual_activo(self.ahora()).is_some()
    }

    /// Pasa al día siguiente sin esperar (`advanceToNextLogicalDay`).
    pub fn avanzar_dia(&mut self) {
        let ahora = self.ahora();
        let agenda = self.agenda();
        let nuevo = if self.hay_dia_manual() {
            agenda.dia_logico() + Duration::days(1)
        } else if ahora.hour() < self.estado.ajustes_dia.siguiente_dia_visible {
            ahora.date()
        } else {
            agenda.dia_por_regla(ahora) + Duration::days(1)
        };
        self.fijar_dia_manual(nuevo, ahora);
    }

    /// Vuelve al día anterior (`moveToPreviousLogicalDay`).
    pub fn retroceder_dia(&mut self) {
        let ahora = self.ahora();
        let nuevo = self.dia_logico() - Duration::days(1);
        self.fijar_dia_manual(nuevo, ahora);
    }

    fn fijar_dia_manual(&mut self, dia: NaiveDate, ahora: NaiveDateTime) {
        self.estado.dia_manual = Some(FechaHora::local(dia.and_hms_opt(0, 0, 0).unwrap_or_default()));
        self.estado.dia_manual_desde = Some(FechaHora::local(ahora));
        self.marcar_cambio();
    }
}

/// Tarea sin hacer de un día anterior (`_isOverdueTask`).
pub fn tarde(tarea: &Tarea, hoy: NaiveDate) -> bool {
    match &tarea.programada {
        Some(fecha) if tarea.estado != EstadoTarea::Completada && !tarea.recurrencia.es_recurrente() => fecha.dia() < hoy,
        _ => false,
    }
}

pub(crate) fn ocurrencias(tarea: &Tarea) -> impl Iterator<Item = Completada<'_>> {
    tarea.ocurrencias_completadas.iter().map(move |(clave, valor)| {
        let momento = valor.as_str().and_then(FechaHora::leer);
        // `DateTime.tryParse(clave) ?? valor`, como `_completedRecurringOccurrences`.
        let programada = FechaHora::leer(clave).or_else(|| momento.clone()).map(|f| f.componentes());
        Completada { id: format!("{}::{clave}", tarea.id), tarea, momento, programada }
    })
}

#[cfg(test)]
#[path = "hoy_pruebas.rs"]
mod pruebas;

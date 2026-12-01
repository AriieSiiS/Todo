//! Comandos sobre tareas que no son de una pantalla concreta
//! (`todo_workspace_tareas.dart`): crear, mover, borrar, pausar y ordenar.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{Duration, NaiveDate, NaiveTime, Timelike};
use todo_dominio::agenda::se_repite_el_dia;
use todo_dominio::enumerados::{EstadoTarea, PrioridadTarea};
use todo_dominio::fecha::{clave_dia, FechaHora};
use todo_dominio::tarea::Tarea;

use crate::Espacio;

/// Lo necesario para deshacer un borrado (`TaskDeletion`).
#[derive(Clone, Debug, Default)]
pub struct Borrado {
    quitadas: Vec<(usize, Tarea)>,
    subtareas_previas: Vec<(String, Vec<String>)>,
}

impl Borrado {
    pub fn vacio(&self) -> bool {
        self.quitadas.is_empty()
    }
}

/// Identificador nuevo con el formato de Dart: `prefijo-microsegundos-n`.
pub fn nuevo_id(prefijo: &str) -> String {
    static CONTADOR: AtomicU32 = AtomicU32::new(0);
    let micros = chrono::Utc::now().timestamp_micros();
    let n = CONTADOR.fetch_add(1, Ordering::Relaxed) % 9999;
    format!("{prefijo}-{micros}-{n}")
}

impl Espacio {
    pub(crate) fn indice(&self, id: &str) -> Option<usize> {
        self.estado.tareas.iter().position(|t| t.id == id)
    }

    pub(crate) fn siguiente_orden(&self, padre: Option<&str>) -> f64 {
        let grupo = self.estado.tareas.iter().filter(|t| t.tarea_padre.as_deref() == padre);
        grupo.map(|t| t.orden_manual).reduce(f64::max).map_or(0.0, |m| m + 1.0)
    }

    /// Crea una subtarea con la fecha de su madre (`createSubtask`).
    pub fn crear_subtarea(&mut self, padre: &str, titulo: &str) -> String {
        let mut tarea = Tarea::nueva(nuevo_id("task"), titulo, self.siguiente_orden(Some(padre)));
        tarea.tarea_padre = Some(padre.to_owned());
        tarea.programada = self.estado.tarea(padre).and_then(|p| p.programada.clone());
        let id = tarea.id.clone();
        self.estado.tareas.push(tarea);
        if let Some(i) = self.indice(padre) {
            self.estado.tareas[i].subtareas.push(id.clone());
        }
        self.marcar_cambio();
        id
    }

    /// Mueve tareas a otro día conservando la hora (`moveTasksToDay`).
    pub fn mover_a_dia(&mut self, ids: &[String], dia: NaiveDate) {
        let ahora = self.ahora();
        let hoy = self.dia_logico().and_hms_opt(0, 0, 0).unwrap_or(ahora);
        for tarea in self.estado.tareas.iter_mut().filter(|t| ids.contains(&t.id)) {
            let actual = tarea.programada.as_ref().map_or(hoy, FechaHora::en_local);
            let hora = NaiveTime::from_hms_opt(actual.hour(), actual.minute(), 0).unwrap_or_default();
            tarea.programada = Some(FechaHora::local(dia.and_time(hora)));
            if let Some(enlace) = tarea.enlace_calendario.as_mut().and_then(|e| e.as_object_mut()) {
                enlace.insert("syncStatus".into(), "pending".into());
            }
        }
        self.marcar_cambio();
    }

    pub fn mover_a_manana(&mut self, ids: &[String]) {
        let manana = self.dia_logico() + Duration::days(1);
        self.mover_a_dia(ids, manana);
    }

    /// Completa varias a la vez (`completeTasks`).
    pub fn completar_varias(&mut self, ids: &[String]) {
        let clave = clave_dia(self.dia_logico());
        let ahora = self.ahora();
        for id in ids {
            let Some(tarea) = self.estado.tarea(id) else {
                continue;
            };
            if tarea.estado == EstadoTarea::Completada {
                continue;
            }
            if tarea.recurrencia.es_recurrente() || self.padre_recurrente(tarea).is_some() {
                self.poner_ocurrencia(id, &clave, true, ahora);
                continue;
            }
            let momento = Some(FechaHora::local(ahora));
            self.poner_completada(id, momento.clone());
            let hijas: Vec<String> = self.subtareas(id).iter().map(|t| t.id.clone()).collect();
            for hija in hijas {
                self.poner_completada(&hija, momento.clone());
            }
        }
        self.marcar_cambio();
    }

    pub fn reabrir_varias(&mut self, ids: &[String]) {
        for id in ids {
            self.reabrir(id);
        }
    }

    /// Pausa o reanuda una rutina (`setRoutinePaused`).
    pub fn pausar_rutina(&mut self, id: &str, pausada: bool) {
        let Some(i) = self.indice(id) else { return };
        let tarea = &mut self.estado.tareas[i];
        if tarea.es_subtarea() || !tarea.recurrencia.es_recurrente() {
            return;
        }
        let valida = if pausada { tarea.estado == EstadoTarea::Activa } else { tarea.estado == EstadoTarea::Archivada && tarea.rutina_pausada };
        if !valida {
            return;
        }
        tarea.estado = if pausada { EstadoTarea::Archivada } else { EstadoTarea::Activa };
        tarea.rutina_pausada = pausada;
        self.marcar_cambio();
    }

    pub fn puede_saltar(&self, tarea: &Tarea) -> bool {
        tarea.recurrencia.es_recurrente() || self.padre_recurrente(tarea).is_some()
    }

    /// Salta la ocurrencia de hoy de una rutina (`skipTaskOccurrence`).
    pub fn saltar_hoy(&mut self, id: &str) {
        let Some(origen) = self.estado.tarea(id) else {
            return;
        };
        let rutina = if origen.recurrencia.es_recurrente() { Some(origen) } else { self.padre_recurrente(origen) };
        let Some(rutina) = rutina else { return };
        let dia = self.dia_logico();
        let clave = clave_dia(dia);
        if !se_repite_el_dia(rutina, dia) || rutina.ocurrencia_resuelta(&clave) {
            return;
        }
        let rutina_id = rutina.id.clone();
        if let Some(i) = self.indice(&rutina_id) {
            let saltadas = &mut self.estado.tareas[i].ocurrencias_saltadas;
            saltadas.push(clave);
            saltadas.sort();
        }
        self.marcar_cambio();
    }

    /// Borra tareas y sus subtareas (`deleteTasks`).
    pub fn borrar_tareas(&mut self, ids: &[String]) -> Borrado {
        let ids: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        let afecta = |t: &Tarea| ids.contains(t.id.as_str()) || t.tarea_padre.as_deref().is_some_and(|p| ids.contains(p));
        let quitadas = self.estado.tareas.iter().enumerate().filter(|(_, t)| afecta(t)).map(|(i, t)| (i, t.clone())).collect();
        let mut borrado = Borrado { quitadas, ..Borrado::default() };
        self.estado.tareas.retain(|t| !afecta(t));
        for tarea in &mut self.estado.tareas {
            if tarea.subtareas.iter().any(|s| ids.contains(s.as_str())) {
                borrado.subtareas_previas.push((tarea.id.clone(), tarea.subtareas.clone()));
                tarea.subtareas.retain(|s| !ids.contains(s.as_str()));
            }
        }
        if !borrado.vacio() {
            self.marcar_cambio();
        }
        borrado
    }

    /// Deshace un borrado (`restoreDeletedTasks`).
    pub fn restaurar(&mut self, borrado: Borrado) {
        for (posicion, tarea) in borrado.quitadas {
            if self.indice(&tarea.id).is_none() {
                let posicion = posicion.min(self.estado.tareas.len());
                self.estado.tareas.insert(posicion, tarea);
            }
        }
        for (id, subtareas) in borrado.subtareas_previas {
            if let Some(i) = self.indice(&id) {
                self.estado.tareas[i].subtareas = subtareas;
            }
        }
        self.marcar_cambio();
    }

    /// Orden manual según la lista dada (`changeManualOrder`).
    pub fn cambiar_orden(&mut self, ids: &[String]) {
        for (n, id) in ids.iter().enumerate() {
            if let Some(i) = self.indice(id) {
                self.estado.tareas[i].orden_manual = n as f64;
            }
        }
        self.marcar_cambio();
    }

    /// Urgentes, luego altas y luego el resto (`reorganizeDay`).
    pub fn reorganizar_dia(&mut self) {
        let hoy = self.tareas_del_dia(self.dia_logico());
        let de = |p: PrioridadTarea| hoy.iter().filter(move |t| t.prioridad == p).map(|t| t.id.clone());
        let resto = hoy.iter().filter(|t| !matches!(t.prioridad, PrioridadTarea::Urgente | PrioridadTarea::Alta)).map(|t| t.id.clone());
        let orden: Vec<String> = de(PrioridadTarea::Urgente).chain(de(PrioridadTarea::Alta)).chain(resto).collect();
        self.cambiar_orden(&orden);
    }
}

#[cfg(test)]
#[path = "tareas_pruebas.rs"]
mod pruebas;

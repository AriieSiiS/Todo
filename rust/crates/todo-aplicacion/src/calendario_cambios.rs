//! Comandos del calendario (`todo_workspace_calendario.dart`).
//!
//! Los eventos solo cambian en los datos de Todo. Quedan marcados con
//! `localUpdatedAt` y los borrados de Google en `pendingDeletions`, como en
//! Flutter, para que la sincronización con Google los envíe después.

use chrono::{Duration, NaiveDateTime, NaiveTime, Timelike};
use serde_json::{json, Map, Value};
use todo_dominio::calendario::EventoCalendario;
use todo_dominio::enumerados::EstadoTarea;
use todo_dominio::fecha::FechaHora;

use crate::calendario::fin_evento;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Datos del editor de eventos.
#[derive(Clone, Debug, PartialEq)]
pub struct DatosEvento {
    pub titulo: String,
    pub inicio: NaiveDateTime,
    pub fin: NaiveDateTime,
    pub descripcion: String,
}

/// Instante actual en UTC como lo escribe Dart (`toUtc().toIso8601String()`).
fn ahora_utc() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

impl Espacio {
    /// Tareas que se pueden reservar: principales y activas.
    pub fn tareas_reservables(&self) -> Vec<(String, String)> {
        let reservables = self.estado.tareas.iter().filter(|t| !t.es_subtarea() && t.estado == EstadoTarea::Activa);
        reservables.map(|t| (t.id.clone(), t.titulo.clone())).collect()
    }

    /// `rescheduleCalendarEntry`: lleva una tarea o un evento a `destino`;
    /// con `conservar_hora` solo cambia el día.
    pub fn reprogramar(&mut self, id: &str, es_tarea: bool, destino: NaiveDateTime, conservar_hora: bool) {
        let mover = |actual: NaiveDateTime| {
            if conservar_hora {
                destino.date().and_time(NaiveTime::from_hms_opt(actual.hour(), actual.minute(), 0).unwrap_or_default())
            } else {
                destino
            }
        };
        if es_tarea {
            let Some(i) = self.indice(id) else { return };
            let tarea = &mut self.estado.tareas[i];
            let actual = tarea.programada.as_ref().map_or(destino, FechaHora::componentes);
            tarea.programada = Some(FechaHora::local(mover(actual)));
            if let Some(enlace) = tarea.enlace_calendario.as_mut().and_then(Value::as_object_mut) {
                enlace.insert("syncStatus".into(), "pending".into());
            }
        } else {
            let Some(evento) = self.estado.eventos.iter_mut().find(|e| e.id == id) else {
                return;
            };
            let duracion = fin_evento(evento) - evento.inicio.componentes();
            let inicio = mover(evento.inicio.componentes());
            evento.inicio = FechaHora::local(inicio);
            evento.fin = Some(FechaHora::local(inicio + duracion));
            marcar_evento(evento);
        }
        self.marcar_cambio();
    }

    /// `reserveTaskTimeBlock`.
    pub fn reservar_bloque(&mut self, id: &str, inicio: NaiveDateTime, minutos: i64) {
        if !(1..=1440).contains(&minutos) {
            return;
        }
        let Some(i) = self.indice(id) else { return };
        let tarea = &mut self.estado.tareas[i];
        tarea.programada = Some(FechaHora::local(inicio));
        tarea.minutos_bloque = Some(minutos);
        self.marcar_cambio();
    }

    /// «Quitar bloque» (`copyWith(clearTimeBlock: true)`).
    pub fn quitar_bloque(&mut self, id: &str) {
        let Some(i) = self.indice(id) else { return };
        self.estado.tareas[i].minutos_bloque = None;
        self.marcar_cambio();
    }

    /// Inicio y duración al elegir una tarea en «Reservar tiempo para una
    /// tarea»: su bloque si ya lo tiene; si no, el inicio propuesto (a las 10
    /// si es medianoche) y una hora.
    pub fn propuesta_bloque(&self, id: &str, propuesto: NaiveDateTime) -> (NaiveDateTime, i64) {
        let diez = propuesto.date().and_hms_opt(10, 0, 0).unwrap_or(propuesto);
        let inicio = if propuesto.time() == NaiveTime::MIN { diez } else { propuesto };
        let Some(tarea) = self.estado.tarea(id) else {
            return (inicio, 60);
        };
        match (tarea.minutos_bloque, &tarea.programada) {
            (Some(m), Some(p)) => (p.componentes(), m),
            (m, _) => (inicio, m.unwrap_or(60)),
        }
    }

    /// La tarea tiene un bloque reservado.
    pub fn tiene_bloque(&self, id: &str) -> bool {
        self.estado.tarea(id).is_some_and(|t| t.minutos_bloque.is_some())
    }

    /// `createCalendarEvent`.
    pub fn crear_evento(&mut self, datos: &DatosEvento) -> String {
        let ajustes = self.estado.extra.get("calendarSettings");
        let elegido = ajustes.and_then(|a| a.get("selectedCalendarId")).and_then(Value::as_str);
        let calendario = elegido.filter(|c| !c.is_empty()).unwrap_or("local-inbox");
        let titulo = datos.titulo.trim();
        let id = nuevo_id("event");
        let valor = json!({
            "id": id,
            "calendarId": calendario,
            "title": if titulo.is_empty() { "Evento sin título" } else { titulo },
            "startAt": FechaHora::local(datos.inicio).texto(),
            "endAt": FechaHora::local(fin_valido(datos)).texto(),
            "description": descripcion(&datos.descripcion),
            "originTaskId": null,
            "googleEventId": null,
            "googleUpdatedAt": null,
            "localUpdatedAt": ahora_utc(),
        });
        if let Ok(evento) = serde_json::from_value::<EventoCalendario>(valor) {
            self.estado.eventos.push(evento);
            self.marcar_cambio();
        }
        id
    }

    /// `updateCalendarEvent` (un título vacío conserva el anterior).
    pub fn editar_evento(&mut self, id: &str, datos: &DatosEvento) {
        let Some(evento) = self.estado.eventos.iter_mut().find(|e| e.id == id) else {
            return;
        };
        let titulo = datos.titulo.trim();
        if !titulo.is_empty() {
            titulo.clone_into(&mut evento.titulo);
        }
        evento.inicio = FechaHora::local(datos.inicio);
        evento.fin = Some(FechaHora::local(fin_valido(datos)));
        evento.descripcion = descripcion(&datos.descripcion).as_str().map(str::to_owned);
        marcar_evento(evento);
        self.marcar_cambio();
    }

    /// `deleteCalendarEvent`: si venía de Google, queda pendiente de borrar allí.
    pub fn borrar_evento(&mut self, id: &str) {
        let Some(i) = self.estado.eventos.iter().position(|e| e.id == id) else {
            return;
        };
        let evento = self.estado.eventos.remove(i);
        if let Some(google) = evento.extra.get("googleEventId").and_then(Value::as_str) {
            let ajustes = self.estado.extra.entry("calendarSettings").or_insert_with(|| Value::Object(Map::new()));
            if let Some(ajustes) = ajustes.as_object_mut() {
                let pendientes = ajustes.entry("pendingDeletions").or_insert_with(|| Value::Object(Map::new()));
                if let Some(pendientes) = pendientes.as_object_mut() {
                    pendientes.insert(google.to_owned(), ahora_utc().into());
                }
            }
        }
        self.marcar_cambio();
    }
}

fn fin_valido(datos: &DatosEvento) -> NaiveDateTime {
    if datos.fin > datos.inicio {
        datos.fin
    } else {
        datos.inicio + Duration::hours(1)
    }
}

fn descripcion(texto: &str) -> Value {
    let limpio = texto.trim();
    if limpio.is_empty() {
        Value::Null
    } else {
        limpio.into()
    }
}

/// `_markCalendarEventChanged`: los eventos de tareas no se marcan.
fn marcar_evento(evento: &mut EventoCalendario) {
    if evento.tarea_origen.is_none() {
        evento.extra.insert("localUpdatedAt".into(), ahora_utc().into());
    }
}

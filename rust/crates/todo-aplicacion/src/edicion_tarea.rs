//! Guardar el editor de tareas (`_saveTask` de `task_editor.dart`).

use std::collections::BTreeMap;

use chrono::NaiveDateTime;
use serde_json::{json, Value};
use todo_dominio::enumerados::{EstadoTarea, PrioridadTarea, TipoRecurrencia};
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Categoria;
use todo_dominio::tarea::Tarea;

use crate::tareas::nuevo_id;
use crate::Espacio;

/// Lo que se ha rellenado en el editor.
#[derive(Clone, Debug, PartialEq)]
pub struct DatosTarea {
    pub titulo: String,
    pub notas: String,
    pub categorias: Vec<String>,
    pub proyecto: Option<String>,
    pub programada: NaiveDateTime,
    pub prioridad: PrioridadTarea,
    pub recurrencia: TipoRecurrencia,
    pub intervalo: i64,
    /// Minutos antes y si es importante, ordenados de menor a mayor.
    pub avisos: Vec<(i64, bool)>,
    pub subtareas: Vec<String>,
    /// Interruptor de Google Calendar.
    pub sincronizar: bool,
}

/// Regla de aviso con el formato de `ReminderRule.toJson`.
pub fn aviso_json(minutos: i64, importante: bool) -> Value {
    json!({
        "triggerMode": "minutesBefore", "minutesBefore": minutos, "firesAtDayStart": false,
        "firesAtDayEnd": false, "deliveryMode": if importante { "important" } else { "normal" }, "enabled": true
    })
}

/// Google Calendar conectado en Ajustes (`isCalendarConnected`).
pub fn calendario_conectado(estado: &todo_dominio::estado::Estado) -> bool {
    estado.extra.get("calendarSettings").and_then(|c| c.get("connected")).and_then(Value::as_bool).unwrap_or(false)
}

/// Avisos activos de una tarea: minutos antes → importante.
/// `notificationSettings.defaultMinutesBeforeTask` (30 si no está o si
/// los datos son anteriores al esquema 4, como en Flutter).
pub fn minutos_aviso_por_defecto(estado: &todo_dominio::estado::Estado) -> i64 {
    if estado.version_esquema < 4 {
        return 30;
    }
    estado.extra.get("notificationSettings").and_then(|a| a.get("defaultMinutesBeforeTask")).and_then(Value::as_i64).unwrap_or(30)
}

pub fn avisos_activos(tarea: &Tarea) -> BTreeMap<i64, bool> {
    tarea
        .avisos
        .iter()
        .filter(|r| r.get("enabled").and_then(Value::as_bool).unwrap_or(true))
        .filter_map(|r| {
            let minutos = r.get("minutesBefore").and_then(Value::as_i64)?;
            Some((minutos, r.get("deliveryMode").and_then(Value::as_str) == Some("important")))
        })
        .collect()
}

fn notas(texto: &str) -> Option<String> {
    let limpio = texto.trim();
    (!limpio.is_empty()).then(|| limpio.to_owned())
}

impl DatosTarea {
    fn volcar(&self, tarea: &mut Tarea, categorias: Vec<String>) {
        tarea.titulo = self.titulo.trim().to_owned();
        tarea.descripcion = notas(&self.notas);
        tarea.categorias = categorias;
        tarea.proyectos = self.proyecto.iter().cloned().collect();
        tarea.programada = Some(FechaHora::local(self.programada));
        tarea.prioridad = self.prioridad;
        tarea.recurrencia = Tarea::nueva(String::new(), "", 0.0).recurrencia;
        tarea.recurrencia.tipo = self.recurrencia;
        tarea.recurrencia.intervalo = if self.recurrencia == TipoRecurrencia::Ninguna { 1 } else { self.intervalo };
        tarea.avisos = self.avisos.iter().map(|&(m, i)| aviso_json(m, i)).collect();
    }
}

impl Espacio {
    /// Categorías elegidas o, si no hay, «Otros» (que se crea si falta).
    fn categorias_efectivas(&mut self, elegidas: &[String]) -> Vec<String> {
        let mut limpias: Vec<String> = Vec::new();
        for id in elegidas.iter().filter(|id| !id.trim().is_empty()) {
            if !limpias.contains(id) {
                limpias.push(id.clone());
            }
        }
        if !limpias.is_empty() {
            return limpias;
        }
        if let Some(otros) = self.estado.categorias.iter().find(|c| c.nombre.to_lowercase() == "otros") {
            return vec![otros.id.clone()];
        }
        let otros = Categoria {
            id: nuevo_id("category"),
            nombre: "Otros".into(),
            descripcion: String::new(),
            color: 0xFFD8_D2CC,
            icono: 0xf83c,
            activa: true,
            extra: Default::default(),
        };
        let id = otros.id.clone();
        self.estado.categorias.push(otros);
        vec![id]
    }

    /// Nueva tarea (`createTask` + `replaceTaskSubtasks`). Devuelve su id.
    pub fn crear_tarea(&mut self, datos: &DatosTarea, padre: Option<&str>) -> String {
        let categorias = self.categorias_efectivas(&datos.categorias);
        let orden = self.siguiente_orden(padre);
        let mut tarea = Tarea::nueva(nuevo_id("task"), &datos.titulo, orden);
        datos.volcar(&mut tarea, categorias);
        tarea.tarea_padre = padre.map(str::to_owned);
        let id = tarea.id.clone();
        self.estado.tareas.push(tarea);
        if let Some(i) = padre.and_then(|p| self.indice(p)) {
            self.estado.tareas[i].subtareas.push(id.clone());
        }
        self.cambiar_subtareas(&id, &datos.subtareas);
        if datos.sincronizar && calendario_conectado(&self.estado) {
            self.google_marcar_tarea(&id);
        }
        id
    }

    /// `createTask` con solo título, descripción y fecha: sin categorías ni
    /// avisos (p. ej. «Avisarme ese día» de una obra que va a salir).
    pub fn crear_tarea_simple(&mut self, titulo: &str, descripcion: &str, programada: chrono::NaiveDateTime) -> String {
        let orden = self.siguiente_orden(None);
        let mut tarea = Tarea::nueva(nuevo_id("task"), titulo.trim(), orden);
        tarea.descripcion = notas(descripcion);
        tarea.programada = Some(FechaHora::local(programada));
        let id = tarea.id.clone();
        self.estado.tareas.push(tarea);
        id
    }

    /// Guarda los cambios de una tarea (`updateTask` + `replaceTaskSubtasks`).
    pub fn guardar_tarea(&mut self, id: &str, datos: &DatosTarea) {
        let categorias = self.categorias_efectivas(&datos.categorias);
        let Some(i) = self.indice(id) else { return };
        let tarea = &mut self.estado.tareas[i];
        datos.volcar(tarea, categorias);
        tarea.lista.clear();
        if tarea.rutina_pausada && !tarea.recurrencia.es_recurrente() {
            tarea.estado = EstadoTarea::Activa;
            tarea.rutina_pausada = false;
        }
        if !datos.sincronizar {
            tarea.enlace_calendario = None;
        }
        self.cambiar_subtareas(id, &datos.subtareas);
        if datos.sincronizar && calendario_conectado(&self.estado) {
            self.google_marcar_tarea(id);
        }
    }

    /// Tareas de una planta: solo se guardan la hora y los avisos.
    pub fn guardar_tarea_de_planta(&mut self, id: &str, hora: chrono::NaiveTime, avisos: &[(i64, bool)]) {
        let Some(i) = self.indice(id) else { return };
        let programada = self.estado.tareas[i].programada.as_ref().map(|p| p.en_local().date());
        let dia = programada.unwrap_or_else(|| self.dia_logico());
        let tarea = &mut self.estado.tareas[i];
        tarea.programada = Some(FechaHora::local(dia.and_time(hora)));
        tarea.avisos = avisos.iter().map(|&(m, imp)| aviso_json(m, imp)).collect();
        self.marcar_cambio();
    }

    /// Cambia las subtareas por estos títulos, conservando las primeras
    /// (`replaceTaskSubtasks`).
    pub fn cambiar_subtareas(&mut self, padre: &str, titulos: &[String]) {
        let Some(i_padre) = self.indice(padre) else {
            return;
        };
        let titulos: Vec<&str> = titulos.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).collect();
        let programada = self.estado.tareas[i_padre].programada.clone();
        let existentes: Vec<String> = self.subtareas(padre).iter().map(|t| t.id.clone()).collect();
        let mut conservadas = Vec::new();
        for (n, titulo) in titulos.iter().enumerate() {
            if let Some(id) = existentes.get(n) {
                if let Some(i) = self.indice(id) {
                    let sub = &mut self.estado.tareas[i];
                    sub.titulo = (*titulo).to_owned();
                    sub.programada = programada.clone();
                }
                conservadas.push(id.clone());
                continue;
            }
            let orden = self.siguiente_orden(Some(padre));
            let mut sub = Tarea::nueva(nuevo_id("task"), titulo, orden);
            sub.programada = programada.clone();
            sub.tarea_padre = Some(padre.to_owned());
            conservadas.push(sub.id.clone());
            self.estado.tareas.push(sub);
        }
        let quitadas: Vec<&String> = existentes.iter().skip(titulos.len()).collect();
        self.estado.tareas.retain(|t| !quitadas.contains(&&t.id) && !t.tarea_padre.as_ref().is_some_and(|p| quitadas.contains(&p)));
        if let Some(i) = self.indice(padre) {
            self.estado.tareas[i].lista.clear();
            self.estado.tareas[i].subtareas = conservadas;
        }
        self.marcar_cambio();
    }
}

#[cfg(test)]
#[path = "edicion_tarea_pruebas.rs"]
mod pruebas;

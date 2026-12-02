//! Sincronización con Google Calendar (`syncCalendar` y compañía de
//! `todo_workspace_calendario.dart`), sin red: qué hay que pedir, cómo se
//! aplica lo que llega de Google y qué hay que enviar. La red la hace la
//! interfaz en segundo plano con `todo_almacen::google`.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Duration, NaiveDateTime, Utc};
use serde_json::{json, Map, Value};
use todo_dominio::calendario::{DeltaRemoto, EventoCalendario};
use todo_dominio::fecha::FechaHora;

use crate::calendario::fin_evento;
use crate::Espacio;

/// Ventana que se lee entera (`_pullCalendarChanges`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lectura {
    pub sync_token: String,
    pub desde: NaiveDateTime,
    pub hasta: NaiveDateTime,
}

/// Correo de la cuenta y sus calendarios (id, nombre, principal).
pub type Conectado = (String, Vec<(String, String, bool)>);

/// Lo que hay que enviar a Google: borrados y eventos nuevos o editados.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Envio {
    pub borrados: Vec<String>,
    pub eventos: Vec<EventoCalendario>,
}

/// Una tarea enlazada que hay que crear o actualizar en Google.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TareaParaGoogle {
    pub id: String,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub inicio: NaiveDateTime,
    pub calendario: String,
    pub evento: Option<String>,
}

fn texto_utc(instante: DateTime<Utc>) -> String {
    instante.format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

fn instante(valor: Option<&Value>) -> Option<DateTime<Utc>> {
    valor.and_then(Value::as_str).and_then(FechaHora::leer).map(|f| f.instante())
}

fn google_id(evento: &EventoCalendario) -> Option<&str> {
    evento.extra.get("googleEventId").and_then(Value::as_str)
}

fn editado(evento: &EventoCalendario) -> Option<DateTime<Utc>> {
    instante(evento.extra.get("localUpdatedAt"))
}

impl Espacio {
    fn ahora_utc(&self) -> DateTime<Utc> {
        FechaHora::local(self.ahora()).instante()
    }

    fn ajustes_google(&self) -> Option<&Map<String, Value>> {
        self.estado.extra.get("calendarSettings").and_then(Value::as_object)
    }

    fn ajustes_google_mut(&mut self) -> &mut Map<String, Value> {
        let valor = self.estado.extra.entry("calendarSettings").or_insert_with(|| Value::Object(Map::new()));
        if !valor.is_object() {
            *valor = Value::Object(Map::new());
        }
        let Value::Object(mapa) = valor else { unreachable!("los ajustes son un objeto") };
        mapa
    }

    fn ajuste_texto(&self, campo: &str) -> String {
        self.ajustes_google().and_then(|a| a.get(campo)).and_then(Value::as_str).unwrap_or_default().to_owned()
    }

    pub fn google_activo(&self) -> bool {
        self.ajustes_google().and_then(|a| a.get("connected")).and_then(Value::as_bool).unwrap_or(false)
    }

    /// ID y secreto del cliente OAuth guardados en Ajustes.
    pub fn google_cliente(&self) -> (String, String) {
        (self.ajuste_texto("desktopClientId"), self.ajuste_texto("desktopClientSecret"))
    }

    pub fn google_error(&self) -> String {
        self.ajuste_texto("lastError")
    }

    /// Qué leer: los cambios desde el último `syncToken` o, cada dos meses,
    /// la ventana entera (30 días atrás y un año adelante).
    pub fn google_lectura(&self) -> Lectura {
        let hoy = self.dia_logico().and_time(chrono::NaiveTime::MIN);
        let ultima = instante(self.ajustes_google().and_then(|a| a.get("lastFullSyncAt")));
        let vieja = ultima.is_none_or(|u| (self.ahora_utc() - u).num_days() > 60);
        let sync_token = if vieja { String::new() } else { self.ajuste_texto("syncToken") };
        Lectura { sync_token, desde: hoy - Duration::days(30), hasta: hoy + Duration::days(365) }
    }

    /// `_applyRemoteCalendarChanges` y el nuevo `syncToken`.
    pub fn google_aplicar(&mut self, delta: &DeltaRemoto, lectura: &Lectura) {
        let ahora = self.ahora_utc();
        let vinculados: HashSet<String> = self
            .estado
            .tareas
            .iter()
            .filter_map(|t| t.enlace_calendario.as_ref()?.get("eventId")?.as_str().map(str::to_owned))
            .collect();
        let mut pendientes = self.borrados_pendientes();
        let mut vistos = HashSet::new();
        for cambio in &delta.cambios {
            vistos.insert(cambio.google_id.clone());
            let cambiado = cambio.actualizado.unwrap_or(ahora);
            if let Some(borrado) = pendientes.get(&cambio.google_id) {
                // Borrado en Todo: solo se anula si Google lo cambió después.
                if cambio.evento.is_none() || cambiado <= borrado.1 {
                    continue;
                }
                pendientes.remove(&cambio.google_id);
            }
            self.aplicar_cambio(&cambio.google_id, cambio.evento.as_ref(), cambiado, &vinculados);
        }
        if delta.completo {
            let (desde, hasta) = (lectura.desde, lectura.hasta);
            // Lo que Google ya no devuelve dentro de la ventana se borró allí.
            self.estado.eventos.retain(|e| {
                let fuera = google_id(e).is_some_and(|g| !vistos.contains(g)) && editado(e).is_none() && e.inicio.en_local() < hasta && fin_evento(e) > desde;
                !fuera
            });
        }
        let pendientes: Map<String, Value> = pendientes.into_iter().map(|(id, (texto, _))| (id, texto)).collect();
        let ajustes = self.ajustes_google_mut();
        ajustes.insert("pendingDeletions".into(), Value::Object(pendientes));
        ajustes.insert("syncToken".into(), delta.sync_token.clone().into());
        if delta.completo {
            ajustes.insert("lastFullSyncAt".into(), texto_utc(ahora).into());
        }
        self.marcar_cambio();
    }

    /// Borrados pendientes: id de Google → (texto guardado, instante).
    fn borrados_pendientes(&self) -> HashMap<String, (Value, DateTime<Utc>)> {
        let mapa = self.ajustes_google().and_then(|a| a.get("pendingDeletions")).and_then(Value::as_object);
        let ahora = self.ahora_utc();
        mapa.into_iter().flatten().map(|(id, v)| (id.clone(), (v.clone(), instante(Some(v)).unwrap_or(ahora)))).collect()
    }

    fn aplicar_cambio(&mut self, id: &str, remoto: Option<&EventoCalendario>, cambiado: DateTime<Utc>, vinculados: &HashSet<String>) {
        let indice = self.estado.eventos.iter().position(|e| google_id(e) == Some(id));
        let espejo = remoto.is_some_and(|r| r.tarea_origen.is_some() || vinculados.contains(id));
        let Some(remoto) = remoto.filter(|_| !espejo) else {
            // Borrado en Google o evento de una tarea (ya se ve como tarea).
            let Some(i) = indice else { return };
            if remoto.is_none() && editado(&self.estado.eventos[i]).is_some_and(|e| e > cambiado) {
                // Lo editado en Todo es más reciente: se vuelve a crear.
                self.estado.eventos[i].extra.insert("googleEventId".into(), Value::Null);
            } else {
                self.estado.eventos.remove(i);
            }
            return;
        };
        let Some(i) = indice else {
            self.estado.eventos.push(remoto.clone());
            return;
        };
        let local = &self.estado.eventos[i];
        let de_google = instante(remoto.extra.get("googleUpdatedAt")).unwrap_or(cambiado);
        if editado(local).is_none_or(|e| de_google > e) {
            let mut nuevo = remoto.clone();
            nuevo.id.clone_from(&local.id);
            self.estado.eventos[i] = nuevo;
        }
    }

    /// `_pushCalendarChanges`: qué enviar.
    pub fn google_envio(&self) -> Envio {
        let borrados = self.borrados_pendientes().into_keys().collect();
        let eventos = self.estado.eventos.iter().filter(|e| e.tarea_origen.is_none() && (google_id(e).is_none() || editado(e).is_some())).cloned().collect();
        Envio { borrados, eventos }
    }

    /// Hay algo por enviar a Google (para sincronizar tras un cambio).
    pub fn google_hay_envio(&self) -> bool {
        let envio = self.google_envio();
        !envio.borrados.is_empty() || !envio.eventos.is_empty() || !self.google_tareas_pendientes().is_empty()
    }

    pub fn google_borrado_hecho(&mut self, id: &str) {
        if let Some(Value::Object(pendientes)) = self.ajustes_google_mut().get_mut("pendingDeletions") {
            pendientes.remove(id);
        }
        self.marcar_cambio();
    }

    /// Evento enviado: queda enlazado. Si se volvió a editar mientras, la
    /// edición sigue pendiente.
    pub fn google_evento_subido(&mut self, enviado: &EventoCalendario, id: &str, actualizado: Option<DateTime<Utc>>) {
        let Some(actual) = self.estado.eventos.iter_mut().find(|e| e.id == enviado.id) else { return };
        let mismo = actual.extra.get("localUpdatedAt") == enviado.extra.get("localUpdatedAt");
        if mismo {
            *actual = enviado.clone();
            actual.extra.insert("localUpdatedAt".into(), Value::Null);
        }
        actual.extra.insert("googleEventId".into(), id.into());
        actual.extra.insert("googleUpdatedAt".into(), actualizado.map_or(Value::Null, |a| texto_utc(a).into()));
        self.marcar_cambio();
    }

    /// Fin de la sincronización: la hora (si se pudo leer de Google) y el
    /// primer error.
    pub fn google_terminar(&mut self, error: &str, leido: bool) {
        let ahora = texto_utc(self.ahora_utc());
        let ajustes = self.ajustes_google_mut();
        if leido {
            ajustes.insert("lastSyncAt".into(), ahora.into());
        }
        ajustes.insert("lastError".into(), error.into());
        self.marcar_cambio();
    }

    /// Guarda el cliente OAuth antes de conectar.
    pub fn google_poner_cliente(&mut self, id: &str, secreto: &str) {
        let ajustes = self.ajustes_google_mut();
        ajustes.insert("desktopClientId".into(), id.trim().into());
        ajustes.insert("desktopClientSecret".into(), secreto.trim().into());
        self.marcar_cambio();
    }

    /// Resultado de «Conectar con Google» (`connectCalendar`).
    pub fn google_resultado_conexion(&mut self, resultado: Result<Conectado, String>) {
        let ajustes = self.ajustes_google_mut();
        match resultado {
            Ok((correo, calendarios)) => {
                ajustes.insert("connected".into(), true.into());
                ajustes.insert("connectedEmail".into(), correo.into());
                ajustes.insert("lastError".into(), "".into());
                if let Some((id, nombre, _)) = calendarios.iter().find(|c| c.2).or(calendarios.first()) {
                    ajustes.insert("selectedCalendarId".into(), id.clone().into());
                    ajustes.insert("selectedCalendarName".into(), nombre.clone().into());
                }
            }
            Err(error) => {
                ajustes.insert("connected".into(), false.into());
                ajustes.insert("lastError".into(), error.into());
            }
        }
        self.marcar_cambio();
    }

    /// `disconnectCalendar`: se quitan los eventos de Google y se conservan
    /// los que solo están en Todo.
    pub fn google_desconectar(&mut self) {
        self.estado.eventos.retain(|e| google_id(e).is_none());
        let ajustes = self.ajustes_google_mut();
        for (campo, valor) in [("connected", json!(false)), ("connectedEmail", json!("")), ("lastError", json!("")), ("syncToken", json!("")), ("pendingDeletions", json!({}))] {
            ajustes.insert(campo.into(), valor);
        }
        self.marcar_cambio();
    }

    /// Tareas enlazadas a la espera de enviarse a Google.
    pub fn google_tareas_pendientes(&self) -> Vec<String> {
        let pendiente = |e: &Value| e.get("syncStatus").and_then(Value::as_str) == Some("pending");
        self.estado.tareas.iter().filter(|t| t.enlace_calendario.as_ref().is_some_and(pendiente)).map(|t| t.id.clone()).collect()
    }

    /// Marca una tarea para enviarla a Google (el interruptor del editor).
    pub fn google_marcar_tarea(&mut self, id: &str) {
        let calendario = self.ajuste_texto("selectedCalendarId");
        let Some(i) = self.indice(id) else { return };
        let enlace = self.estado.tareas[i].enlace_calendario.get_or_insert_with(|| json!({"provider": "google", "calendarId": calendario, "eventId": ""}));
        if let Some(mapa) = enlace.as_object_mut() {
            mapa.insert("syncStatus".into(), "pending".into());
        }
        self.marcar_cambio();
    }

    pub fn google_tarea(&self, id: &str) -> Option<TareaParaGoogle> {
        let tarea = self.estado.tarea(id)?;
        let enlace = tarea.enlace_calendario.as_ref();
        let texto = |c: &str| enlace.and_then(|e| e.get(c)).and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_owned);
        Some(TareaParaGoogle {
            id: tarea.id.clone(),
            titulo: tarea.titulo.clone(),
            descripcion: tarea.descripcion.clone(),
            inicio: tarea.programada.as_ref().map_or_else(|| self.ahora(), FechaHora::en_local),
            calendario: texto("calendarId").unwrap_or_else(|| self.ajuste_texto("selectedCalendarId")),
            evento: texto("eventId"),
        })
    }

    /// Resultado de enviar una tarea (`syncTaskToCalendar`).
    pub fn google_tarea_enviada(&mut self, id: &str, calendario: &str, resultado: Result<String, String>) {
        let ahora = texto_utc(self.ahora_utc());
        let error = resultado.as_ref().err().cloned().unwrap_or_default();
        if let Some(i) = self.indice(id) {
            let tarea = &mut self.estado.tareas[i];
            match resultado {
                Ok(evento) => {
                    tarea.enlace_calendario = Some(json!({"provider": "google", "calendarId": calendario, "eventId": evento, "syncStatus": "synced", "lastSyncedAt": ahora}));
                }
                Err(_) => {
                    if let Some(mapa) = tarea.enlace_calendario.as_mut().and_then(Value::as_object_mut) {
                        mapa.insert("syncStatus".into(), "error".into());
                    }
                }
            }
        }
        self.ajustes_google_mut().insert("lastError".into(), error.into());
        self.marcar_cambio();
    }
}

#[cfg(test)]
#[path = "calendario_google_pruebas.rs"]
mod pruebas;

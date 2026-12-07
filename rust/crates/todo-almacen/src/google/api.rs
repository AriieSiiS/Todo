//! Llamadas a la API de Google Calendar (`CalendarRestClient`). Solo se usa
//! el calendario principal.

use std::time::Duration;

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, Utc};
use serde_json::{json, Value};
use todo_dominio::calendario::{CambioRemoto, DeltaRemoto, EventoCalendario};
use todo_dominio::fecha::FechaHora;

use super::sesion::token;

const EVENTOS: &str = "https://www.googleapis.com/calendar/v3/calendars/primary/events";

/// Fallo al traer cambios: el `syncToken` caducó (410) u otro error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorTraer {
    TokenCaducado,
    Otro(String),
}

impl From<String> for ErrorTraer {
    fn from(texto: String) -> Self {
        Self::Otro(texto)
    }
}

fn agente() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build()
}

fn autorizada(peticion: ureq::Request, acceso: &str) -> ureq::Request {
    peticion.set("Authorization", &format!("Bearer {acceso}"))
}

/// Respuesta en JSON, o el código HTTP si falló (0 sin conexión).
fn enviar(peticion: ureq::Request, cuerpo: Option<&Value>) -> Result<Value, u16> {
    let respuesta = match cuerpo {
        Some(c) => peticion.send_json(c),
        None => peticion.call(),
    };
    match respuesta {
        Ok(r) => Ok(r.into_json().unwrap_or(Value::Null)),
        Err(ureq::Error::Status(codigo, _)) => Err(codigo),
        Err(_) => Err(0),
    }
}

fn sin_conexion(codigo: u16, texto: &str) -> String {
    if codigo == 0 {
        "No se pudo conectar con Google. Comprueba la conexión y vuelve a intentarlo.".to_owned()
    } else {
        texto.to_owned()
    }
}

pub(super) fn correo(acceso: &str) -> Result<String, String> {
    let datos = enviar(autorizada(agente().get("https://www.googleapis.com/oauth2/v2/userinfo"), acceso), None)
        .map_err(|c| sin_conexion(c, "No se pudo leer el perfil de Google."))?;
    Ok(datos.get("email").and_then(Value::as_str).unwrap_or_default().to_owned())
}

/// (id, nombre, principal) de cada calendario.
pub(super) fn calendarios(acceso: &str) -> Result<Vec<(String, String, bool)>, String> {
    let datos = enviar(autorizada(agente().get("https://www.googleapis.com/calendar/v3/users/me/calendarList"), acceso), None)
        .map_err(|c| sin_conexion(c, "No se pudieron leer los calendarios."))?;
    let lista = datos.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    let texto = |v: &Value, c: &str, d: &str| v.get(c).and_then(Value::as_str).unwrap_or(d).to_owned();
    Ok(lista.iter().map(|c| (texto(c, "id", "primary"), texto(c, "summary", "Principal"), c.get("primary") == Some(&Value::Bool(true)))).collect())
}

fn utc_texto(instante: DateTime<Utc>) -> String {
    instante.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn a_utc(local: NaiveDateTime) -> DateTime<Utc> {
    FechaHora::local(local).instante()
}

/// `start`/`end` de Google en hora local (`dateTime` o `date`).
fn momento(valor: Option<&Value>) -> Option<NaiveDateTime> {
    let valor = valor?;
    if let Some(texto) = valor.get("dateTime").and_then(Value::as_str) {
        return DateTime::parse_from_rfc3339(texto).ok().map(|d| d.with_timezone(&Local).naive_local());
    }
    let dia = NaiveDate::parse_from_str(valor.get("date")?.as_str()?, "%Y-%m-%d").ok()?;
    dia.and_hms_opt(0, 0, 0)
}

/// `_parseChange`.
fn cambio(item: &Value) -> Option<CambioRemoto> {
    let id = item.get("id").and_then(Value::as_str).filter(|i| !i.is_empty())?.to_owned();
    if item.get("eventType").and_then(Value::as_str) == Some("workingLocation") {
        return None;
    }
    let actualizado = item.get("updated").and_then(Value::as_str).and_then(|t| DateTime::parse_from_rfc3339(t).ok()).map(|d| d.with_timezone(&Utc));
    if item.get("status").and_then(Value::as_str) == Some("cancelled") {
        return Some(CambioRemoto { google_id: id, actualizado, evento: None });
    }
    let inicio = momento(item.get("start"))?;
    let fin = momento(item.get("end")).unwrap_or(inicio + chrono::Duration::hours(1));
    let titulo = item.get("summary").and_then(Value::as_str).filter(|t| !t.trim().is_empty()).unwrap_or("Evento sin título");
    let origen = item.get("extendedProperties").and_then(|e| e.get("private")).and_then(|p| p.get("todoTaskId")).cloned().unwrap_or(Value::Null);
    let evento = json!({
        "id": id, "calendarId": "primary", "title": titulo,
        "startAt": FechaHora::local(inicio).texto(), "endAt": FechaHora::local(fin).texto(),
        "description": item.get("description").cloned().unwrap_or(Value::Null),
        "originTaskId": origen, "googleEventId": id,
        "googleUpdatedAt": actualizado.map(utc_texto), "localUpdatedAt": null,
    });
    Some(CambioRemoto { google_id: id, actualizado, evento: serde_json::from_value(evento).ok() })
}

/// Lee los cambios desde `sync_token`; sin él, la ventana entre `desde` y
/// `hasta` entera (`pullChanges`).
pub fn traer(sync_token: &str, desde: NaiveDateTime, hasta: NaiveDateTime) -> Result<DeltaRemoto, ErrorTraer> {
    let acceso = token()?;
    let completo = sync_token.is_empty();
    let mut delta = DeltaRemoto { completo, ..DeltaRemoto::default() };
    let mut pagina: Option<String> = None;
    loop {
        let mut peticion = autorizada(agente().get(EVENTOS), &acceso).query("singleEvents", "true").query("maxResults", "250");
        peticion = if completo {
            peticion.query("timeMin", &utc_texto(a_utc(desde))).query("timeMax", &utc_texto(a_utc(hasta)))
        } else {
            peticion.query("syncToken", sync_token)
        };
        if let Some(p) = &pagina {
            peticion = peticion.query("pageToken", p);
        }
        let datos = match enviar(peticion, None) {
            Ok(d) => d,
            Err(410) => return Err(ErrorTraer::TokenCaducado),
            Err(c) => return Err(ErrorTraer::Otro(sin_conexion(c, "No se pudieron leer los eventos de Google Calendar."))),
        };
        delta.cambios.extend(datos.get("items").and_then(Value::as_array).into_iter().flatten().filter_map(cambio));
        if let Some(siguiente) = datos.get("nextSyncToken").and_then(Value::as_str) {
            siguiente.clone_into(&mut delta.sync_token);
        }
        pagina = datos.get("nextPageToken").and_then(Value::as_str).map(str::to_owned);
        if pagina.is_none() {
            return Ok(delta);
        }
    }
}

/// `_eventBody`: los de día completo van con `date`.
fn cuerpo(evento: &EventoCalendario) -> Value {
    let inicio = evento.inicio.en_local();
    let fin = evento.fin.as_ref().map_or(inicio + chrono::Duration::hours(1), FechaHora::en_local);
    let medianoche = |m: NaiveDateTime| m.time() == chrono::NaiveTime::MIN;
    let dia_completo = medianoche(inicio) && medianoche(fin) && (fin - inicio).num_hours() >= 23;
    let momento = |m: NaiveDateTime| {
        if dia_completo {
            json!({"date": m.format("%Y-%m-%d").to_string(), "dateTime": null})
        } else {
            json!({"dateTime": utc_texto(a_utc(m)), "date": null})
        }
    };
    json!({"summary": evento.titulo, "description": evento.descripcion.clone().unwrap_or_default(), "start": momento(inicio), "end": momento(fin)})
}

fn codificar(id: &str) -> String {
    id.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Crea el evento en Google o lo actualiza si ya está (`pushEvent`).
/// Devuelve su id de Google y su fecha de modificación.
pub fn subir_evento(evento: &EventoCalendario) -> Result<(String, Option<DateTime<Utc>>), String> {
    let acceso = token()?;
    let datos = cuerpo(evento);
    let previo = evento.extra.get("googleEventId").and_then(Value::as_str).map(str::to_owned);
    let mut respuesta = None;
    if let Some(id) = &previo {
        match enviar(autorizada(agente().request("PATCH", &format!("{EVENTOS}/{}", codificar(id))), &acceso), Some(&datos)) {
            // Si Google ya no lo tiene, se vuelve a crear.
            Err(404 | 410) => {}
            otra => respuesta = Some(otra),
        }
    }
    let respuesta = respuesta.unwrap_or_else(|| enviar(autorizada(agente().post(EVENTOS), &acceso), Some(&datos)));
    let datos = respuesta.map_err(|c| sin_conexion(c, &format!("Google Calendar rechazó el evento «{}» ({c}).", evento.titulo)))?;
    let id = datos.get("id").and_then(Value::as_str).map(str::to_owned).or(previo).unwrap_or_default();
    let actualizado = datos.get("updated").and_then(Value::as_str).and_then(|t| DateTime::parse_from_rfc3339(t).ok()).map(|d| d.with_timezone(&Utc));
    Ok((id, actualizado))
}

/// `deleteEvent`: si ya no existe, también vale.
pub fn borrar_evento(google_id: &str) -> Result<(), String> {
    let acceso = token()?;
    match enviar(autorizada(agente().delete(&format!("{EVENTOS}/{}", codificar(google_id))), &acceso), None) {
        Ok(_) | Err(404 | 410) => Ok(()),
        Err(c) => Err(sin_conexion(c, "No se pudo borrar el evento en Google Calendar.")),
    }
}

/// Tarea que se envía a Google (`upsertTaskEvent`).
pub struct TareaGoogle {
    pub id: String,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub inicio: DateTime<Utc>,
    pub calendario: String,
    /// Evento ya enlazado, si lo hay.
    pub evento: Option<String>,
}

/// Crea o actualiza el evento de una tarea. Devuelve el id del evento.
pub fn subir_tarea(tarea: &TareaGoogle) -> Result<String, String> {
    let acceso = token()?;
    let base = format!("https://www.googleapis.com/calendar/v3/calendars/{}/events", codificar(&tarea.calendario));
    let datos = json!({
        "summary": tarea.titulo, "description": tarea.descripcion.clone().unwrap_or_default(),
        "start": {"dateTime": utc_texto(tarea.inicio)}, "end": {"dateTime": utc_texto(tarea.inicio + chrono::Duration::hours(1))},
        "extendedProperties": {"private": {"todoTaskId": tarea.id}},
    });
    let peticion = match &tarea.evento {
        Some(id) => agente().request("PATCH", &format!("{base}/{id}")),
        None => agente().post(&base),
    };
    let respuesta = enviar(autorizada(peticion, &acceso), Some(&datos)).map_err(|c| sin_conexion(c, "No se pudo sincronizar la tarea con Google Calendar."))?;
    Ok(respuesta.get("id").and_then(Value::as_str).unwrap_or_default().to_owned())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cambios_de_google() {
        let item = json!({"id": "g1", "updated": "2026-11-26T10:00:00.123Z", "summary": " ", "start": {"date": "2026-11-27"}, "end": {"date": "2026-11-28"}});
        let c = cambio(&item).unwrap();
        let e = c.evento.unwrap();
        assert_eq!(e.titulo, "Evento sin título");
        assert_eq!(e.inicio.texto(), "2026-11-27T00:00:00.000");
        assert_eq!(e.extra.get("googleUpdatedAt"), Some(&json!("2026-11-26T10:00:00.123Z")));
        assert_eq!(cuerpo(&e)["start"]["date"], json!("2026-11-27"));
        let borrado = cambio(&json!({"id": "g2", "status": "cancelled"})).unwrap();
        assert!(borrado.evento.is_none());
        assert!(cambio(&json!({"id": "g3", "eventType": "workingLocation"})).is_none());
    }
}

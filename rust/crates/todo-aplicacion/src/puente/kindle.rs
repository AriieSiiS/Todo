//! Órdenes del Kindle (`kindle_workspace.dart` y `kindle_tasks.dart`):
//! agenda de siete días, libros y marcas de tareas hechas.

use std::collections::{HashMap, HashSet};

use chrono::{Duration, Local, NaiveDate, Timelike};
use serde_json::{json, Value};
use todo_dominio::agenda::se_repite_el_dia;
use todo_dominio::enumerados::{EstadoTarea, TipoBiblioteca};
use todo_dominio::fecha::{clave_dia, FechaHora};
use todo_dominio::tarea::Tarea;

use super::recibos::{self, Operacion, Previo};
use super::{huella, lectura, Argumentos, Rechazo, Respuesta, Resultado};
use crate::Espacio;

const LECTURA: &[&str] = &[
    "request_id",
    "document_id",
    "source_id",
    "sequence",
    "title",
    "author",
    "library_item_id",
    "observed_at",
    "progress",
    "page",
    "total_pages",
    "page_unit",
    "position",
    "chapter",
    "statistics",
    "quotes",
];

pub(super) fn campos(nombre: &str) -> Option<&'static [&'static str]> {
    match nombre {
        "get_kindle_agenda" => Some(&["start_date"]),
        "get_kindle_books" => Some(&[]),
        "complete_kindle_group" => Some(&["request_id", "root_task_id", "occurrence_date", "expected_version", "task_ids"]),
        "sync_kindle_book" => Some(LECTURA),
        _ => None,
    }
}

pub(super) fn ejecutar(espacio: &mut Espacio, nombre: &str, argumentos: &Argumentos) -> Resultado {
    match nombre {
        "get_kindle_books" => return Ok(Respuesta::lectura(libros(espacio))),
        "get_kindle_agenda" => return agenda_pedida(espacio, argumentos),
        _ => {}
    }
    let operacion = match recibos::buscar(espacio, nombre, argumentos, "El identificador de operación no es válido.")? {
        Previo::Repetida(cuerpo) => return Ok(Respuesta::lectura(cuerpo)),
        Previo::Nueva(operacion) => operacion,
    };
    if nombre == "complete_kindle_group" {
        completar_grupo(espacio, argumentos, operacion)
    } else {
        lectura::sincronizar(espacio, argumentos, operacion)
    }
}

/// `{"books": [...]}` con los libros de Biblioteca.
pub(super) fn libros(espacio: &Espacio) -> Value {
    let lista: Vec<Value> = espacio
        .estado
        .biblioteca
        .iter()
        .filter(|b| b.tipo == TipoBiblioteca::Libro)
        .map(|b| json!({"id": b.id, "title": b.titulo, "author": b.ficha.author.clone().unwrap_or_default()}))
        .collect();
    json!({"books": lista})
}

fn agenda_pedida(espacio: &Espacio, argumentos: &Argumentos) -> Resultado {
    let inicio = match argumentos.get("start_date") {
        None | Some(Value::Null) => espacio.dia_logico(),
        Some(Value::String(t)) if t.is_empty() => espacio.dia_logico(),
        Some(Value::String(t)) => {
            NaiveDate::parse_from_str(t, "%Y-%m-%d").ok().filter(|d| clave_dia(*d) == *t).ok_or_else(|| Rechazo::new("La fecha de la agenda no es válida."))?
        }
        Some(_) => return Err(Rechazo::new("La fecha de la agenda no es válida.")),
    };
    Ok(Respuesta::lectura(agenda(espacio, inicio)))
}

fn agenda(espacio: &Espacio, inicio: NaiveDate) -> Value {
    let ahora = Local::now();
    let fin = espacio.estado.ajustes_dia.fin_del_dia;
    let dia_valido = ahora.date_naive() + Duration::days(i64::from(ahora.hour() >= fin));
    let valido_hasta = dia_valido.and_hms_opt(fin, 0, 0).and_then(|m| m.and_local_timezone(Local).earliest()).map_or(0, |m| m.timestamp());
    let dias: Vec<Value> = (0..7)
        .map(|n| inicio + Duration::days(n))
        .map(|dia| {
            let clave = clave_dia(dia);
            let tareas: Vec<Value> = espacio.tareas_del_dia(dia).into_iter().map(|t| tarea_kindle(&espacio.estado.tareas, t, &clave)).collect();
            json!({"date": clave, "tasks": tareas})
        })
        .collect();
    json!({
        "protocol_version": 1,
        "logical_date": clave_dia(espacio.dia_logico()),
        "server_now": ahora.with_timezone(&chrono::Utc).format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string(),
        "server_epoch": ahora.timestamp(),
        "day_valid_until": valido_hasta,
        "utc_offset_minutes": ahora.offset().local_minus_utc() / 60,
        "day_ends_at_hour": fin,
        "manual_logical_date": espacio.agenda().dia_manual_activo(ahora.naive_local()).is_some(),
        "days": dias,
    })
}

/// La tarea y todas sus subtareas, en el orden de la lista (`_kindleFamily`).
fn familia<'a>(tareas: &'a [Tarea], raiz: &'a Tarea) -> Vec<&'a Tarea> {
    let mut familia = vec![raiz];
    let mut vistos: HashSet<&str> = HashSet::from([raiz.id.as_str()]);
    let mut i = 0;
    while i < familia.len() {
        let actual = familia[i];
        for hija in tareas.iter().filter(|t| t.tarea_padre.as_deref() == Some(actual.id.as_str())) {
            if vistos.insert(hija.id.as_str()) {
                familia.push(hija);
            }
        }
        i += 1;
    }
    familia
}

pub(super) fn a_json(tarea: &Tarea) -> Value {
    serde_json::to_value(tarea).unwrap_or(Value::Null)
}

fn version(tareas: &[Tarea], raiz: &Tarea, clave: &str) -> String {
    let mut lista = familia(tareas, raiz);
    lista.sort_by(|a, b| a.id.cmp(&b.id));
    let json: Vec<Value> = lista.into_iter().map(a_json).collect();
    huella(&json!({"tasks": json, "occurrence_date": clave}))
}

fn hecha(tarea: &Tarea, raiz: &Tarea, clave: &str) -> bool {
    if raiz.recurrencia.es_recurrente() || tarea.recurrencia.es_recurrente() {
        return tarea.ocurrencias_completadas.contains_key(clave);
    }
    tarea.estado == EstadoTarea::Completada
}

fn saltada(tarea: &Tarea, clave: &str) -> bool {
    tarea.ocurrencias_saltadas.iter().any(|c| c == clave)
}

struct Vista<'a> {
    raiz: &'a Tarea,
    clave: &'a str,
    familia: Vec<&'a Tarea>,
}

impl Vista<'_> {
    fn tarea(&self, tarea: &Tarea) -> Value {
        let bloqueada =
            tarea.estado == EstadoTarea::Archivada || tarea.enlace_calendario.is_some() || saltada(self.raiz, self.clave) || saltada(tarea, self.clave);
        let hijas: Vec<Value> = self.familia.iter().filter(|h| h.tarea_padre.as_deref() == Some(tarea.id.as_str())).map(|h| self.tarea(h)).collect();
        json!({
            "id": tarea.id,
            "title": tarea.titulo,
            "description": tarea.descripcion.clone().unwrap_or_default(),
            "scheduled_at": tarea.programada.as_ref().map(|f| f.texto().to_owned()).unwrap_or_default(),
            "priority": tarea.prioridad.texto(),
            "completed": hecha(tarea, self.raiz, self.clave),
            "blocked": bloqueada,
            "subtasks": hijas,
        })
    }
}

/// Tarea con su familia, versión y raíz (`_kindleTask`).
fn tarea_kindle(tareas: &[Tarea], raiz: &Tarea, clave: &str) -> Value {
    let vista = Vista { raiz, clave, familia: familia(tareas, raiz) };
    let mut valor = vista.tarea(raiz);
    if let Value::Object(mapa) = &mut valor {
        mapa.insert("task_version".into(), version(tareas, raiz, clave).into());
        mapa.insert("root_task_id".into(), raiz.id.clone().into());
    }
    valor
}

/// Lo que pide una marca de grupo, ya validado.
struct Marca {
    raiz: String,
    ids: Vec<String>,
    esperada: String,
    clave: String,
    dia: NaiveDate,
}

fn leer_marca(espacio: &Espacio, argumentos: &Argumentos) -> Result<Marca, Rechazo> {
    let clave = argumentos.get("occurrence_date").and_then(Value::as_str).unwrap_or_default();
    let dia = NaiveDate::parse_from_str(clave, "%Y-%m-%d")
        .ok()
        .filter(|d| clave_dia(*d) == clave && *d <= espacio.dia_logico())
        .ok_or_else(|| Rechazo::new("La fecha de la marca no es válida o es futura."))?;
    let ids: Option<Vec<String>> = argumentos.get("task_ids").and_then(Value::as_array).and_then(|l| l.iter().map(|v| v.as_str().map(str::to_owned)).collect());
    let ids = ids.filter(|l| !l.is_empty() && l.len() <= 200 && l.iter().collect::<HashSet<_>>().len() == l.len());
    let raiz = argumentos.get("root_task_id").and_then(Value::as_str);
    let esperada = argumentos.get("expected_version").and_then(Value::as_str);
    match (ids, raiz, esperada) {
        (Some(ids), Some(raiz), Some(esperada)) => Ok(Marca { raiz: raiz.to_owned(), ids, esperada: esperada.to_owned(), clave: clave.to_owned(), dia }),
        _ => Err(Rechazo::new("El grupo de tareas no es válido.")),
    }
}

fn completar_grupo(espacio: &mut Espacio, argumentos: &Argumentos, operacion: Operacion) -> Resultado {
    let marca = leer_marca(espacio, argumentos)?;
    let afectadas = match revisar(espacio, &marca) {
        Ok(afectadas) => afectadas,
        Err(motivo) => return Ok(Respuesta::lectura(conflicto(espacio, &marca, &motivo, argumentos))),
    };
    let ahora = espacio.ahora();
    let recurrente = espacio.estado.tarea(&marca.raiz).is_some_and(|r| r.recurrencia.es_recurrente());
    for (id, tarea_recurrente) in afectadas {
        if recurrente || tarea_recurrente {
            espacio.poner_ocurrencia(&id, &marca.clave, true, ahora);
        } else {
            espacio.poner_completada(&id, Some(FechaHora::local(ahora)));
        }
    }
    let cuerpo = json!({"status": "saved", "occurrence_date": marca.clave, "task_ids": marca.ids});
    Ok(recibos::terminar(espacio, operacion, cuerpo))
}

/// Las tareas que hay que marcar, o el motivo del conflicto.
fn revisar(espacio: &Espacio, marca: &Marca) -> Result<Vec<(String, bool)>, String> {
    let tareas = &espacio.estado.tareas;
    let raiz = espacio.estado.tarea(&marca.raiz).ok_or("La tarea principal ya no existe.")?;
    if raiz.es_subtarea() {
        return Err("La tarea principal ahora pertenece a otra familia. Revísala en Todo.".into());
    }
    let miembros: HashMap<&str, &Tarea> = familia(tareas, raiz).into_iter().map(|t| (t.id.as_str(), t)).collect();
    if marca.ids.iter().any(|id| !miembros.contains_key(id.as_str()) && espacio.estado.tarea(id).is_some()) {
        return Err("Las tareas ya no pertenecen a la misma familia. Revisa las marcas.".into());
    }
    let elegidas: Vec<&Tarea> = marca.ids.iter().filter_map(|id| miembros.get(id.as_str()).copied()).collect();
    if elegidas.len() != marca.ids.len() {
        return Err("Una tarea ya no pertenece al grupo. Revisa las marcas.".into());
    }
    let mut afectadas: Vec<&Tarea> = Vec::new();
    for tarea in &elegidas {
        for t in familia(tareas, tarea) {
            if !afectadas.iter().any(|a| a.id == t.id) {
                afectadas.push(t);
            }
        }
    }
    let bloqueada = |t: &Tarea| t.estado == EstadoTarea::Archivada || t.enlace_calendario.is_some() || saltada(t, &marca.clave);
    if bloqueada(raiz) || afectadas.iter().any(|t| bloqueada(t)) {
        return Err("La tarea está omitida, archivada o enlazada al calendario. Revísala en Todo.".into());
    }
    if elegidas.iter().all(|t| hecha(t, raiz, &marca.clave)) {
        return Ok(Vec::new());
    }
    comprobar_vigente(tareas, raiz, marca)?;
    Ok(afectadas.into_iter().filter(|t| !hecha(t, raiz, &marca.clave)).map(|t| (t.id.clone(), t.recurrencia.es_recurrente())).collect())
}

fn comprobar_vigente(tareas: &[Tarea], raiz: &Tarea, marca: &Marca) -> Result<(), String> {
    if marca.esperada != version(tareas, raiz, &marca.clave) {
        return Err("La tarea cambió desde la consulta. Revisa la versión actual.".into());
    }
    let corresponde =
        if raiz.recurrencia.es_recurrente() { se_repite_el_dia(raiz, marca.dia) } else { raiz.programada.as_ref().is_none_or(|f| f.dia() <= marca.dia) };
    if !corresponde {
        return Err("La tarea no corresponde a la fecha de la marca.".into());
    }
    Ok(())
}

fn conflicto(espacio: &Espacio, marca: &Marca, motivo: &str, argumentos: &Argumentos) -> Value {
    let actual = espacio.estado.tarea(&marca.raiz).map(|raiz| {
        let mut valor = tarea_kindle(&espacio.estado.tareas, raiz, &marca.clave);
        if let (true, Value::Object(mapa)) = (raiz.es_subtarea(), &mut valor) {
            mapa.insert("blocked".into(), true.into());
        }
        valor
    });
    json!({
        "status": "conflict",
        "error": motivo,
        "current": actual,
        "request_id": argumentos.get("request_id").cloned().unwrap_or(Value::Null),
        "savedLocally": false,
    })
}

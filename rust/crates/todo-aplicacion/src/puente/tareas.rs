//! Órdenes del MCP que cambian tareas: crear, editar, completar, mover y
//! borrar (`todo_workspace_agent.dart`).

use std::collections::BTreeSet;

use chrono::NaiveDateTime;
use serde_json::{json, Value};
use todo_dominio::enumerados::{EstadoTarea, PrioridadTarea, TipoRecurrencia};
use todo_dominio::fecha::{clave_dia, FechaHora};
use todo_dominio::tarea::Tarea;

use super::campos::{dia, momento, opcion, texto};
use super::consultas::{buscar_tarea, tarea_agente, version_tarea};
use super::recibos::{self, Operacion};
use super::{notas, Argumentos, Rechazo, Resultado};
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Lo que cambia una orden de tarea; `None` deja el valor como está.
struct Cambios {
    titulo: Option<String>,
    descripcion: Option<String>,
    programada: Option<NaiveDateTime>,
    prioridad: Option<PrioridadTarea>,
    categorias: Option<Vec<String>>,
    proyectos: Option<Vec<String>>,
}

pub(super) fn ejecutar(espacio: &mut Espacio, nombre: &str, argumentos: &Argumentos, operacion: Operacion) -> Resultado {
    let categorias = relacion(argumentos, "category_ids", espacio.estado.categorias.iter().map(|c| c.id.as_str()))?;
    if nombre.ends_with("_note") {
        return notas::ejecutar(espacio, nombre, argumentos, operacion, categorias);
    }
    let proyectos = relacion(argumentos, "project_ids", espacio.estado.proyectos.iter().map(|p| p.id.as_str()))?;
    let cambios = leer_cambios(argumentos, categorias, proyectos)?;
    if nombre == "create_task" {
        return crear(espacio, argumentos, cambios, operacion);
    }
    let id = revisar(espacio, argumentos)?;
    match nombre {
        "delete_task" => borrar(espacio, argumentos, &id, operacion),
        "update_task" => actualizar(espacio, argumentos, &id, cambios, operacion),
        "move_task_to_day" => mover(espacio, argumentos, &id, operacion),
        _ => completar(espacio, &id, operacion),
    }
}

/// Lista de ids existentes, sin repetir (`relation` en Dart).
fn relacion<'a>(argumentos: &Argumentos, campo: &str, existentes: impl Iterator<Item = &'a str>) -> Result<Option<Vec<String>>, Rechazo> {
    let Some(valor) = argumentos.get(campo) else { return Ok(None) };
    let existentes: Vec<&str> = existentes.collect();
    let lista: Option<Vec<&str>> = valor.as_array().and_then(|l| l.iter().map(|v| v.as_str().filter(|id| existentes.contains(id))).collect());
    let lista = lista.ok_or_else(|| Rechazo::new(format!("El campo {campo} contiene identificadores inexistentes.")))?;
    let mut unicos: Vec<String> = Vec::new();
    for id in lista {
        if !unicos.iter().any(|u| u == id) {
            unicos.push(id.to_owned());
        }
    }
    Ok(Some(unicos))
}

fn leer_cambios(argumentos: &Argumentos, categorias: Option<Vec<String>>, proyectos: Option<Vec<String>>) -> Result<Cambios, Rechazo> {
    let prioridad = match argumentos.contains_key("priority") {
        false => None,
        true => {
            let valor = texto(argumentos, "priority", true)?;
            Some(PrioridadTarea::TODOS.iter().copied().find(|p| p.texto() == valor).ok_or_else(|| Rechazo::new("La prioridad no es válida."))?)
        }
    };
    let titulo = argumentos.contains_key("title").then(|| texto(argumentos, "title", true)).transpose()?.map(|t| t.trim().to_owned());
    let descripcion = argumentos.contains_key("description").then(|| texto(argumentos, "description", false)).transpose()?.map(|t| t.trim().to_owned());
    let programada = argumentos.contains_key("scheduled_at").then(|| texto(argumentos, "scheduled_at", true).and_then(|t| momento(&t))).transpose()?;
    Ok(Cambios { titulo, descripcion, programada, prioridad, categorias, proyectos })
}

fn crear(espacio: &mut Espacio, argumentos: &Argumentos, cambios: Cambios, operacion: Operacion) -> Resultado {
    let titulo = cambios.titulo.ok_or_else(|| Rechazo::new("La tarea necesita un título."))?;
    let (tipo, intervalo, dias) = recurrencia(argumentos)?;
    let mut tarea = Tarea::nueva(nuevo_id("task"), &titulo, espacio.siguiente_orden(None));
    tarea.descripcion = cambios.descripcion.filter(|d| !d.is_empty());
    tarea.programada = cambios.programada.map(FechaHora::local);
    tarea.prioridad = cambios.prioridad.unwrap_or_default();
    tarea.categorias = cambios.categorias.unwrap_or_default();
    tarea.proyectos = cambios.proyectos.unwrap_or_default();
    tarea.recurrencia.tipo = tipo;
    tarea.recurrencia.intervalo = intervalo;
    tarea.recurrencia.dias_semana = dias;
    let id = tarea.id.clone();
    espacio.estado.tareas.push(tarea);
    Ok(terminar(espacio, operacion, "created", &id))
}

fn recurrencia(argumentos: &Argumentos) -> Result<(TipoRecurrencia, i64, Vec<i64>), Rechazo> {
    let tipo = texto(argumentos, "recurrence_type", false)?;
    let tipo = match tipo.as_str() {
        "" => TipoRecurrencia::Ninguna,
        t => TipoRecurrencia::TODOS.iter().copied().find(|r| r.texto() == t).ok_or_else(|| Rechazo::new("La recurrencia no es válida."))?,
    };
    let intervalo = match argumentos.get("recurrence_interval") {
        None | Some(Value::Null) => Some(1),
        Some(v) => v.as_i64().filter(|n| (1..=3650).contains(n)),
    };
    let dias: Option<Vec<i64>> = match argumentos.get("recurrence_weekdays") {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(v) => v.as_array().and_then(|l| l.iter().map(|d| d.as_i64().filter(|n| (1..=7).contains(n))).collect()),
    };
    match (intervalo, dias) {
        (Some(intervalo), Some(dias)) => Ok((tipo, intervalo, dias)),
        _ => Err(Rechazo::new("El intervalo o los días de recurrencia no son válidos.")),
    }
}

/// La tarea pedida, si sigue igual y se puede tocar desde fuera.
fn revisar(espacio: &Espacio, argumentos: &Argumentos) -> Result<String, Rechazo> {
    let tarea = buscar_tarea(espacio, argumentos)?;
    if texto(argumentos, "expected_version", true)? != version_tarea(espacio, tarea) {
        return Err(Rechazo::new("La tarea cambió desde la consulta. Vuelve a consultarla antes de modificarla."));
    }
    if tarea.enlace_calendario.is_some() {
        return Err(Rechazo::new("Las tareas enlazadas al calendario se editan desde Todo."));
    }
    if tarea.estado == EstadoTarea::Archivada {
        return Err(Rechazo::new("La tarea está archivada. Revísala desde Todo."));
    }
    Ok(tarea.id.clone())
}

fn borrar(espacio: &mut Espacio, argumentos: &Argumentos, id: &str, operacion: Operacion) -> Resultado {
    if argumentos.get("confirm") != Some(&Value::Bool(true)) {
        return Err(Rechazo::new("Confirma el borrado permanente de la tarea y sus subtareas."));
    }
    let mut ids: BTreeSet<String> = BTreeSet::from([id.to_owned()]);
    loop {
        let hijas: Vec<String> =
            espacio.estado.tareas.iter().filter(|t| t.tarea_padre.as_ref().is_some_and(|p| ids.contains(p))).map(|t| t.id.clone()).collect();
        let antes = ids.len();
        ids.extend(hijas);
        if ids.len() == antes {
            break;
        }
    }
    let afectadas: Vec<&Tarea> = espacio.estado.tareas.iter().filter(|t| ids.contains(&t.id)).collect();
    if afectadas.iter().any(|t| t.enlace_calendario.is_some() || t.estado == EstadoTarea::Archivada) {
        return Err(Rechazo::new("Revisa desde Todo las subtareas archivadas o enlazadas al calendario antes de borrar."));
    }
    let titulos: Vec<String> = afectadas.iter().map(|t| t.titulo.clone()).collect();
    espacio.estado.tareas.retain(|t| !ids.contains(&t.id));
    for tarea in &mut espacio.estado.tareas {
        tarea.subtareas.retain(|s| !ids.contains(s));
    }
    let borradas: Vec<String> = ids.into_iter().collect();
    Ok(recibos::terminar(espacio, operacion, json!({"deleted_ids": borradas, "deleted_titles": titulos})))
}

fn actualizar(espacio: &mut Espacio, argumentos: &Argumentos, id: &str, cambios: Cambios, operacion: Operacion) -> Resultado {
    let quitar = opcion(argumentos, "clear_scheduled_at", "La fecha no puede fijarse y eliminarse a la vez.")?;
    if quitar && cambios.programada.is_some() {
        return Err(Rechazo::new("La fecha no puede fijarse y eliminarse a la vez."));
    }
    if let Some(tarea) = espacio.estado.tareas.iter_mut().find(|t| t.id == id) {
        aplicar(tarea, cambios, quitar);
    }
    Ok(terminar(espacio, operacion, "task", id))
}

fn aplicar(tarea: &mut Tarea, cambios: Cambios, quitar_fecha: bool) {
    if let Some(titulo) = cambios.titulo {
        tarea.titulo = titulo;
    }
    if let Some(descripcion) = cambios.descripcion {
        tarea.descripcion = (!descripcion.is_empty()).then_some(descripcion);
    }
    if let Some(momento) = cambios.programada {
        tarea.programada = Some(FechaHora::local(momento));
    } else if quitar_fecha {
        tarea.programada = None;
    }
    if let Some(prioridad) = cambios.prioridad {
        tarea.prioridad = prioridad;
    }
    if let Some(categorias) = cambios.categorias {
        tarea.categorias = categorias;
    }
    if let Some(proyectos) = cambios.proyectos {
        tarea.proyectos = proyectos;
    }
}

/// Otro día, a la misma hora (`move_task_to_day`).
fn mover(espacio: &mut Espacio, argumentos: &Argumentos, id: &str, operacion: Operacion) -> Resultado {
    let destino = dia(&texto(argumentos, "date", true)?)?;
    let hoy = espacio.dia_logico().and_hms_opt(0, 0, 0).unwrap_or_default();
    if let Some(tarea) = espacio.estado.tareas.iter_mut().find(|t| t.id == id) {
        let antes = tarea.programada.as_ref().map_or(hoy, FechaHora::componentes);
        tarea.programada = Some(FechaHora::local(destino.and_time(antes.time())));
    }
    Ok(terminar(espacio, operacion, "task", id))
}

fn completar(espacio: &mut Espacio, id: &str, operacion: Operacion) -> Resultado {
    let clave = clave_dia(espacio.dia_logico());
    let ahora = espacio.ahora();
    if let Some(tarea) = espacio.estado.tarea(id) {
        if tarea.recurrencia.es_recurrente() || espacio.padre_recurrente(tarea).is_some() {
            if !tarea.ocurrencias_completadas.contains_key(&clave) {
                espacio.poner_ocurrencia(id, &clave, true, ahora);
            }
        } else if tarea.estado != EstadoTarea::Completada {
            espacio.completar_varias(&[id.to_owned()]);
        }
    }
    Ok(terminar(espacio, operacion, "task", id))
}

fn terminar(espacio: &mut Espacio, operacion: Operacion, clave: &str, id: &str) -> super::Respuesta {
    let tarea = espacio.estado.tarea(id).map(|t| tarea_agente(espacio, t)).unwrap_or_default();
    let mut cuerpo = serde_json::Map::new();
    cuerpo.insert(clave.to_owned(), tarea);
    recibos::terminar(espacio, operacion, Value::Object(cuerpo))
}

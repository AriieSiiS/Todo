//! Órdenes de consulta del MCP (`get_today`, `list_tasks`, `read_content`…)
//! y la versión de cada tarea que el MCP devuelve al modificarla.

use std::collections::HashSet;

use chrono::NaiveDate;
use serde_json::{json, Value};
use todo_dominio::agenda::se_repite_el_dia;
use todo_dominio::enumerados::{EstadoTarea, TipoRecurrencia};
use todo_dominio::fecha::clave_dia;
use todo_dominio::tarea::Tarea;

use super::campos::{dia, texto};
use super::kindle::a_json;
use super::{huella, Argumentos, Rechazo, SIN_STEAM};
use crate::Espacio;

const CAMPOS: &[(&str, &[&str])] = &[
    ("get_today", &[]),
    ("get_steam_link", &["item_id"]),
    ("link_steam_game", &["item_id", "appid", "request_id", "expected_version"]),
    ("list_tasks", &["status", "project_id", "category_id", "date"]),
    ("get_task", &["task_id"]),
    ("list_projects", &[]),
    ("list_categories", &[]),
    ("read_content", &["section"]),
    ("list_content_sections", &[]),
    ("delete_task", &["request_id", "task_id", "expected_version", "confirm"]),
    ("create_note", &["request_id", "content", "scheduled_for", "emoji", "is_pinned", "category_ids"]),
    (
        "update_note",
        &["request_id", "note_id", "expected_version", "content", "scheduled_for", "clear_scheduled_for", "emoji", "is_pinned", "category_ids", "status"],
    ),
    ("archive_note", &["request_id", "note_id", "expected_version"]),
    ("delete_note", &["request_id", "note_id", "expected_version", "confirm"]),
    (
        "create_task",
        &[
            "request_id",
            "title",
            "description",
            "scheduled_at",
            "priority",
            "category_ids",
            "project_ids",
            "recurrence_type",
            "recurrence_interval",
            "recurrence_weekdays",
        ],
    ),
    (
        "update_task",
        &["request_id", "task_id", "expected_version", "title", "description", "scheduled_at", "clear_scheduled_at", "priority", "category_ids", "project_ids"],
    ),
    ("complete_task", &["request_id", "task_id", "expected_version"]),
    ("move_task_to_day", &["request_id", "task_id", "expected_version", "date"]),
];

/// Colecciones que el MCP puede leer: (sección, clave del JSON, título).
const SECCIONES: [(&str, &str, &str); 12] = [
    ("notas", "notes", "Notas"),
    ("ropa", "wardrobeItems", "Ropa"),
    ("conjuntos", "wardrobeOutfits", "Conjuntos"),
    ("usos_ropa", "wardrobeWearLogs", "Usos de ropa"),
    ("planes_ropa", "wardrobePlanEntries", "Planes de ropa"),
    ("maletas", "wardrobePackingLists", "Maletas"),
    ("recetas", "recipes", "Recetas"),
    ("menus", "weeklyMenus", "Menús"),
    ("hogar", "householdItems", "Hogar"),
    ("compras", "shoppingItems", "Compras"),
    ("biblioteca", "libraryItems", "Biblioteca"),
    ("objetivos_biblioteca", "libraryGoals", "Objetivos de Biblioteca"),
];

pub(super) fn campos(nombre: &str) -> Option<&'static [&'static str]> {
    CAMPOS.iter().find(|(n, _)| *n == nombre).map(|(_, c)| *c).or_else(|| super::biblioteca::campos(nombre)).or_else(|| super::colecciones::campos(nombre))
}

/// La respuesta si la orden es una consulta; `None` si cambia datos.
pub(super) fn responder(espacio: &Espacio, nombre: &str, argumentos: &Argumentos) -> Result<Option<Value>, Rechazo> {
    let cuerpo = match nombre {
        "read_content" => json!({"items": contenido(espacio, &texto(argumentos, "section", true)?)?, "source": "app"}),
        "list_content_sections" => secciones(espacio),
        "get_steam_link" => return Err(Rechazo::new(SIN_STEAM)),
        "get_today" => {
            let hoy = espacio.dia_logico();
            let tareas: Vec<Value> = espacio.tareas_del_dia(hoy).into_iter().map(|t| tarea_agente(espacio, t)).collect();
            json!({"date": clave_dia(hoy), "tasks": tareas, "source": "app"})
        }
        "get_task" => json!({"task": tarea_agente(espacio, buscar_tarea(espacio, argumentos)?), "source": "app"}),
        "list_projects" => json!({"projects": serde_json::to_value(&espacio.estado.proyectos).unwrap_or_default(), "source": "app"}),
        "list_categories" => json!({"categories": serde_json::to_value(&espacio.estado.categorias).unwrap_or_default(), "source": "app"}),
        "list_tasks" => listar(espacio, argumentos)?,
        _ => return Ok(None),
    };
    Ok(Some(cuerpo))
}

pub(super) fn buscar_tarea<'a>(espacio: &'a Espacio, argumentos: &Argumentos) -> Result<&'a Tarea, Rechazo> {
    let id = texto(argumentos, "task_id", true)?;
    espacio.estado.tarea(&id).ok_or_else(|| Rechazo::new("La tarea ya no existe."))
}

fn contenido(espacio: &Espacio, seccion: &str) -> Result<Vec<Value>, Rechazo> {
    let clave = SECCIONES.iter().find(|s| s.0 == seccion).map(|s| s.1).ok_or_else(|| Rechazo::new("La colección no está disponible."))?;
    if seccion == "biblioteca" {
        return Ok(espacio.estado.biblioteca.iter().map(super::biblioteca::obra_agente).collect());
    }
    if seccion == "notas" {
        return Ok(espacio.estado.notas.iter().map(|n| nota_agente(&serde_json::to_value(n).unwrap_or_default())).collect());
    }
    let estado = serde_json::to_value(&espacio.estado).unwrap_or_default();
    Ok(estado.get(clave).and_then(Value::as_array).cloned().unwrap_or_default())
}

fn secciones(espacio: &Espacio) -> Value {
    let estado = serde_json::to_value(&espacio.estado).unwrap_or_default();
    let lista: Vec<Value> = SECCIONES
        .iter()
        .map(|(seccion, clave, titulo)| {
            let cuenta = estado.get(*clave).and_then(Value::as_array).map_or(0, Vec::len);
            json!({"section": seccion, "title": titulo, "count": cuenta})
        })
        .collect();
    json!({"sections": lista, "source": "app"})
}

/// La nota con su versión (`_agentNote`).
pub(super) fn nota_agente(nota: &Value) -> Value {
    let mut valor = nota.clone();
    if let Value::Object(mapa) = &mut valor {
        mapa.insert("note_version".into(), huella(nota).into());
    }
    valor
}

/// La tarea con su versión (`_agentTask`).
pub(super) fn tarea_agente(espacio: &Espacio, tarea: &Tarea) -> Value {
    let mut valor = a_json(tarea);
    if let Value::Object(mapa) = &mut valor {
        mapa.insert("task_version".into(), version_tarea(espacio, tarea).into());
    }
    valor
}

/// Huella de la tarea, sus antepasados y todos sus descendientes.
pub(super) fn version_tarea(espacio: &Espacio, tarea: &Tarea) -> String {
    let mut vistos: HashSet<&str> = HashSet::from([tarea.id.as_str()]);
    let mut relacionadas = vec![tarea];
    let mut antepasado = tarea;
    while let Some(padre) = antepasado.tarea_padre.as_deref().and_then(|id| espacio.estado.tarea(id)) {
        if !vistos.insert(padre.id.as_str()) {
            break;
        }
        relacionadas.push(padre);
        antepasado = padre;
    }
    let mut i = 0;
    while i < relacionadas.len() {
        let actual = relacionadas[i];
        for hija in espacio.estado.tareas.iter().filter(|t| t.tarea_padre.as_deref() == Some(actual.id.as_str())) {
            if vistos.insert(hija.id.as_str()) {
                relacionadas.push(hija);
            }
        }
        i += 1;
    }
    relacionadas.sort_by(|a, b| a.id.cmp(&b.id));
    let lista: Vec<Value> = relacionadas.into_iter().map(a_json).collect();
    huella(&json!({"tasks": lista, "logicalDate": clave_dia(espacio.dia_logico())}))
}

fn listar(espacio: &Espacio, argumentos: &Argumentos) -> Result<Value, Rechazo> {
    let estado = texto(argumentos, "status", false)?;
    if !estado.is_empty() && !["all", "active", "completed", "archived"].contains(&estado.as_str()) {
        return Err(Rechazo::new("El estado de la tarea no es válido."));
    }
    let proyecto = texto(argumentos, "project_id", false)?;
    let categoria = texto(argumentos, "category_id", false)?;
    let fecha = texto(argumentos, "date", false)?;
    let objetivo = match fecha.as_str() {
        "" => None,
        "today" => Some(espacio.dia_logico()),
        otra => Some(dia(otra)?),
    };
    let tareas: Vec<Value> = espacio
        .estado
        .tareas
        .iter()
        .filter(|t| estado.is_empty() || estado == "all" || t.estado.texto() == estado)
        .filter(|t| proyecto.is_empty() || t.proyectos.contains(&proyecto))
        .filter(|t| categoria.is_empty() || t.categorias.contains(&categoria))
        .filter(|t| objetivo.is_none_or(|d| coincide(espacio, t, d, fecha == "today")))
        .map(|t| tarea_agente(espacio, t))
        .collect();
    Ok(json!({"tasks": tareas, "source": "app"}))
}

/// `_agentMatchesDate`: si la tarea toca ese día (con atrasadas si es hoy).
fn coincide(espacio: &Espacio, tarea: &Tarea, dia: NaiveDate, atrasadas: bool) -> bool {
    if tarea.recurrencia.es_recurrente() {
        if tarea.estado == EstadoTarea::Activa && tarea.ocurrencia_resuelta(&clave_dia(dia)) {
            return false;
        }
        if dia != espacio.dia_logico() && tarea.recurrencia.tipo == TipoRecurrencia::Diaria {
            return false;
        }
        return se_repite_el_dia(tarea, dia);
    }
    match &tarea.programada {
        None => true,
        Some(f) => f.dia() == dia || (atrasadas && tarea.estado == EstadoTarea::Activa && f.dia() < dia),
    }
}

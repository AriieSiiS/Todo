//! Órdenes del MCP sobre notas: crear, editar, archivar y borrar.

use serde_json::{json, Value};
use todo_dominio::enumerados::EstadoNota;
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Nota;

use super::campos::{momento, opcion, texto};
use super::consultas::nota_agente;
use super::recibos::{self, Operacion};
use super::{huella, Argumentos, Rechazo, Resultado};
use crate::tareas::nuevo_id;
use crate::Espacio;

pub(super) fn ejecutar(espacio: &mut Espacio, nombre: &str, argumentos: &Argumentos, operacion: Operacion, categorias: Option<Vec<String>>) -> Resultado {
    let previa = if nombre == "create_note" { None } else { Some(revisar(espacio, argumentos)?) };
    if nombre == "delete_note" {
        return borrar(espacio, argumentos, previa.unwrap_or_default(), operacion);
    }
    let anterior = previa.and_then(|i| espacio.estado.notas.get(i));
    let ahora = FechaHora::local(espacio.ahora());
    let mut nota = anterior.cloned().unwrap_or_else(|| nueva(ahora.clone()));
    editar(&mut nota, argumentos, nombre == "archive_note")?;
    if let Some(categorias) = categorias {
        nota.categorias = categorias;
    }
    nota.actualizada = Some(ahora);
    let json = nota_agente(&serde_json::to_value(&nota).unwrap_or_default());
    match previa {
        Some(i) => espacio.estado.notas[i] = nota,
        None => espacio.estado.notas.insert(0, nota),
    }
    let clave = if nombre == "create_note" { "created" } else { "note" };
    let mut cuerpo = serde_json::Map::new();
    cuerpo.insert(clave.into(), json);
    Ok(recibos::terminar(espacio, operacion, Value::Object(cuerpo)))
}

fn nueva(ahora: FechaHora) -> Nota {
    Nota {
        id: nuevo_id("note"),
        contenido: String::new(),
        creada: ahora,
        estado: EstadoNota::Bandeja,
        programada: None,
        emoji: None,
        color: None,
        fijada: false,
        actualizada: None,
        categorias: Vec::new(),
        extra: Default::default(),
    }
}

/// Posición de la nota pedida, si sigue igual que cuando se consultó.
fn revisar(espacio: &Espacio, argumentos: &Argumentos) -> Result<usize, Rechazo> {
    let id = texto(argumentos, "note_id", true)?;
    let i = espacio.estado.notas.iter().position(|n| n.id == id).ok_or_else(|| Rechazo::new("La nota ya no existe."))?;
    let actual = huella(&serde_json::to_value(&espacio.estado.notas[i]).unwrap_or_default());
    if texto(argumentos, "expected_version", true)? != actual {
        return Err(Rechazo::new("La nota cambió desde la consulta. Vuelve a consultarla."));
    }
    Ok(i)
}

fn borrar(espacio: &mut Espacio, argumentos: &Argumentos, i: usize, operacion: Operacion) -> Resultado {
    if argumentos.get("confirm") != Some(&Value::Bool(true)) {
        return Err(Rechazo::new("Confirma el borrado permanente de la nota."));
    }
    let nota = espacio.estado.notas.remove(i);
    Ok(recibos::terminar(espacio, operacion, json!({"deleted_ids": [nota.id]})))
}

/// Aplica a la nota lo que piden los argumentos (con las comprobaciones de Dart).
fn editar(nota: &mut Nota, argumentos: &Argumentos, archivar: bool) -> Result<(), Rechazo> {
    if argumentos.contains_key("content") {
        nota.contenido = texto(argumentos, "content", true)?.trim().to_owned();
    }
    if nota.contenido.is_empty() {
        return Err(Rechazo::new("La nota necesita contenido."));
    }
    let quitar = opcion(argumentos, "clear_scheduled_for", "La fecha no puede fijarse y eliminarse a la vez.")?;
    if quitar && argumentos.contains_key("scheduled_for") {
        return Err(Rechazo::new("La fecha no puede fijarse y eliminarse a la vez."));
    }
    if argumentos.contains_key("scheduled_for") {
        nota.programada = Some(FechaHora::local(momento(&texto(argumentos, "scheduled_for", true)?)?));
    } else if quitar {
        nota.programada = None;
    }
    match argumentos.get("is_pinned") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(fijada)) => nota.fijada = *fijada,
        Some(_) => return Err(Rechazo::new("is_pinned debe ser booleano.")),
    }
    let estado = texto(argumentos, "status", false)?;
    if !estado.is_empty() && estado != "inbox" && estado != "archived" {
        return Err(Rechazo::new("El estado de la nota no es válido."));
    }
    if argumentos.contains_key("emoji") {
        nota.emoji = Some(texto(argumentos, "emoji", false)?);
    }
    if archivar || estado == "archived" {
        nota.estado = EstadoNota::Archivada;
    } else if estado == "inbox" {
        nota.estado = EstadoNota::Bandeja;
    }
    Ok(())
}

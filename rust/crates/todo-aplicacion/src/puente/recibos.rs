//! Recibos de operaciones (`agentOperationReceipts`): repetir una orden con
//! el mismo `request_id` devuelve el mismo resultado sin aplicarla dos veces.

use serde_json::{json, Map, Value};

use super::{huella, Argumentos, Rechazo, Respuesta};
use crate::Espacio;

const CLAVE: &str = "agentOperationReceipts";
const MAXIMO: usize = 10_000;

/// Orden nueva, con lo que se guardará en su recibo.
pub(super) struct Operacion {
    id: String,
    huella: String,
}

pub(super) enum Previo {
    Nueva(Operacion),
    /// Ya se hizo: su resultado guardado.
    Repetida(Value),
}

pub(super) fn id_valido(texto: &str) -> bool {
    (8..=128).contains(&texto.len()) && texto.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub(super) fn buscar(espacio: &Espacio, nombre: &str, argumentos: &Argumentos, error_id: &str) -> Result<Previo, Rechazo> {
    let id = argumentos.get("request_id").and_then(Value::as_str).filter(|t| id_valido(t)).ok_or_else(|| Rechazo::new(error_id))?;
    let huella = huella(&json!({"name": nombre, "arguments": Value::Object(argumentos.clone())}));
    let recibos = espacio.estado.extra.get(CLAVE).and_then(Value::as_object);
    if let Some(recibo) = recibos.and_then(|r| r.get(id)) {
        if recibo.get("fingerprint").and_then(Value::as_str) != Some(huella.as_str()) {
            return Err(Rechazo::new("request_id ya se utilizó para una operación diferente."));
        }
        return Ok(Previo::Repetida(recibo.get("result").cloned().unwrap_or(Value::Null)));
    }
    if recibos.map_or(0, Map::len) >= MAXIMO {
        return Err(Rechazo::new("El registro de operaciones está lleno. Revisa la conexión desde Todo."));
    }
    Ok(Previo::Nueva(Operacion { id: id.to_owned(), huella }))
}

/// Guarda el recibo y devuelve el resultado (`_finishAgentOperation`).
pub(super) fn terminar(espacio: &mut Espacio, operacion: Operacion, cuerpo: Value) -> Respuesta {
    let mut resultado = match cuerpo {
        Value::Object(mapa) => mapa,
        _ => Map::new(),
    };
    resultado.insert("request_id".into(), operacion.id.clone().into());
    resultado.insert("savedLocally".into(), true.into());
    resultado.insert("source".into(), "app".into());
    let resultado = Value::Object(resultado);
    mapa(espacio).insert(operacion.id, json!({"fingerprint": operacion.huella, "result": resultado.clone()}));
    espacio.marcar_cambio();
    Respuesta::cambio(resultado)
}

pub(super) fn mapa(espacio: &mut Espacio) -> &mut Map<String, Value> {
    let valor = espacio.estado.extra.entry(CLAVE).or_insert_with(|| Value::Object(Map::new()));
    if !valor.is_object() {
        *valor = Value::Object(Map::new());
    }
    let Value::Object(mapa) = valor else { unreachable!("los recibos son un objeto") };
    mapa
}

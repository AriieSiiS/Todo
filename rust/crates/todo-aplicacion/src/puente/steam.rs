//! Órdenes de Steam del MCP. La red y la clave van fuera, en segundo plano:
//! aquí solo se comprueban los argumentos y la ficha, y al enlazar se guarda
//! el recibo como en el resto de operaciones.

use serde_json::{json, Value};
use todo_dominio::enumerados::TipoBiblioteca;

use super::campos::{solo_estos, texto};
use super::recibos::{self, Operacion, Previo};
use super::{consultas, no_permitida, Argumentos, Rechazo, Respuesta, ID_MCP};
use crate::Espacio;

/// Lo que hay que hacer con Steam fuera de la interfaz.
pub enum Steam {
    /// `get_steam_games` o `get_steam_achievements`: no usan datos de Todo.
    Consulta,
    /// `get_steam_link` de esta ficha.
    Vinculo { ficha: String },
    /// `link_steam_game`.
    Enlazar(Enlace),
    /// `link_steam_game` repetido: su resultado guardado.
    Repetida(Value),
}

pub struct Enlace {
    pub ficha: String,
    pub titulo: String,
    pub app: u64,
    pub version: String,
    operacion: Operacion,
}

impl Enlace {
    /// Guarda el recibo con el vínculo nuevo.
    pub fn terminar(self, espacio: &mut Espacio, vinculo: Value) -> Respuesta {
        espacio.completar_enlaces_steam(&[(self.ficha.clone(), self.app)]);
        recibos::terminar(espacio, self.operacion, json!({"link": vinculo}))
    }
}

/// `None` si la orden no es de Steam.
pub fn preparar(espacio: &Espacio, nombre: &str, argumentos: &Argumentos) -> Option<Result<Steam, Rechazo>> {
    match nombre {
        "get_steam_games" | "get_steam_achievements" => Some(Ok(Steam::Consulta)),
        "get_steam_link" | "link_steam_game" => Some(con_ficha(espacio, nombre, argumentos)),
        _ => None,
    }
}

/// La ficha de juego de `item_id` (`steamItem`): su id y su título.
fn ficha_juego(espacio: &Espacio, argumentos: &Argumentos) -> Result<(String, String), Rechazo> {
    let id = texto(argumentos, "item_id", true)?;
    let obra = espacio.estado.biblioteca.iter().find(|e| e.id == id && e.tipo == TipoBiblioteca::Juego);
    let titulo = obra.ok_or_else(|| Rechazo::new("La ficha del juego ya no existe."))?.titulo.clone();
    Ok((id, titulo))
}

fn con_ficha(espacio: &Espacio, nombre: &str, argumentos: &Argumentos) -> Result<Steam, Rechazo> {
    solo_estos(argumentos, consultas::campos(nombre).unwrap_or_default(), &no_permitida().0)?;
    if nombre == "get_steam_link" {
        return Ok(Steam::Vinculo { ficha: ficha_juego(espacio, argumentos)?.0 });
    }
    texto(argumentos, "request_id", true)?;
    let operacion = match recibos::buscar(espacio, nombre, argumentos, ID_MCP)? {
        Previo::Repetida(cuerpo) => return Ok(Steam::Repetida(cuerpo)),
        Previo::Nueva(operacion) => operacion,
    };
    let (ficha, titulo) = ficha_juego(espacio, argumentos)?;
    let app = argumentos.get("appid").and_then(Value::as_u64).filter(|a| (1..=4_294_967_295).contains(a));
    let app = app.ok_or_else(|| Rechazo::new("El identificador del juego no es válido."))?;
    let version = texto(argumentos, "expected_version", true)?;
    Ok(Steam::Enlazar(Enlace { ficha, titulo, app, version, operacion }))
}

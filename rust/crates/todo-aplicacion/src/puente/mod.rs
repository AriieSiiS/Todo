//! Órdenes del puente local (`todo_workspace_agent.dart` y `KindleWorkspace`).
//!
//! Mientras Todo está abierto, el agente Kindle y el adaptador de ChatGPT no
//! tocan el archivo de datos: le piden los cambios a la app por el puente y
//! la app los aplica sobre su `Espacio`, como cualquier otro cambio.

mod biblioteca;
mod campos;
mod colecciones;
mod consultas;
mod huella;
mod kindle;
mod lectura;
mod notas;
mod recibos;
pub mod steam;
mod tareas;

use serde_json::{Map, Value};

use crate::Espacio;
pub use colecciones::Contexto;
pub use huella::huella;
use recibos::Previo;

/// Argumentos de una orden (`arguments`).
pub type Argumentos = Map<String, Value>;

/// Orden no válida: el puente responde 400 con este texto (`FormatException`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rechazo(pub String);

impl Rechazo {
    pub(crate) fn new(texto: impl Into<String>) -> Self {
        Self(texto.into())
    }
}

/// Respuesta de una orden y si cambió los datos (hay que guardarlos).
#[derive(Clone, Debug, PartialEq)]
pub struct Respuesta {
    pub cuerpo: Value,
    pub guardar: bool,
}

impl Respuesta {
    pub(crate) fn lectura(cuerpo: Value) -> Self {
        Self { cuerpo, guardar: false }
    }

    pub(crate) fn cambio(cuerpo: Value) -> Self {
        Self { cuerpo, guardar: true }
    }
}

pub type Resultado = Result<Respuesta, Rechazo>;

/// Las órdenes de Steam se preparan con [`steam::preparar`] y no llegan aquí.
const SIN_STEAM: &str = "Steam se atiende aparte en la versión nueva de Todo.";
pub(super) const ID_MCP: &str = "request_id debe tener entre 8 y 128 letras, cifras, guiones o guiones bajos.";

/// Ejecuta una orden del agente Kindle o del MCP (salvo las de Steam y
/// Colecciones, que necesitan la interfaz).
pub fn ejecutar(espacio: &mut Espacio, nombre: &str, argumentos: &Argumentos) -> Resultado {
    ejecutar_con(espacio, nombre, argumentos, None)
}

/// Como [`ejecutar`], con el catálogo de Colecciones si Todo está abierto.
pub fn ejecutar_con(espacio: &mut Espacio, nombre: &str, argumentos: &Argumentos, colecciones: Option<&Contexto>) -> Resultado {
    if nombre == "get_steam_games" || nombre == "get_steam_achievements" {
        return Err(Rechazo::new(SIN_STEAM));
    }
    if let Some(campos) = kindle::campos(nombre) {
        campos::solo_estos(argumentos, campos, "La operación Kindle no es válida.")?;
        return kindle::ejecutar(espacio, nombre, argumentos);
    }
    let campos = consultas::campos(nombre).ok_or_else(no_permitida)?;
    campos::solo_estos(argumentos, campos, &no_permitida().0)?;
    if let Some(cuerpo) = consultas::responder(espacio, nombre, argumentos)? {
        return Ok(Respuesta::lectura(cuerpo));
    }
    let de_colecciones = colecciones::campos(nombre).is_some();
    let colecciones = match (de_colecciones, colecciones) {
        (true, None) => return Err(colecciones::sin_catalogo()),
        (true, Some(cx)) if colecciones::es_consulta(nombre) => return Ok(Respuesta::lectura(colecciones::consultar(espacio, nombre, argumentos, cx)?)),
        (_, cx) => cx.filter(|_| de_colecciones),
    };
    campos::texto(argumentos, "request_id", true)?;
    let operacion = match recibos::buscar(espacio, nombre, argumentos, ID_MCP)? {
        Previo::Repetida(cuerpo) => return Ok(Respuesta::lectura(cuerpo)),
        Previo::Nueva(operacion) => operacion,
    };
    if nombre == "link_steam_game" {
        return Err(Rechazo::new(SIN_STEAM));
    }
    if let Some(cx) = colecciones {
        return colecciones::ejecutar(espacio, nombre, argumentos, operacion, cx);
    }
    if biblioteca::campos(nombre).is_some() {
        return biblioteca::ejecutar(espacio, nombre, argumentos, operacion);
    }
    tareas::ejecutar(espacio, nombre, argumentos, operacion)
}

pub(super) fn no_permitida() -> Rechazo {
    Rechazo::new("La herramienta o alguno de sus campos no está permitido.")
}

#[cfg(test)]
#[path = "pruebas.rs"]
mod pruebas;

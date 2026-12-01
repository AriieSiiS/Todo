//! Dominio de Todo: entidades del snapshot y reglas puras.
//!
//! Regla de compatibilidad: cada entidad guarda en `extra` los campos que no
//! conoce, para que leer y volver a escribir el JSON no pierda nada que haya
//! escrito otra versión de la app (Flutter, MCP en Python o el agente).

pub mod agenda;
pub mod avisos;
pub mod biblioteca;
pub mod calendario;
pub mod compras;
pub mod diario;
pub mod enumerados;
pub mod estado;
pub mod fecha;
pub mod gastos;
pub mod hogar;
pub mod miniaturas;
pub mod organizacion;
pub mod plantas;
pub mod recetas;
pub mod ropa;
pub mod tarea;
pub mod viajes;

pub use estado::Estado;

/// Campos que no se modelan, conservados tal cual.
pub type Extra = serde_json::Map<String, serde_json::Value>;

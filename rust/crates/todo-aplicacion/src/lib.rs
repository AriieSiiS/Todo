//! Casos de uso de Todo.
//!
//! `Espacio` envuelve el `Estado` y ofrece consultas (lo que muestran las
//! pantallas) y comandos (lo que cambia el usuario). Ningún comando escribe en
//! disco: quien lo llama entrega el estado nuevo al escritor único.

pub mod ajustes;
pub mod avisos;
pub mod biblioteca;
pub mod busqueda;
pub mod calendario;
pub mod calendario_cambios;
pub mod calendario_google;
pub mod categorias;
pub mod completadas;
pub mod compras;
#[cfg(test)]
mod compras_pruebas;
pub mod diario;
pub mod edicion_tarea;
pub mod espacio;
pub mod formato;
pub mod gastos;
#[cfg(test)]
mod gastos_pruebas;
pub mod hogar;
pub mod hoy;
pub mod menu;
pub mod miniaturas;
pub mod notas;
pub mod notas_cambios;
#[cfg(test)]
mod notas_pruebas;
pub mod plantas;
#[cfg(test)]
mod plantas_pruebas;
pub mod plantas_tareas;
pub mod proyectos;
pub mod puente;
pub mod recetas;
pub mod recetas_clasificador;
pub mod recetas_compra;
pub mod recetas_importar;
#[cfg(test)]
mod recetas_pruebas;
pub mod resumen;
pub mod ropa;
pub mod ropa_cambios;
pub mod ropa_lotes;
pub mod ropa_taxonomia;
pub mod tareas;
pub mod viajes;
pub mod wrapped;

pub use espacio::Espacio;

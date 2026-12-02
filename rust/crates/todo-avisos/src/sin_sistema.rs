//! Fuera de Windows no hay avisos del sistema (solo para compilar pruebas).

use std::path::Path;

use todo_dominio::avisos::PlanAviso;

pub struct Sistema;

const NO_DISPONIBLE: &str = "Las notificaciones no están disponibles en este dispositivo.";

impl Sistema {
    pub fn iniciar(_icono: &Path) -> Self {
        Self
    }

    pub fn mostrar(&self, _plan: &PlanAviso) -> Result<(), String> {
        Err(NO_DISPONIBLE.into())
    }

    pub fn programar(&self, _planes: &[PlanAviso]) -> Result<(), String> {
        Err(NO_DISPONIBLE.into())
    }
}

/// Sin Windows no hay identidad de proceso que poner.
pub fn identificar_proceso() {}

//! Estado de la aplicación y reloj inyectable.

use chrono::{Local, NaiveDateTime};
use todo_dominio::agenda::Agenda;
use todo_dominio::fecha::FechaHora;
use todo_dominio::Estado;

#[derive(Clone, Debug)]
pub struct Espacio {
    pub estado: Estado,
    /// Momento fijado para pruebas; `None` usa la hora del sistema.
    reloj_fijo: Option<NaiveDateTime>,
}

impl Espacio {
    pub fn new(estado: Estado) -> Self {
        Self { estado, reloj_fijo: None }
    }

    /// Espacio con la hora fijada (pruebas y capturas reproducibles).
    pub fn con_reloj(estado: Estado, ahora: NaiveDateTime) -> Self {
        Self { estado, reloj_fijo: Some(ahora) }
    }

    pub fn ahora(&self) -> NaiveDateTime {
        self.reloj_fijo.unwrap_or_else(|| Local::now().naive_local())
    }

    pub fn agenda(&self) -> Agenda<'_> {
        Agenda {
            ajustes: &self.estado.ajustes_dia,
            ahora: self.ahora(),
            dia_manual: self.estado.dia_manual.as_ref(),
            dia_manual_desde: self.estado.dia_manual_desde.as_ref(),
        }
    }

    /// Marca la hora de la última modificación, como hace Dart al guardar.
    pub fn marcar_cambio(&mut self) {
        self.estado.actualizado = Some(FechaHora::local(self.ahora()));
        self.estado.extra.insert("lastModifiedBy".into(), "todo-rust".into());
    }
}

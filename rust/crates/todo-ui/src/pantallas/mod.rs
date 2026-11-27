//! Una carpeta por sección. `Pantallas` guarda la vista de la sección actual.

mod hoy;
mod pendiente;

use gpui_kit::{AnyElement, AppContext, Context, Entity, IntoElement};
use todo_dominio::enumerados::Seccion;

use crate::datos::Datos;
use crate::shell::raiz::Raiz;

/// Vistas con estado propio. Al salir de una sección su vista se descarta,
/// como en Flutter, y al volver empieza de cero.
#[derive(Default)]
pub struct Pantallas {
    hoy: Option<Entity<hoy::PantallaHoy>>,
}

impl Pantallas {
    pub fn vista(&mut self, seccion: Seccion, datos: &Entity<Datos>, cx: &mut Context<Raiz>) -> AnyElement {
        if seccion != Seccion::Hoy {
            self.hoy = None;
        }
        match seccion {
            Seccion::Hoy => {
                let hoy = self.hoy.get_or_insert_with(|| cx.new(|cx| hoy::PantallaHoy::new(datos.clone(), cx)));
                hoy.clone().into_any_element()
            }
            _ => pendiente::Pendiente::new(seccion).into_any_element(),
        }
    }
}

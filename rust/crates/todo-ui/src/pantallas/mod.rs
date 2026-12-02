//! Una carpeta por sección. `Pantallas` guarda la vista de la sección actual.

mod ajustes;
pub(crate) mod biblioteca;
pub(crate) use biblioteca::catalogo_colecciones;
mod calendario;
mod categorias;
mod completadas;
mod diario;
mod enfoque;
mod gastos;
mod hogar;
mod hoy;
mod miniaturas;
mod notas;
mod plantas;
mod proyectos;
mod recetas;
pub(crate) mod ropa;
mod viajes;

use gpui_kit::{AnyElement, AnyView, AppContext, Context, Entity, IntoElement, Window};
use todo_dominio::enumerados::Seccion;

use crate::datos::Datos;
use crate::shell::raiz::Raiz;

/// Vista de la sección actual. Al salir de una sección su vista se
/// descarta, como en Flutter, y al volver empieza de cero.
#[derive(Default)]
pub struct Pantallas {
    actual: Option<(Seccion, AnyView)>,
}

impl Pantallas {
    pub fn vista(&mut self, seccion: Seccion, datos: &Entity<Datos>, window: &mut Window, cx: &mut Context<Raiz>) -> AnyElement {
        if let Some((s, vista)) = &self.actual {
            if *s == seccion {
                return vista.clone().into_any_element();
            }
        }
        let datos = datos.clone();
        let vista: Option<AnyView> = match seccion {
            Seccion::Hoy => Some(cx.new(|cx| hoy::PantallaHoy::new(datos, cx)).into()),
            Seccion::Categorias => Some(cx.new(|cx| categorias::PantallaCategorias::new(datos, window, cx)).into()),
            Seccion::Proyectos => Some(cx.new(|cx| proyectos::PantallaProyectos::new(datos, cx)).into()),
            Seccion::Calendario => Some(cx.new(|cx| calendario::PantallaCalendario::new(datos, cx)).into()),
            Seccion::Miniaturas => Some(cx.new(|cx| miniaturas::PantallaMiniaturas::new(datos, cx)).into()),
            Seccion::Hogar => Some(cx.new(|cx| hogar::PantallaHogar::new(datos, window, cx)).into()),
            Seccion::Ropa => Some(cx.new(|cx| ropa::PantallaRopa::new(datos, window, cx)).into()),
            Seccion::Ajustes => Some(cx.new(|cx| ajustes::PantallaAjustes::new(datos, cx)).into()),
            Seccion::Notas => Some(cx.new(|cx| notas::PantallaNotas::new(datos, window, cx)).into()),
            Seccion::Biblioteca => Some(cx.new(|cx| biblioteca::PantallaBiblioteca::new(datos, window, cx)).into()),
            Seccion::Diario => Some(cx.new(|cx| diario::PantallaDiario::new(datos, cx)).into()),
            Seccion::Viajes => Some(cx.new(|cx| viajes::PantallaViajes::new(datos, cx)).into()),
            Seccion::Plantas => Some(cx.new(|cx| plantas::PantallaPlantas::new(datos, window, cx)).into()),
            Seccion::Recetas => Some(cx.new(|cx| recetas::PantallaRecetas::new(datos, window, cx)).into()),
            Seccion::Gastos => Some(cx.new(|cx| gastos::PantallaGastos::new(datos, window, cx)).into()),
            Seccion::Completadas => Some(cx.new(|cx| completadas::PantallaCompletadas::new(datos, cx)).into()),
            _ => None,
        };
        self.actual = vista.clone().map(|v| (seccion, v));
        match vista {
            Some(v) => v.into_any_element(),
            // Solo Enfoque, que es un marcador sin estado.
            None => enfoque::Enfoque.into_any_element(),
        }
    }
}

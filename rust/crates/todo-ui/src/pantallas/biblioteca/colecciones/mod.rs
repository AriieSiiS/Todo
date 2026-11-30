//! Pestaña Colecciones de Biblioteca (`library_colecciones.dart`): las
//! sagas del catálogo en tarjetas por tipo, la vista de cada saga y la ficha
//! de sus obras.
//!
//! - `vista`: búsqueda, secciones plegables y tarjetas.
//! - `detalle`: la saga abierta, con sus apartados y portadas.
//! - `tarjeta_obra`: cada portada de la saga.
//! - `obra`: ficha de una obra del catálogo.
//! - `dialogos`: menús y confirmaciones.
//! - `portada`: la portada de la tarjeta de una saga.

mod arrastre;
mod detalle;
mod dialogos;
mod obra;
mod portada;
mod tarjeta_obra;
mod vista;

use std::sync::LazyLock;

use gpui_kit::{AppContext, Context, Entity, Window};
use todo_aplicacion::biblioteca::colecciones::{Catalogo, Portadas};
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::{Ancla, Medida};
use todo_ui_kit::Tema;

use super::PantallaBiblioteca;
use crate::datos::Datos;

pub use detalle::Detalle;
pub use dialogos::capas;
pub use vista::vista;

/// El catálogo, leído una vez de `assets/colecciones/colecciones.json`.
static CATALOGO: LazyLock<Catalogo> =
    LazyLock::new(|| Catalogo::desde_json(&std::fs::read_to_string(todo_almacen::rutas::recurso("assets/colecciones/colecciones.json")).unwrap_or_default()));

pub fn catalogo() -> &'static Catalogo {
    &CATALOGO
}

/// Copia las portadas a `Todo-rust\library_covers`.
pub struct CopiaPortadas;

fn bytes(origen: &str) -> Option<Vec<u8>> {
    let ruta = if origen.starts_with("assets/") { todo_almacen::rutas::recurso(origen) } else { std::path::PathBuf::from(origen) };
    std::fs::read(ruta).ok()
}

impl Portadas for CopiaPortadas {
    fn copiar(&self, origen: &str) -> Option<String> {
        let ruta = todo_almacen::imagenes::guardar_portada(&bytes(origen)?).ok()?;
        Some(ruta.to_string_lossy().into_owned())
    }

    fn copiar_con_nombre(&self, origen: &str, nombre: &str) -> Option<String> {
        let ruta = todo_almacen::imagenes::guardar_portada_con_nombre(&bytes(origen)?, nombre).ok()?;
        Some(ruta.to_string_lossy().into_owned())
    }
}

/// Lo abierto en la pestaña.
pub struct EstadoColecciones {
    pub busqueda: Entity<Campo>,
    /// Clic derecho sobre una tarjeta: la colección y dónde.
    pub menu: Option<(String, Ancla)>,
    /// Colección que se va a borrar (falta confirmarlo).
    pub borrar: Option<String>,
    /// Colección cuya portada se elige, y el error al importar.
    pub portada: Option<(String, Option<String>)>,
    pub detalle: Option<Detalle>,
    pub medida: Medida,
}

impl EstadoColecciones {
    /// Al abrir Biblioteca enlaza las fichas con el catálogo y quita las
    /// sagas que ya no existen (`initState` de `library_page.dart`).
    pub fn new(datos: &Entity<Datos>, window: &mut Window, cx: &mut Context<PantallaBiblioteca>) -> Self {
        datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| {
                catalogo().enlazar(e);
                catalogo().disolver_sin_obras(e);
            });
        });
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).pista("Buscar saga u obra"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self { busqueda, menu: None, borrar: None, portada: None, detalle: None, medida: Medida::default() }
    }
}

impl PantallaBiblioteca {
    /// `_abrirColeccion`.
    /// Abre la saga desde la pestaña: con un tipo elegido, solo sus obras de
    /// ese tipo (`_coleccionDeTipo`).
    pub(super) fn abrir_coleccion(&mut self, id: &str, cx: &mut Context<Self>) {
        let tipo = self.filtros[0].tipo;
        self.abrir_saga(id, tipo, cx);
    }

    fn abrir_saga(&mut self, id: &str, tipo: Option<TipoBiblioteca>, cx: &mut Context<Self>) {
        self.colecciones.menu = None;
        self.colecciones.detalle = Some(Detalle::new(id, tipo));
        cx.notify();
    }

    /// Abre la colección de una saga o universo (la chapa de una ficha), si
    /// existe y sigue vigente.
    pub(super) fn abrir_coleccion_de(&mut self, nombre: &str, cx: &mut Context<Self>) {
        let Some(c) = catalogo().por_nombre(nombre) else { return };
        if catalogo().vigente(&self.datos.read(cx).espacio, c) {
            // La saga se abre en lugar de la ficha o la lista desde la que se
            // pulsó (Flutter la apilaba encima).
            self.ficha = None;
            self.lista_tipo = None;
            let id = c.id.clone();
            self.abrir_saga(&id, None, cx);
        }
    }

    fn con_colecciones(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut EstadoColecciones)) {
        cambio(&mut self.colecciones);
        cx.notify();
    }

    /// Pone el estado de varias obras (o de una) en la Biblioteca.
    fn poner_estado_obras(&mut self, obras: &[ElementoBiblioteca], estado: EstadoBiblioteca, cx: &mut Context<Self>) {
        self.cambiar(cx, |e: &mut Espacio| {
            for obra in obras {
                catalogo().poner_estado(e, obra, estado, &CopiaPortadas);
            }
        });
    }
}

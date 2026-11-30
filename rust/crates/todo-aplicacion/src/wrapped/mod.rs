//! Resúmenes anuales de Biblioteca al estilo de las historias animadas
//! (`lib/application/wrapped`). Cada tipo se publica al llegar su fecha
//! (por defecto el 31 de diciembre) y se avisa dentro de la app.

pub mod cifras;
pub mod general;
pub mod juegos;
pub mod libros;
pub mod modelo;
pub mod obras;
pub mod pantalla;
pub mod textos;

#[cfg(test)]
mod pruebas;

pub use modelo::{Ajustes, AjustesTipo, EstadoWrapped, Tipo};

use std::collections::BTreeSet;

use chrono::Datelike;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};

use crate::biblioteca::estadisticas::fuentes;

/// ¿Entra esta obra en el Wrapped de `tipo`?
pub fn es_del_tipo(tipo: Tipo, e: &ElementoBiblioteca) -> bool {
    match tipo {
        Tipo::Libros => e.tipo == TipoBiblioteca::Libro,
        Tipo::Pantalla => e.tipo == TipoBiblioteca::PeliSerie,
        Tipo::Juegos => e.tipo == TipoBiblioteca::Juego,
        Tipo::General => true,
    }
}

/// Años con algo que contar de un tipo (obras terminadas o lectura en el
/// Kindle), del más reciente al más antiguo.
pub fn anios_con_datos(tipo: Tipo, biblioteca: &[ElementoBiblioteca]) -> Vec<i32> {
    let mut anios = BTreeSet::new();
    for e in biblioteca.iter().filter(|e| es_del_tipo(tipo, e)) {
        if e.estado == EstadoBiblioteca::Completado {
            anios.extend(e.anio());
        }
        if e.tipo == TipoBiblioteca::Libro {
            let periodos = fuentes(e).into_iter().flat_map(|f| f.periodos);
            anios.extend(periodos.filter(|p| p.segundos > 0).map(|p| p.local().year()));
        }
    }
    anios.into_iter().rev().collect()
}

/// ¿Tiene ese año algo que contar?
pub fn hay_datos(tipo: Tipo, anio: i32, biblioteca: &[ElementoBiblioteca]) -> bool {
    biblioteca.iter().filter(|e| es_del_tipo(tipo, e)).any(|e| {
        (e.estado == EstadoBiblioteca::Completado && e.anio() == Some(anio))
            || (e.tipo == TipoBiblioteca::Libro && fuentes(e).iter().any(|f| f.periodos.iter().any(|p| p.segundos > 0 && p.local().year() == anio)))
    })
}

/// El resumen de cualquier tipo.
#[derive(Clone, Debug)]
pub enum Resumen<'a> {
    Libros(libros::ResumenLibros<'a>),
    Pantalla(pantalla::ResumenPantalla<'a>),
    Juegos(juegos::ResumenJuegos<'a>),
    General(Box<general::ResumenGeneral<'a>>),
}

impl<'a> Resumen<'a> {
    pub fn calcular(tipo: Tipo, entrada: obras::Entrada<'a>, steam: &juegos::DatosSteam, ajustes: &Ajustes) -> Self {
        let propios = ajustes.para(tipo, entrada.anio);
        match tipo {
            Tipo::Libros => Resumen::Libros(libros::ResumenLibros::calcular(entrada, propios)),
            Tipo::Pantalla => Resumen::Pantalla(pantalla::ResumenPantalla::calcular(entrada, propios)),
            Tipo::Juegos => Resumen::Juegos(juegos::ResumenJuegos::calcular(entrada, steam, propios)),
            Tipo::General => Resumen::General(Box::new(general::ResumenGeneral::calcular(entrada, steam, ajustes))),
        }
    }

    pub fn comun(&self) -> &obras::Comun<'a> {
        match self {
            Resumen::Libros(r) => &r.comun,
            Resumen::Pantalla(r) => &r.comun,
            Resumen::Juegos(r) => &r.comun,
            Resumen::General(r) => &r.comun,
        }
    }

    pub fn tipo(&self) -> Tipo {
        match self {
            Resumen::Libros(_) => Tipo::Libros,
            Resumen::Pantalla(_) => Tipo::Pantalla,
            Resumen::Juegos(_) => Tipo::Juegos,
            Resumen::General(_) => Tipo::General,
        }
    }

    pub fn hay_datos(&self) -> bool {
        match self {
            Resumen::Libros(r) => r.hay_datos(),
            Resumen::Pantalla(r) => r.hay_datos(),
            Resumen::Juegos(r) => r.hay_datos(),
            Resumen::General(r) => r.hay_datos(),
        }
    }
}

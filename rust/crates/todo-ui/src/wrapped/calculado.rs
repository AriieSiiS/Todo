//! El resumen del año y el del anterior, junto con los datos de los que
//! toman prestado (`prepararWrapped`). Se calcula en segundo plano y las
//! diapositivas lo comparten.

use self_cell::self_cell;
use todo_aplicacion::biblioteca::colecciones::Catalogo;
use todo_aplicacion::wrapped::juegos::DatosSteam;
use todo_aplicacion::wrapped::obras::Entrada;
use todo_aplicacion::wrapped::{Ajustes, Resumen, Tipo};
use todo_dominio::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};

/// Copia de lo que necesita el cálculo.
pub struct Fuente {
    pub tipo: Tipo,
    pub anio: i32,
    pub biblioteca: Vec<ElementoBiblioteca>,
    pub propositos: Vec<PropositoBiblioteca>,
    pub catalogo: &'static Catalogo,
    pub steam: DatosSteam,
    pub ajustes: Ajustes,
}

pub struct Par<'a> {
    pub actual: Resumen<'a>,
    pub anterior: Resumen<'a>,
}

self_cell!(
    pub struct Calculado {
        owner: Fuente,
        #[covariant]
        dependent: Par,
    }
);

impl Calculado {
    pub fn calcular(fuente: Fuente) -> Self {
        Calculado::new(fuente, |f| {
            let entrada = |anio| Entrada { biblioteca: &f.biblioteca, propositos: &f.propositos, catalogo: f.catalogo, anio };
            Par {
                actual: Resumen::calcular(f.tipo, entrada(f.anio), &f.steam, &f.ajustes),
                anterior: Resumen::calcular(f.tipo, entrada(f.anio - 1), &f.steam, &f.ajustes),
            }
        })
    }

    pub fn resumen(&self) -> &Resumen<'_> {
        &self.borrow_dependent().actual
    }

    pub fn anterior(&self) -> &Resumen<'_> {
        &self.borrow_dependent().anterior
    }
}

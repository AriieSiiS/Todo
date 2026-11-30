//! Datos del Wrapped general (`resumen_general.dart`): reúne los tres
//! resúmenes y calcula lo común sobre todas las obras juntas.

use std::collections::HashSet;

use todo_dominio::enumerados::TipoBiblioteca;

use super::juegos::{DatosSteam, ResumenJuegos};
use super::libros::ResumenLibros;
use super::modelo::{normalizar, Ajustes, AjustesTipo, Tipo};
use super::obras::{dia_terminado, obras_de, Comun, Criterio, Entrada, Obra};
use super::pantalla::ResumenPantalla;

/// Universo o saga que aparece en varios tipos de obra del año.
#[derive(Clone, Debug)]
pub struct UniversoCruzado<'a> {
    pub nombre: String,
    pub obras: Vec<Obra<'a>>,
}

impl UniversoCruzado<'_> {
    pub fn tipos(&self) -> Vec<TipoBiblioteca> {
        let mut tipos: Vec<TipoBiblioteca> = Vec::new();
        for o in &self.obras {
            if !tipos.contains(&o.tipo) {
                tipos.push(o.tipo);
            }
        }
        tipos
    }
}

#[derive(Clone, Debug, Default)]
pub struct ResumenGeneral<'a> {
    pub comun: Comun<'a>,
    pub libros: ResumenLibros<'a>,
    pub pantalla: ResumenPantalla<'a>,
    pub juegos: ResumenJuegos<'a>,
    pub universos: Vec<UniversoCruzado<'a>>,
    /// Días distintos en los que se terminó algo.
    pub dias_con_final: usize,
}

struct Mezcla<'r, 'a> {
    libros: &'r ResumenLibros<'a>,
    pantalla: &'r ResumenPantalla<'a>,
    juegos: &'r ResumenJuegos<'a>,
}

impl<'a> Criterio<'a> for Mezcla<'_, 'a> {
    fn peso(&self, obra: Obra<'a>) -> i64 {
        match obra.tipo {
            TipoBiblioteca::Libro => self.libros.criterio().peso(obra),
            TipoBiblioteca::PeliSerie => self.pantalla.criterio().peso(obra),
            TipoBiblioteca::Juego => self.juegos.criterio().peso(obra),
        }
    }

    fn creador(&self, obra: Obra<'a>) -> Option<&'a str> {
        match obra.tipo {
            TipoBiblioteca::Libro => obra.ficha.author.as_deref(),
            TipoBiblioteca::PeliSerie => obra.ficha.creador.as_deref(),
            TipoBiblioteca::Juego => obra.ficha.developer.as_deref(),
        }
    }
}

impl<'a> ResumenGeneral<'a> {
    pub fn calcular(entrada: Entrada<'a>, steam: &DatosSteam, todos: &Ajustes) -> Self {
        let anio = entrada.anio;
        let general = todos.para(Tipo::General, anio);
        // Lo que se excluye en el general vale para los tres resúmenes.
        let con = |t: Tipo| {
            let propio = todos.para(t, anio);
            let mut excluir = propio.excluir.clone();
            excluir.extend(general.excluir.iter().filter(|e| !propio.excluir.contains(e)).cloned());
            AjustesTipo { portada: propio.portada, destacado: propio.destacado, excluir, ..AjustesTipo::default() }
        };
        let obras = obras_de(entrada.biblioteca, |_| true, &general);
        let mut r = ResumenGeneral {
            libros: ResumenLibros::calcular(entrada, con(Tipo::Libros)),
            pantalla: ResumenPantalla::calcular(entrada, con(Tipo::Pantalla)),
            juegos: ResumenJuegos::calcular(entrada, steam, con(Tipo::Juegos)),
            comun: Comun::nuevo(anio, general, &obras),
            ..Self::default()
        };
        let mezcla = Mezcla { libros: &r.libros, pantalla: &r.pantalla, juegos: &r.juegos };
        r.comun.completar(entrada, &obras, |_| true, &mezcla);
        r.calcular_universos();
        r.dias_con_final = r.comun.terminados.iter().filter_map(|o| o.completado.as_ref().map(|c| c.dia())).collect::<HashSet<_>>().len();
        r
    }

    pub fn hay_datos(&self) -> bool {
        !self.comun.terminados.is_empty() || self.libros.hay_kindle() || self.juegos.hay_logros()
    }

    pub fn cuantos(&self, tipo: TipoBiblioteca) -> usize {
        self.comun.terminados.iter().filter(|o| o.tipo == tipo).count()
    }

    /// Minutos con datos reales o estimados: Kindle y pantalla.
    pub fn minutos_historias(&self) -> i64 {
        self.libros.segundos / 60 + self.pantalla.minutos_totales()
    }

    pub fn criterio(&self) -> impl Criterio<'a> + '_ {
        Mezcla { libros: &self.libros, pantalla: &self.pantalla, juegos: &self.juegos }
    }

    fn calcular_universos(&mut self) {
        let mut por_nombre: Vec<(String, String, Vec<Obra<'a>>)> = Vec::new();
        for &o in &self.comun.terminados {
            let mut nombres: Vec<&str> = Vec::new();
            for n in [o.universo.as_deref(), o.saga.as_deref()].into_iter().flatten().map(str::trim).filter(|n| !n.is_empty()) {
                if !nombres.contains(&n) {
                    nombres.push(n);
                }
            }
            for n in nombres {
                let clave = normalizar(n);
                match por_nombre.iter_mut().find(|(c, ..)| *c == clave) {
                    Some((.., lista)) if !lista.iter().any(|x| x.id == o.id) => lista.push(o),
                    Some(_) => {}
                    None => por_nombre.push((clave, n.to_owned(), vec![o])),
                }
            }
        }
        self.universos = por_nombre.into_iter().map(|(_, nombre, obras)| UniversoCruzado { nombre, obras }).filter(|u| u.tipos().len() >= 2).collect();
        self.universos.sort_by_key(|u| std::cmp::Reverse(u.obras.len()));
    }
}

/// Día local en que se terminó una obra.
pub fn dia(obra: Obra<'_>) -> Option<chrono::NaiveDate> {
    dia_terminado(obra)
}

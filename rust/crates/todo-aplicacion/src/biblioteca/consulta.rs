//! Lo que ve la pantalla Biblioteca según sus filtros (`_LibraryPageState`).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::Datelike;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};

use super::orden::{nombres_distintos, ordenar, Orden};
use crate::busqueda;
use crate::Espacio;

/// Filtros de una pestaña (Biblioteca o Propósitos).
#[derive(Clone, Debug, Default)]
pub struct Filtros {
    pub tipo: Option<TipoBiblioteca>,
    pub estado: Option<EstadoBiblioteca>,
    pub anio: i32,
    /// Año elegido en «Años» de Biblioteca; sin él se ve todo.
    pub explorado: Option<i32>,
    pub universo: Option<String>,
    pub saga: Option<String>,
    pub busqueda: String,
    pub orden: Orden,
    /// Pestaña Propósitos: solo las obras con propósito de `anio`.
    pub propositos: bool,
}

/// Texto en el que se busca (`_searchableText`).
pub fn buscable(e: &ElementoBiblioteca) -> String {
    let f = &e.ficha;
    let numeros = [f.anio_salida, e.numero_saga].map(|n| n.map(|n| n.to_string()));
    let medio = f.medio.map(|m| if m == todo_dominio::enumerados::TipoMedio::Serie { "series" } else { "movie" });
    let piezas = [Some(e.titulo.as_str()), f.platform.as_deref(), f.developer.as_deref(), f.author.as_deref(), medio];
    let resto =
        [f.creador.as_deref(), f.genre.as_deref(), f.format.as_deref(), f.duration.as_deref(), f.pages.as_deref(), f.country.as_deref(), f.note.as_deref()];
    let mut todo: Vec<&str> = piezas.into_iter().flatten().collect();
    todo.extend(numeros[0].as_deref());
    todo.extend(resto.into_iter().flatten());
    todo.extend([e.universo.as_deref(), e.saga.as_deref(), numeros[1].as_deref()].into_iter().flatten());
    todo.join(" ")
}

impl Espacio {
    /// Obras de la pestaña. En Propósitos, las enlazadas a un propósito del
    /// año. En Biblioteca, las del año explorado (completadas o con propósito
    /// ese año) o, sin año, todas menos las pendientes para años futuros.
    pub fn biblioteca_fuente(&self, f: &Filtros) -> Vec<&ElementoBiblioteca> {
        let todas = self.estado.biblioteca.iter();
        if f.propositos {
            let del_anio = self.con_proposito(|a| a == f.anio);
            return todas.filter(|e| del_anio.contains(e.id.as_str())).collect();
        }
        let Some(anio) = f.explorado else {
            let actual = self.ahora().year();
            let futuras = self.con_proposito(|a| a > actual);
            return todas.filter(|e| e.estado != EstadoBiblioteca::Pendiente || !futuras.contains(e.id.as_str())).collect();
        };
        let con_proposito = self.con_proposito(|a| a == anio);
        todas.filter(|e| e.anio() == Some(anio) || con_proposito.contains(e.id.as_str())).collect()
    }

    /// Obras enlazadas a un propósito cuyo año cumple la condición.
    fn con_proposito(&self, cumple: impl Fn(i32) -> bool) -> HashSet<&str> {
        let validos = self.estado.propositos.iter().filter(|p| p.anio.is_some_and(|a| cumple(a as i32)));
        validos.filter_map(|p| p.elemento.as_deref()).collect()
    }

    /// Años de «Años» en Biblioteca y cuántas obras se ven en cada uno.
    pub fn biblioteca_anios_explorables(&self) -> BTreeMap<i32, usize> {
        let mut anios: BTreeSet<i32> = self.estado.biblioteca.iter().filter_map(ElementoBiblioteca::anio).collect();
        anios.extend(self.estado.propositos.iter().filter_map(|p| p.anio).map(|a| a as i32));
        let cuenta = |anio| self.biblioteca_fuente(&Filtros { explorado: Some(anio), ..Filtros::default() }).len();
        anios.into_iter().map(|a| (a, cuenta(a))).filter(|(_, n)| *n > 0).collect()
    }

    /// Con el estado (y el año, si son completados) aplicado (`_filteredItems`).
    pub fn biblioteca_por_estado(&self, f: &Filtros) -> Vec<&ElementoBiblioteca> {
        let anio = f.explorado.unwrap_or(f.anio);
        self.biblioteca_fuente(f)
            .into_iter()
            .filter(|e| f.estado.is_none_or(|s| e.estado == s))
            .filter(|e| f.propositos || f.estado != Some(EstadoBiblioteca::Completado) || e.anio() == Some(anio))
            .collect()
    }

    /// Lo que se ve: el tipo elegido, universo, saga y búsqueda, ordenado
    /// (con «100 % de logros» solo quedan los juegos completados al 100 %).
    pub fn biblioteca_visible(&self, f: &Filtros, logros: &dyn Fn(&str) -> f64) -> Vec<&ElementoBiblioteca> {
        let orden = f.orden.efectivo(f.tipo);
        let filtrados = self
            .biblioteca_por_estado(f)
            .into_iter()
            .filter(|e| f.tipo.is_none_or(|t| e.tipo == t))
            .filter(|e| f.universo.is_none() || e.universo == f.universo)
            .filter(|e| f.saga.is_none() || e.saga == f.saga)
            .filter(|e| orden != Orden::LogrosCompletos || logros(&e.id) >= 100.0)
            .filter(|e| busqueda::coincide(&buscable(e), &f.busqueda));
        ordenar(filtrados, orden, logros)
    }

    /// Universos y sagas de los desplegables (las sagas, del universo
    /// elegido). Con un tipo elegido en Biblioteca, los universos salen de
    /// todas sus obras, sin mirar el estado.
    pub fn biblioteca_universos_y_sagas(&self, f: &Filtros) -> (Vec<String>, Vec<String>) {
        let base: Vec<&ElementoBiblioteca> = self.biblioteca_por_estado(f).into_iter().filter(|e| f.tipo.is_none_or(|t| e.tipo == t)).collect();
        let universos = match f.tipo {
            Some(t) if !f.propositos => nombres_distintos(self.estado.biblioteca.iter().filter(|e| e.tipo == t).map(|e| e.universo.as_deref())),
            _ => nombres_distintos(base.iter().map(|e| e.universo.as_deref())),
        };
        let sagas = nombres_distintos(base.iter().filter(|e| f.universo.is_none() || e.universo == f.universo).map(|e| e.saga.as_deref()));
        (universos, sagas)
    }

    /// Años de los botones, del más reciente al más antiguo.
    pub fn biblioteca_anios(&self, propositos: bool) -> Vec<i32> {
        let actual = self.ahora().year();
        let mut anios = BTreeSet::from([actual]);
        if propositos {
            anios.insert(actual + 1);
            anios.extend(self.estado.propositos.iter().filter_map(|p| p.anio).map(|a| a as i32));
        } else {
            anios.extend(self.estado.biblioteca.iter().filter_map(ElementoBiblioteca::anio));
        }
        anios.into_iter().rev().collect()
    }

    /// Preferencia de vista guardada (`libraryStatusView`…).
    pub fn biblioteca_vista(&self, clave: &str) -> Option<&str> {
        self.estado.extra.get(clave).and_then(serde_json::Value::as_str)
    }

    /// Guarda una preferencia de vista; `false` si ya tenía ese valor.
    pub fn poner_biblioteca_vista(&mut self, clave: &str, valor: Option<&str>) -> bool {
        let nuevo = valor.map_or(serde_json::Value::Null, serde_json::Value::from);
        if self.estado.extra.get(clave) == Some(&nuevo) {
            return false;
        }
        self.estado.extra.insert(clave.into(), nuevo);
        true
    }
}

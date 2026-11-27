//! Consultas de Ropa: filtros del armario, conjuntos, planificador,
//! lavandería y estadísticas (`wardrobe_page.dart`).

use std::collections::BTreeSet;

use chrono::{Datelike, Duration, NaiveDate};
use todo_dominio::ropa::{DiaPlanificado, EstadoLavado, Maleta, Prenda};

use crate::busqueda::normalizar;
use crate::ropa_taxonomia::comparar_categorias;
use crate::Espacio;

/// Filtros de la pestaña Armario.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FiltroArmario {
    pub consulta: String,
    /// Categorías quitadas con su píldora.
    pub excluidas: BTreeSet<String>,
    pub favoritas: bool,
}

impl FiltroArmario {
    /// Sin categorías quitadas (las que ya no existen no cuentan).
    pub fn todas(&self, categorias: &[String]) -> bool {
        !categorias.iter().any(|c| self.excluidas.contains(c))
    }

    /// Píldora «Todo»: con todo elegido lo quita todo; si no, lo pone todo.
    pub fn pulsar_todo(&mut self, categorias: &[String]) {
        if self.todas(categorias) && !self.favoritas {
            self.excluidas = categorias.iter().cloned().collect();
        } else {
            self.excluidas.clear();
        }
        self.favoritas = false;
    }

    pub fn pulsar_categoria(&mut self, categoria: &str) {
        self.favoritas = false;
        if !self.excluidas.remove(categoria) {
            self.excluidas.insert(categoria.to_owned());
        }
    }
}

/// Filtros del selector de «Nuevo conjunto» (`_WardrobeOutfitSelector`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FiltroSelector {
    pub consulta: String,
    pub categoria: Option<String>,
    pub solo_elegidas: bool,
    pub favoritas: bool,
}

/// Lugar de una prenda en el dibujo de un conjunto (`_OutfitVisualRole`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rol {
    Arriba,
    Abajo,
    Calzado,
    Accesorio,
}

pub fn rol_visual(p: &Prenda) -> Rol {
    let texto = format!("{} {}", p.categoria, p.nombre).to_lowercase();
    let tiene = |palabras: &[&str]| palabras.iter().any(|w| texto.contains(w));
    if tiene(&["calzado", "zapat", "zapato", "bota", "sandalia", "mocasín", "tenis"]) {
        Rol::Calzado
    } else if tiene(&["pantal", "short", "vaquero", "falda", "bermuda"]) {
        Rol::Abajo
    } else if tiene(&["accesorio", "cinturón", "gorra", "sombrero", "bolso", "mochila", "bufanda", "corbata", "reloj"]) {
        Rol::Accesorio
    } else {
        Rol::Arriba
    }
}

/// `_isShortOutfitBottom`.
pub fn es_corta(p: &Prenda) -> bool {
    let texto = format!("{} {}", p.categoria, p.nombre).to_lowercase();
    ["short", "pantalón corto", "pantalones cortos", "bermuda"].iter().any(|w| texto.contains(w))
}

/// La consulta (ya normalizada) aparece en los textos de la prenda.
pub fn coincide(p: &Prenda, consulta: &str) -> bool {
    consulta.is_empty() || normalizar(&p.texto_busqueda()).contains(consulta)
}

/// Favoritas primero, luego por categoría y por nombre.
pub fn ordenar(prendas: &mut [&Prenda]) {
    prendas.sort_by(|a, b| {
        b.favorita
            .cmp(&a.favorita)
            .then_with(|| comparar_categorias(&a.categoria, &b.categoria))
            .then_with(|| a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase()))
    });
}

/// Categorías distintas (sin vacías), en el orden de la taxonomía.
pub fn categorias_de<'a>(prendas: impl IntoIterator<Item = &'a Prenda>) -> Vec<String> {
    let mut lista: Vec<String> = prendas.into_iter().map(|p| p.categoria.trim().to_owned()).filter(|c| !c.is_empty()).collect();
    lista.sort_by(|a, b| comparar_categorias(a, b));
    lista.dedup();
    lista
}

/// `«Camisetas · Disponible»`.
pub fn subtitulo(p: &Prenda) -> String {
    format!("{} · {}", p.categoria, p.lavado.etiqueta())
}

/// `«3 usos · 4.33 €/uso»`.
pub fn texto_usos(p: &Prenda) -> String {
    match p.precio {
        Some(precio) if p.usos > 0 => format!("{} usos · {:.2} €/uso", p.usos, precio / p.usos as f64),
        _ => format!("{} usos", p.usos),
    }
}

/// Cifras de la pestaña Estadísticas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CifrasRopa {
    pub prendas: usize,
    pub usos: i64,
    pub sin_estrenar: usize,
    pub favoritas: usize,
    /// Por categoría, en el orden en que aparecen.
    pub por_categoria: Vec<(String, usize)>,
}

impl Espacio {
    pub fn prenda(&self, id: &str) -> Option<&Prenda> {
        self.estado.prendas.iter().find(|p| p.id == id)
    }

    pub fn prendas_activas(&self) -> impl Iterator<Item = &Prenda> {
        self.estado.prendas.iter().filter(|p| !p.archivada)
    }

    /// `wardrobeDisplaySettings.showUsageCount`.
    pub fn mostrar_usos(&self) -> bool {
        let ajustes = self.estado.extra.get("wardrobeDisplaySettings");
        ajustes.and_then(|a| a.get("showUsageCount")).and_then(serde_json::Value::as_bool).unwrap_or(false)
    }

    /// Pestañas visibles de Ropa (`hiddenTabs.wardrobe`).
    pub fn pestanas_ropa(&self) -> Vec<&'static str> {
        let ocultas = self.estado.visibilidad.get("hiddenTabs").and_then(|t| t.get("wardrobe")).and_then(serde_json::Value::as_array);
        let oculta = |id: &str| ocultas.is_some_and(|l| l.iter().any(|v| v.as_str() == Some(id)));
        let todas = ["wardrobe", "outfits", "planner", "laundry", "packing", "stats"];
        let visibles: Vec<&'static str> = todas.into_iter().filter(|id| !oculta(id)).collect();
        if visibles.is_empty() {
            vec!["wardrobe"]
        } else {
            visibles
        }
    }

    /// Prendas que muestra el Armario con sus filtros.
    pub fn prendas_armario(&self, filtro: &FiltroArmario) -> Vec<&Prenda> {
        let consulta = normalizar(filtro.consulta.trim());
        let mut lista: Vec<&Prenda> = self
            .prendas_activas()
            .filter(|p| if filtro.favoritas { p.favorita } else { !filtro.excluidas.contains(&p.categoria) })
            .filter(|p| coincide(p, &consulta))
            .collect();
        ordenar(&mut lista);
        lista
    }

    /// Prendas del selector de «Nuevo conjunto», en el orden del armario.
    pub fn prendas_selector(&self, f: &FiltroSelector, elegidas: &[String]) -> Vec<&Prenda> {
        let consulta = normalizar(f.consulta.trim());
        let mut lista: Vec<&Prenda> = self
            .prendas_activas()
            .filter(|p| f.categoria.as_ref().is_none_or(|c| *c == p.categoria))
            .filter(|p| !f.solo_elegidas || elegidas.contains(&p.id))
            .filter(|p| !f.favoritas || p.favorita)
            .filter(|p| coincide(p, &consulta))
            .collect();
        ordenar(&mut lista);
        lista
    }

    /// «Editar conjunto»: prendas que se pueden añadir (sin ordenar, como en Flutter).
    pub fn prendas_para_anadir(&self, consulta: &str, categoria: Option<&str>, elegidas: &[String]) -> Vec<&Prenda> {
        let consulta = normalizar(consulta.trim());
        self.prendas_activas()
            .filter(|p| !elegidas.contains(&p.id))
            .filter(|p| categoria.is_none_or(|c| c == p.categoria))
            .filter(|p| coincide(p, &consulta))
            .collect()
    }

    /// Categorías del editor de un conjunto: las de las prendas activas o elegidas.
    pub fn categorias_editor_conjunto(&self, elegidas: &[String]) -> Vec<String> {
        categorias_de(self.estado.prendas.iter().filter(|p| !p.archivada || elegidas.contains(&p.id)))
    }

    /// Prendas de un conjunto que siguen existiendo.
    pub fn prendas_de(&self, ids: &[String]) -> Vec<&Prenda> {
        ids.iter().filter_map(|id| self.prenda(id)).collect()
    }

    /// Lunes a domingo de esta semana con lo planificado.
    pub fn semana_ropa(&self, hoy: NaiveDate) -> Vec<(NaiveDate, Option<&DiaPlanificado>)> {
        let lunes = hoy - Duration::days(i64::from(hoy.weekday().num_days_from_monday()));
        (0..7)
            .map(|n| {
                let dia = lunes + Duration::days(n);
                (dia, self.estado.planificacion.iter().find(|p| p.fecha.componentes().date() == dia))
            })
            .collect()
    }

    /// Prendas activas en cada estado de lavado.
    pub fn lavanderia(&self) -> Vec<(EstadoLavado, Vec<&Prenda>)> {
        EstadoLavado::TODOS.iter().map(|&e| (e, self.prendas_activas().filter(|p| p.lavado == e).collect())).collect()
    }

    pub fn maleta(&self, id: &str) -> Option<&Maleta> {
        self.estado.maletas.iter().find(|m| m.id == id)
    }

    pub fn cifras_ropa(&self) -> CifrasRopa {
        let activas: Vec<&Prenda> = self.prendas_activas().collect();
        let mut por_categoria: Vec<(String, usize)> = Vec::new();
        for p in &activas {
            match por_categoria.iter_mut().find(|(c, _)| *c == p.categoria) {
                Some((_, n)) => *n += 1,
                None => por_categoria.push((p.categoria.clone(), 1)),
            }
        }
        CifrasRopa {
            prendas: activas.len(),
            usos: activas.iter().map(|p| p.usos).sum(),
            sin_estrenar: activas.iter().filter(|p| p.usos == 0).count(),
            favoritas: activas.iter().filter(|p| p.favorita).count(),
            por_categoria,
        }
    }
}

#[cfg(test)]
#[path = "ropa_pruebas.rs"]
mod pruebas;

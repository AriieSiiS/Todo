//! Snapshot completo de Todo (`runtime/todo_state.json`).
//!
//! Solo se modelan las áreas que migra la app en Rust; el resto (enfoque,
//! conocimiento...) se conserva en `extra` sin tocarlo.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};
use crate::calendario::EventoCalendario;
use crate::diario::EntradaDiario;
use crate::plantas::Planta;
use crate::recetas::{MenuSemanal, Receta};
use crate::viajes::Viaje;
use crate::enumerados::{OrdenHoy, Seccion};
use crate::fecha::FechaHora;
use crate::gastos::{CategoriaGasto, Gasto, MetodoPago, PagoFijo};
use crate::compras::ArticuloCompra;
use crate::hogar::ObjetoHogar;
use crate::miniaturas::CajaMiniaturas;
use crate::organizacion::{Categoria, Nota, Proyecto};
use crate::ropa::{Conjunto, DiaPlanificado, LoteImportacion, Maleta, Prenda};
use crate::tarea::Tarea;
use crate::Extra;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AjustesDia {
    /// Hora (0-23) en la que termina el día lógico.
    #[serde(rename = "dayEndsAtHour", default = "cinco")]
    pub fin_del_dia: u32,
    #[serde(rename = "nextDayVisibleAtHour", default = "diez")]
    pub siguiente_dia_visible: u32,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Default for AjustesDia {
    fn default() -> Self {
        Self { fin_del_dia: 5, siguiente_dia_visible: 10, extra: Extra::new() }
    }
}

fn cinco() -> u32 {
    5
}

fn diez() -> u32 {
    10
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Estado {
    #[serde(rename = "tasks", default)]
    pub tareas: Vec<Tarea>,
    #[serde(rename = "categories", default)]
    pub categorias: Vec<Categoria>,
    #[serde(rename = "projects", default)]
    pub proyectos: Vec<Proyecto>,
    #[serde(rename = "notes", default)]
    pub notas: Vec<Nota>,
    #[serde(rename = "libraryItems", default)]
    pub biblioteca: Vec<ElementoBiblioteca>,
    #[serde(rename = "libraryGoals", default)]
    pub propositos: Vec<PropositoBiblioteca>,
    #[serde(rename = "wardrobeItems", default)]
    pub prendas: Vec<Prenda>,
    #[serde(rename = "wardrobeOutfits", default)]
    pub conjuntos: Vec<Conjunto>,
    #[serde(rename = "wardrobePlanEntries", default)]
    pub planificacion: Vec<DiaPlanificado>,
    #[serde(rename = "wardrobePackingLists", default)]
    pub maletas: Vec<Maleta>,
    #[serde(rename = "wardrobeImportBatches", default)]
    pub importaciones: Vec<LoteImportacion>,
    #[serde(rename = "householdItems", default)]
    pub hogar: Vec<ObjetoHogar>,
    #[serde(rename = "shoppingItems", default)]
    pub compras: Vec<ArticuloCompra>,
    #[serde(rename = "miniatureKits", default)]
    pub miniaturas: Vec<CajaMiniaturas>,
    #[serde(rename = "calendarEvents", default)]
    pub eventos: Vec<EventoCalendario>,
    #[serde(rename = "journalEntries", default)]
    pub diario: Vec<EntradaDiario>,
    #[serde(rename = "trips", default)]
    pub viajes: Vec<Viaje>,
    #[serde(rename = "plants", default)]
    pub plantas: Vec<Planta>,
    #[serde(rename = "recipes", default)]
    pub recetas: Vec<Receta>,
    #[serde(rename = "weeklyMenus", default)]
    pub menus: Vec<MenuSemanal>,
    #[serde(rename = "expenses", default)]
    pub gastos: Vec<Gasto>,
    #[serde(rename = "expenseCategories", default)]
    pub categorias_gasto: Vec<CategoriaGasto>,
    #[serde(rename = "paymentMethods", default)]
    pub metodos_pago: Vec<MetodoPago>,
    #[serde(rename = "fixedPayments", default)]
    pub pagos_fijos: Vec<PagoFijo>,
    #[serde(rename = "daySettings", default)]
    pub ajustes_dia: AjustesDia,
    #[serde(rename = "visibilitySettings", default)]
    pub visibilidad: Value,
    #[serde(rename = "darkMode", default)]
    pub modo_oscuro: bool,
    #[serde(rename = "section", default)]
    pub seccion: Seccion,
    #[serde(rename = "todaySort", default)]
    pub orden_hoy: OrdenHoy,
    #[serde(rename = "navOrder", default)]
    pub orden_menu: Vec<Seccion>,
    #[serde(rename = "manualLogicalDate")]
    pub dia_manual: Option<FechaHora>,
    #[serde(rename = "manualLogicalDateStartedAt")]
    pub dia_manual_desde: Option<FechaHora>,
    #[serde(rename = "updatedAt")]
    pub actualizado: Option<FechaHora>,
    #[serde(rename = "schemaVersion", default)]
    pub version_esquema: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Orden por defecto del menú (`defaultNavOrder`).
pub const ORDEN_MENU: [Seccion; 17] = [
    Seccion::Hoy,
    Seccion::Notas,
    Seccion::Proyectos,
    Seccion::Categorias,
    Seccion::Gastos,
    Seccion::Calendario,
    Seccion::Biblioteca,
    Seccion::Miniaturas,
    Seccion::Ropa,
    Seccion::Hogar,
    Seccion::Plantas,
    Seccion::Recetas,
    Seccion::Diario,
    Seccion::Viajes,
    Seccion::Enfoque,
    Seccion::Completadas,
    Seccion::Ajustes,
];

impl Estado {
    /// Secciones ocultas en Ajustes (`visibilitySettings.hiddenSections`).
    pub fn secciones_ocultas(&self) -> Vec<Seccion> {
        self.visibilidad
            .get("hiddenSections")
            .and_then(Value::as_array)
            .map(|lista| lista.iter().filter_map(Value::as_str).map(Seccion::desde_texto).collect())
            .unwrap_or_default()
    }

    /// Orden completo del menú (`_normalizeNavOrder`): el guardado sin
    /// repetidos y cada sección que falte detrás de la que la precede en el
    /// orden por defecto.
    pub fn orden_menu_completo(&self) -> Vec<Seccion> {
        let mut orden: Vec<Seccion> = Vec::new();
        for s in &self.orden_menu {
            if !orden.contains(s) {
                orden.push(*s);
            }
        }
        for (i, s) in ORDEN_MENU.iter().enumerate() {
            if orden.contains(s) {
                continue;
            }
            let sitio = ORDEN_MENU[..i].iter().rev().find_map(|anterior| orden.iter().position(|o| o == anterior)).map_or(orden.len(), |p| p + 1);
            orden.insert(sitio, *s);
        }
        orden
    }

    /// Orden visible del menú lateral, como `visibleNavOrder` en Dart.
    pub fn menu_visible(&self) -> Vec<Seccion> {
        let ocultas = self.secciones_ocultas();
        let mut orden = self.orden_menu_completo();
        orden.retain(|s| !ocultas.contains(s) && *s != Seccion::Completadas);
        orden
    }

    pub fn categoria(&self, id: &str) -> Option<&Categoria> {
        self.categorias.iter().find(|c| c.id == id)
    }

    pub fn tarea(&self, id: &str) -> Option<&Tarea> {
        self.tareas.iter().find(|t| t.id == id)
    }
}

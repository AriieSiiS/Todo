//! Consultas de Gastos: pestañas, totales, filtros y resúmenes.

use super::*;

impl Espacio {
    /// Pestañas visibles de Gastos (`visibleTabs`).
    pub fn pestanas_gastos(&self) -> Vec<PestanaGastos> {
        let ocultas = self.estado.visibilidad.get("hiddenTabs").and_then(|t| t.get("expenses")).and_then(Value::as_array);
        let oculta = |id: &str| ocultas.is_some_and(|l| l.iter().any(|v| v.as_str() == Some(id)));
        let visibles: Vec<PestanaGastos> = PestanaGastos::TODAS.into_iter().filter(|p| !oculta(p.id())).collect();
        if visibles.is_empty() {
            vec![PestanaGastos::Mensual]
        } else {
            visibles
        }
    }

    pub fn categoria_gasto(&self, id: &str) -> Option<&CategoriaGasto> {
        self.estado.categorias_gasto.iter().find(|c| c.id == id)
    }

    pub fn metodo_pago(&self, id: &str) -> Option<&MetodoPago> {
        self.estado.metodos_pago.iter().find(|m| m.id == id)
    }

    pub fn gasto(&self, id: &str) -> Option<&Gasto> {
        self.estado.gastos.iter().find(|g| g.id == id)
    }

    pub fn pago_fijo(&self, id: &str) -> Option<&PagoFijo> {
        self.estado.pagos_fijos.iter().find(|p| p.id == id)
    }

    pub(super) fn gastos_de(&self, anio: i32, mes: Option<u32>) -> impl Iterator<Item = &Gasto> {
        self.estado.gastos.iter().filter(move |g| g.fecha.dia().year() == anio && mes.is_none_or(|m| g.fecha.dia().month() == m))
    }

    /// `expensesForMonth`: del más reciente al más antiguo.
    pub fn gastos_del_mes(&self, anio: i32, mes: u32) -> Vec<&Gasto> {
        let mut lista: Vec<&Gasto> = self.gastos_de(anio, Some(mes)).collect();
        lista.sort_by_key(|g| std::cmp::Reverse(g.fecha.instante()));
        lista
    }

    pub fn total_mes(&self, anio: i32, mes: u32) -> f64 {
        self.gastos_de(anio, Some(mes)).map(|g| g.importe).fold(0.0, |a, b| a + b)
    }

    pub fn total_anio(&self, anio: i32) -> f64 {
        self.gastos_de(anio, None).map(|g| g.importe).fold(0.0, |a, b| a + b)
    }

    /// Total de una categoría en un mes, o en todo el año con `None`.
    pub fn total_categoria(&self, categoria: &str, anio: i32, mes: Option<u32>) -> f64 {
        self.gastos_de(anio, mes).filter(|g| g.categoria == categoria).map(|g| g.importe).fold(0.0, |a, b| a + b)
    }

    /// Los gastos del mes que pasan los filtros (`_filteredExpenses`).
    pub fn gastos_filtrados(&self, anio: i32, mes: u32, f: &FiltroGastos) -> Vec<&Gasto> {
        let consulta = normalizar(f.texto.trim());
        self.gastos_del_mes(anio, mes)
            .into_iter()
            .filter(|g| f.categoria.as_ref().is_none_or(|c| &g.categoria == c))
            .filter(|g| f.metodo.as_ref().is_none_or(|m| g.metodo.as_ref() == Some(m)))
            .filter(|g| !f.solo_recurrentes || g.recurrente)
            .filter(|g| consulta.is_empty() || normalizar(&self.texto_de_busqueda(g)).contains(&consulta))
            .collect()
    }

    pub(super) fn texto_de_busqueda(&self, g: &Gasto) -> String {
        let categoria = self.categoria_gasto(&g.categoria).map_or("", |c| c.nombre.as_str());
        let metodo = g.metodo.as_deref().and_then(|m| self.metodo_pago(m)).map_or("", |m| m.nombre.as_str());
        format!("{} {} {categoria} {metodo}", g.concepto, g.nota.as_deref().unwrap_or_default())
    }

    /// Nombre de la categoría con más gasto, o «-» si no hay ninguno.
    pub(super) fn mayor_categoria(&self, anio: i32, mes: Option<u32>) -> String {
        let totales = self.estado.categorias_gasto.iter().map(|c| (c, self.total_categoria(&c.id, anio, mes)));
        let mayor = totales.filter(|(_, t)| *t > 0.0).fold(None, |mejor: Option<(&CategoriaGasto, f64)>, actual| match mejor {
            Some(m) if m.1 >= actual.1 => Some(m),
            _ => Some(actual),
        });
        mayor.map_or_else(|| "-".to_owned(), |(c, _)| c.nombre.clone())
    }

    /// `_QuickExpenseSummary`.
    pub fn resumen_mes(&self, anio: i32, mes: u32) -> ResumenMes {
        let total = self.total_mes(anio, mes);
        let (a, m) = mes_anterior(anio, mes);
        ResumenMes {
            total,
            promedio_diario: total / f64::from(dias_del_mes(anio, mes)),
            mayor_categoria: self.mayor_categoria(anio, Some(mes)),
            diferencia: total - self.total_mes(a, m),
            registrados: self.gastos_de(anio, Some(mes)).count(),
        }
    }

    /// Métricas de `_AnnualExpenseView`: el primer mes con más y con menos.
    pub fn resumen_anio(&self, anio: i32) -> ResumenAnio {
        let totales: Vec<f64> = (1..=12).map(|m| self.total_mes(anio, m)).collect();
        let primero = |mejor: fn(f64, f64) -> bool| (0..12).fold(0, |i, j| if mejor(totales[j], totales[i]) { j } else { i }) as u32 + 1;
        ResumenAnio {
            total: self.total_anio(anio),
            mes_mayor: primero(|a, b| a > b),
            mes_menor: primero(|a, b| a < b),
            mayor_categoria: self.mayor_categoria(anio, None),
        }
    }

    /// `_projectLabel`: los proyectos del gasto, o «-».
    pub fn proyectos_del_gasto(&self, g: &Gasto) -> String {
        if g.proyectos.is_empty() {
            return "-".into();
        }
        let nombres: Vec<&str> = g.proyectos.iter().filter_map(|id| self.estado.proyectos.iter().find(|p| &p.id == id)).map(|p| p.nombre.as_str()).collect();
        nombres.join(", ")
    }
}

//! Exportación de Gastos en JSON y CSV.

use super::*;

impl Espacio {
    /// «Copiar JSON IA/MCP» (`exportFinancialJson`).
    pub fn exportar_gastos_json(&self) -> String {
        let e = &self.estado;
        let valor = json!({
            "expenses": e.gastos,
            "expenseCategories": e.categorias_gasto,
            "paymentMethods": e.metodos_pago,
            "fixedPayments": e.pagos_fijos,
            "generatedAt": FechaHora::local(self.ahora()).texto(),
        });
        serde_json::to_string_pretty(&valor).unwrap_or_default()
    }

    /// «Copiar CSV Excel» (`exportFinancialCsv`): todo entre comillas.
    pub fn exportar_gastos_csv(&self) -> String {
        let cabecera = ["fecha", "concepto", "importe", "categoría", "método", "nota"].map(String::from).to_vec();
        let filas = self.estado.gastos.iter().map(|g| {
            vec![
                g.fecha.dia().format("%Y-%m-%d").to_string(),
                g.concepto.clone(),
                format!("{:.2}", g.importe),
                self.categoria_gasto(&g.categoria).map(|c| c.nombre.clone()).unwrap_or_default(),
                g.metodo.as_deref().and_then(|m| self.metodo_pago(m)).map(|m| m.nombre.clone()).unwrap_or_default(),
                g.nota.clone().unwrap_or_default(),
            ]
        });
        std::iter::once(cabecera)
            .chain(filas)
            .map(|fila| fila.iter().map(|c| format!("\"{}\"", c.replace('"', "\"\""))).collect::<Vec<_>>().join(","))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

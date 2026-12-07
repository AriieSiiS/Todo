//! Gastos, categorías y métodos de pago: crear, editar y borrar.

use super::*;

impl Espacio {
    /// `createExpense`: la fecha a medianoche y «Gasto» si no hay concepto.
    pub fn crear_gasto(&mut self, d: &DatosGasto) -> String {
        let id = nuevo_id("expense");
        let ahora = FechaHora::local(self.ahora());
        self.estado.gastos.push(Gasto {
            id: id.clone(),
            fecha: medianoche(d.fecha),
            concepto: opcional(&d.concepto).unwrap_or_else(|| "Gasto".into()),
            importe: d.importe,
            categoria: d.categoria.clone(),
            metodo: d.metodo.clone(),
            proyectos: d.proyecto.iter().cloned().collect(),
            nota: opcional(&d.nota),
            recurrente: d.recurrente,
            pago_fijo: None,
            creado: ahora.clone(),
            actualizado: ahora,
            extra: Default::default(),
        });
        self.marcar_cambio();
        id
    }

    /// `updateExpense` con lo del editor.
    pub fn editar_gasto(&mut self, id: &str, d: &DatosGasto) {
        let ahora = FechaHora::local(self.ahora());
        let Some(g) = self.estado.gastos.iter_mut().find(|g| g.id == id) else { return };
        g.fecha = medianoche(d.fecha);
        g.concepto = opcional(&d.concepto).unwrap_or_else(|| "Gasto".into());
        g.importe = d.importe;
        g.categoria = d.categoria.clone();
        g.metodo = d.metodo.clone();
        g.proyectos = d.proyecto.iter().cloned().collect();
        g.nota = opcional(&d.nota);
        g.recurrente = d.recurrente;
        g.actualizado = ahora;
        self.marcar_cambio();
    }

    /// `duplicateExpense`: «X copia», con todo lo demás igual.
    pub fn duplicar_gasto(&mut self, id: &str) {
        let Some(origen) = self.gasto(id).cloned() else { return };
        let ahora = FechaHora::local(self.ahora());
        self.estado.gastos.push(Gasto {
            id: nuevo_id("expense"),
            concepto: format!("{} copia", origen.concepto),
            nota: origen.nota.as_deref().and_then(opcional),
            creado: ahora.clone(),
            actualizado: ahora,
            extra: Default::default(),
            ..origen
        });
        self.marcar_cambio();
    }

    pub fn borrar_gasto(&mut self, id: &str) {
        self.estado.gastos.retain(|g| g.id != id);
        self.marcar_cambio();
    }

    /// «Nueva categoría financiera»: verde y con la etiqueta.
    pub fn crear_categoria_gasto(&mut self, nombre: &str) {
        let ahora = FechaHora::local(self.ahora());
        self.estado.categorias_gasto.push(CategoriaGasto {
            id: nuevo_id("expense-category"),
            nombre: nombre.trim().into(),
            color: 0xFF70_835D,
            icono: ICONO_CATEGORIA,
            activa: true,
            creado: ahora.clone(),
            actualizado: ahora,
            extra: Default::default(),
        });
        self.marcar_cambio();
    }

    pub fn alternar_categoria_gasto(&mut self, id: &str) {
        let ahora = FechaHora::local(self.ahora());
        let Some(c) = self.estado.categorias_gasto.iter_mut().find(|c| c.id == id) else { return };
        c.activa = !c.activa;
        c.actualizado = ahora;
        self.marcar_cambio();
    }

    /// «Nuevo método de pago»: gris pizarra y con la tarjeta.
    pub fn crear_metodo_pago(&mut self, nombre: &str) {
        let ahora = FechaHora::local(self.ahora());
        self.estado.metodos_pago.push(MetodoPago {
            id: nuevo_id("payment-method"),
            nombre: nombre.trim().into(),
            icono: ICONO_METODO,
            color: 0xFF6C_7B8E,
            activo: true,
            creado: ahora.clone(),
            actualizado: ahora,
            extra: Default::default(),
        });
        self.marcar_cambio();
    }

    pub fn alternar_metodo_pago(&mut self, id: &str) {
        let ahora = FechaHora::local(self.ahora());
        let Some(m) = self.estado.metodos_pago.iter_mut().find(|m| m.id == id) else { return };
        m.activo = !m.activo;
        m.actualizado = ahora;
        self.marcar_cambio();
    }
}

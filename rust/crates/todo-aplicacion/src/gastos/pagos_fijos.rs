//! Pagos fijos: total mensual, próximos cobros y cambios.

use super::*;

impl Espacio {
    /// `fixedPaymentsMonthlyTotal`: solo los activos.
    pub fn total_mensual_fijos(&self) -> f64 {
        self.estado.pagos_fijos.iter().filter(|p| p.activo).map(coste_mensual).fold(0.0, |a, b| a + b)
    }

    /// Los activos primero y luego por próxima fecha.
    pub fn pagos_fijos_ordenados(&self) -> Vec<&PagoFijo> {
        let mut lista: Vec<&PagoFijo> = self.estado.pagos_fijos.iter().collect();
        lista.sort_by(|a, b| b.activo.cmp(&a.activo).then_with(|| a.proximo.instante().cmp(&b.proximo.instante())));
        lista
    }

    /// `fixedPaymentsDueSoon`: activos con el aviso en marcha y sin vencer.
    pub fn cobros_cercanos(&self, hoy: NaiveDate) -> Vec<&PagoFijo> {
        let mut lista: Vec<&PagoFijo> = self
            .estado
            .pagos_fijos
            .iter()
            .filter(|p| p.activo && p.dias_aviso() > 0)
            .filter(|p| (0..=p.dias_aviso()).contains(&(p.proximo.dia() - hoy).num_days()))
            .collect();
        lista.sort_by_key(|p| p.proximo.instante());
        lista
    }

    pub(super) fn con_pago(&mut self, id: &str, cambio: impl FnOnce(&mut PagoFijo)) {
        let ahora = FechaHora::local(self.ahora());
        let Some(p) = self.estado.pagos_fijos.iter_mut().find(|p| p.id == id) else { return };
        cambio(p);
        p.actualizado = ahora;
        self.marcar_cambio();
    }

    /// `createFixedPayment`: el día de la fecha queda como día fijo.
    pub fn crear_pago_fijo(&mut self, d: &DatosPagoFijo) -> String {
        let id = nuevo_id("fixed-payment");
        let ahora = FechaHora::local(self.ahora());
        self.estado.pagos_fijos.push(PagoFijo {
            id: id.clone(),
            nombre: d.nombre.trim().into(),
            importe: d.importe,
            categoria: d.categoria.clone(),
            metodo: d.metodo.clone(),
            frecuencia: d.frecuencia,
            intervalo: (d.frecuencia == FrecuenciaPago::Personalizada).then(|| d.intervalo.trim().to_owned()),
            proximo: medianoche(d.proximo),
            activo: true,
            nota: None,
            antelacion: d.antelacion.clamp(0, 60),
            dia_fijo: Some(d.proximo.day()),
            creado: ahora.clone(),
            actualizado: ahora,
            extra: Default::default(),
        });
        self.marcar_cambio();
        id
    }

    /// `updateFixedPayment` del diálogo: si cambia el día del mes, ese pasa a
    /// ser el día fijo.
    pub fn editar_pago_fijo(&mut self, id: &str, d: &DatosPagoFijo) {
        self.con_pago(id, |p| {
            if d.proximo.day() != p.proximo.dia().day() {
                p.dia_fijo = Some(d.proximo.day());
            }
            p.nombre = d.nombre.trim().into();
            p.importe = d.importe;
            p.categoria = d.categoria.clone();
            p.metodo = d.metodo.clone();
            p.frecuencia = d.frecuencia;
            p.intervalo = (d.frecuencia == FrecuenciaPago::Personalizada).then(|| d.intervalo.trim().to_owned());
            p.proximo = medianoche(d.proximo);
            p.antelacion = d.antelacion.clamp(0, 60);
        });
    }

    pub fn alternar_pago_fijo(&mut self, id: &str) {
        self.con_pago(id, |p| p.activo = !p.activo);
    }

    /// `markFixedPaymentPaid`: registra el cobro como gasto y adelanta la
    /// fecha. Devuelve el nombre del pago.
    pub fn marcar_pago_pagado(&mut self, id: &str) -> Option<String> {
        let pago = self.pago_fijo(id)?.clone();
        let datos = DatosGasto {
            fecha: pago.proximo.dia(),
            concepto: pago.nombre.clone(),
            importe: pago.importe,
            categoria: pago.categoria.clone(),
            metodo: pago.metodo.clone(),
            proyecto: None,
            nota: pago.nota.clone().unwrap_or_default(),
            recurrente: true,
        };
        let gasto = self.crear_gasto(&datos);
        if let Some(g) = self.estado.gastos.iter_mut().find(|g| g.id == gasto) {
            g.pago_fijo = Some(pago.id.clone());
        }
        let siguiente = siguiente_cobro(&pago, pago.proximo.dia());
        self.con_pago(id, |p| p.proximo = medianoche(siguiente));
        Some(pago.nombre)
    }

    pub fn borrar_pago_fijo(&mut self, id: &str) {
        self.estado.pagos_fijos.retain(|p| p.id != id);
        self.marcar_cambio();
    }
}

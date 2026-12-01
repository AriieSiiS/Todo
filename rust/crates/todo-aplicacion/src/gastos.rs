//! Gastos y pagos (`todo_workspace_gastos.dart` y `expenses_page.dart`):
//! totales por mes, categoría y año, filtros del historial, pagos fijos con
//! su próximo cobro y la exportación a JSON y CSV.

use chrono::{Datelike, Duration, NaiveDate};
use serde_json::{json, Value};
use todo_dominio::fecha::FechaHora;
use todo_dominio::gastos::{CategoriaGasto, FrecuenciaPago, Gasto, MetodoPago, PagoFijo};

use crate::busqueda::normalizar;
use crate::tareas::nuevo_id;
use crate::Espacio;

const MESES: [&str; 12] = ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"];
const MESES_CORTOS: [&str; 12] = ["Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic"];

/// `Icons.label_rounded`, icono de las categorías nuevas.
const ICONO_CATEGORIA: u32 = 0xf83d;
/// `Icons.credit_card_rounded`, icono de los métodos nuevos.
const ICONO_METODO: u32 = 0xf67c;

/// «Avisarme» del pago fijo (`_reminderOptions`).
pub const OPCIONES_AVISO: [i64; 7] = [0, 1, 2, 3, 5, 7, 14];

/// `_expenseMonthName`.
pub fn nombre_mes(mes: u32) -> &'static str {
    MESES[mes.clamp(1, 12) as usize - 1]
}

/// `_expenseMonthShort`.
pub fn mes_corto(mes: u32) -> &'static str {
    MESES_CORTOS[mes.clamp(1, 12) as usize - 1]
}

/// `_money`: «12,50 €».
pub fn dinero(valor: f64) -> String {
    // `+ 0.0` quita el signo de un cero negativo.
    let valor = valor + 0.0;
    format!("{valor:.2} €").replace('.', ",")
}

/// `_signedMoney`: con «+» si es positivo.
pub fn dinero_con_signo(valor: f64) -> String {
    let signo = if valor > 0.0 { "+" } else { "" };
    format!("{signo}{}", dinero(valor))
}

/// `_compactMoney`: sin decimales si es un número entero.
pub fn compacto(valor: f64) -> String {
    if valor == 0.0 {
        return "0".into();
    }
    let redondo = valor.round();
    if (valor - redondo).abs() < 0.005 {
        return format!("{redondo:.0}");
    }
    format!("{valor:.2}").replace('.', ",")
}

/// `_compactMoneyOrDash`: «–» en vez de 0.
pub fn compacto_o_guion(valor: f64) -> String {
    if valor == 0.0 {
        "–".into()
    } else {
        compacto(valor)
    }
}

/// `_compactSignedMoney`.
pub fn compacto_con_signo(valor: f64) -> String {
    if valor > 0.0 {
        format!("+{}", compacto(valor))
    } else {
        compacto(valor)
    }
}

/// `_dateLabel`: «05/12/2026».
pub fn fecha_corta(dia: NaiveDate) -> String {
    dia.format("%d/%m/%Y").to_string()
}

/// Importe escrito con coma o punto.
pub fn leer_importe(texto: &str) -> Option<f64> {
    texto.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Importe de un gasto en el editor, como `double.toString()` de Dart con
/// coma: «40,0» o «12,5».
pub fn texto_importe(valor: f64) -> String {
    let texto = if valor.fract() == 0.0 { format!("{valor:.1}") } else { format!("{valor}") };
    texto.replace('.', ",")
}

/// Texto de cada opción de «Avisarme».
pub fn texto_aviso(dias: i64) -> String {
    match dias {
        0 => "No avisar".into(),
        1 => "1 día antes".into(),
        _ => format!("{dias} días antes"),
    }
}

/// Cuándo es el cobro visto desde hoy, en la fila del pago fijo.
pub fn cuando_cobro(dias: i64) -> String {
    match dias {
        d if d < 0 => format!("vencido hace {} d", -d),
        0 => "hoy".into(),
        1 => "mañana".into(),
        _ => format!("en {dias} días"),
    }
}

pub fn mes_anterior(anio: i32, mes: u32) -> (i32, u32) {
    if mes == 1 {
        (anio - 1, 12)
    } else {
        (anio, mes - 1)
    }
}

pub fn mes_siguiente(anio: i32, mes: u32) -> (i32, u32) {
    if mes == 12 {
        (anio + 1, 1)
    } else {
        (anio, mes + 1)
    }
}

fn dias_del_mes(anio: i32, mes: u32) -> u32 {
    let (a, m) = mes_siguiente(anio, mes);
    NaiveDate::from_ymd_opt(a, m, 1).and_then(|d| d.pred_opt()).map_or(30, |d| d.day())
}

/// `_addMonthsClamped`: el día preferido o el último del mes.
fn sumar_meses(desde: NaiveDate, meses: u32, dia: u32) -> NaiveDate {
    let total = desde.year() * 12 + desde.month0() as i32 + meses as i32;
    let (anio, mes) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
    let dia = dia.clamp(1, dias_del_mes(anio, mes));
    NaiveDate::from_ymd_opt(anio, mes, dia).unwrap_or(desde)
}

/// Coste mensual equivalente (`fixedPaymentMonthlyCost`): el personalizado
/// es «cada N días».
pub fn coste_mensual(pago: &PagoFijo) -> f64 {
    match pago.frecuencia {
        FrecuenciaPago::Semanal => pago.importe * 52.0 / 12.0,
        FrecuenciaPago::Mensual => pago.importe,
        FrecuenciaPago::Anual => pago.importe / 12.0,
        FrecuenciaPago::Personalizada => pago.dias_intervalo().map_or(pago.importe, |d| pago.importe * 365.0 / 12.0 / d as f64),
    }
}

/// Fecha del cobro siguiente a `desde` (`nextFixedPaymentDate`).
pub fn siguiente_cobro(pago: &PagoFijo, desde: NaiveDate) -> NaiveDate {
    let dia = pago.dia_fijo.unwrap_or_else(|| pago.proximo.dia().day());
    match (pago.frecuencia, pago.dias_intervalo()) {
        (FrecuenciaPago::Semanal, _) => desde + Duration::days(7),
        (FrecuenciaPago::Anual, _) => sumar_meses(desde, 12, dia),
        (FrecuenciaPago::Personalizada, Some(dias)) => desde + Duration::days(dias),
        _ => sumar_meses(desde, 1, dia),
    }
}

fn medianoche(dia: NaiveDate) -> FechaHora {
    FechaHora::local(dia.and_time(Default::default()))
}

/// Texto opcional recortado; vacío es `None`.
fn opcional(texto: &str) -> Option<String> {
    Some(texto.trim().to_owned()).filter(|t| !t.is_empty())
}

/// Pestañas de la página (`_ExpenseTab`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PestanaGastos {
    Mensual,
    Anual,
    Fijos,
    Categorias,
    Metodos,
}

impl PestanaGastos {
    pub const TODAS: [PestanaGastos; 5] = [Self::Mensual, Self::Anual, Self::Fijos, Self::Categorias, Self::Metodos];

    pub fn id(self) -> &'static str {
        match self {
            Self::Mensual => "monthly",
            Self::Anual => "annual",
            Self::Fijos => "fixed",
            Self::Categorias => "categories",
            Self::Metodos => "methods",
        }
    }

    pub fn texto(self) -> &'static str {
        match self {
            Self::Mensual => "Vista mensual",
            Self::Anual => "Resumen anual",
            Self::Fijos => "Pagos fijos",
            Self::Categorias => "Categorías",
            Self::Metodos => "Métodos de pago",
        }
    }
}

/// Filtros del panel lateral.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FiltroGastos {
    pub categoria: Option<String>,
    pub metodo: Option<String>,
    pub texto: String,
    pub solo_recurrentes: bool,
}

/// «Resumen rápido» del mes.
#[derive(Clone, Debug, PartialEq)]
pub struct ResumenMes {
    pub total: f64,
    pub promedio_diario: f64,
    pub mayor_categoria: String,
    /// Total menos el del mes anterior.
    pub diferencia: f64,
    pub registrados: usize,
}

/// Métricas de «Resumen anual».
#[derive(Clone, Debug, PartialEq)]
pub struct ResumenAnio {
    pub total: f64,
    pub mes_mayor: u32,
    pub mes_menor: u32,
    pub mayor_categoria: String,
}

/// Lo que se escribe en «Nuevo gasto» o «Editar gasto».
#[derive(Clone, Debug, PartialEq)]
pub struct DatosGasto {
    pub fecha: NaiveDate,
    pub concepto: String,
    pub importe: f64,
    pub categoria: String,
    pub metodo: Option<String>,
    pub proyecto: Option<String>,
    pub nota: String,
    pub recurrente: bool,
}

/// Lo que se escribe en «Nuevo pago fijo» o «Editar pago fijo».
#[derive(Clone, Debug, PartialEq)]
pub struct DatosPagoFijo {
    pub nombre: String,
    pub importe: f64,
    pub categoria: String,
    pub metodo: Option<String>,
    pub frecuencia: FrecuenciaPago,
    pub intervalo: String,
    pub proximo: NaiveDate,
    pub antelacion: i64,
}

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

    fn gastos_de(&self, anio: i32, mes: Option<u32>) -> impl Iterator<Item = &Gasto> {
        self.estado.gastos.iter().filter(move |g| g.fecha.dia().year() == anio && mes.is_none_or(|m| g.fecha.dia().month() == m))
    }

    /// `expensesForMonth`: del más reciente al más antiguo.
    pub fn gastos_del_mes(&self, anio: i32, mes: u32) -> Vec<&Gasto> {
        let mut lista: Vec<&Gasto> = self.gastos_de(anio, Some(mes)).collect();
        lista.sort_by(|a, b| b.fecha.instante().cmp(&a.fecha.instante()));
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

    fn texto_de_busqueda(&self, g: &Gasto) -> String {
        let categoria = self.categoria_gasto(&g.categoria).map_or("", |c| c.nombre.as_str());
        let metodo = g.metodo.as_deref().and_then(|m| self.metodo_pago(m)).map_or("", |m| m.nombre.as_str());
        format!("{} {} {categoria} {metodo}", g.concepto, g.nota.as_deref().unwrap_or_default())
    }

    /// Nombre de la categoría con más gasto, o «-» si no hay ninguno.
    fn mayor_categoria(&self, anio: i32, mes: Option<u32>) -> String {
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

// --- Pagos fijos ---------------------------------------------------------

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

    fn con_pago(&mut self, id: &str, cambio: impl FnOnce(&mut PagoFijo)) {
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

// --- Gastos, categorías y métodos ----------------------------------------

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

// --- Exportación ----------------------------------------------------------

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

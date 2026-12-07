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

mod cambios;
mod consultas;
mod exportar;
mod pagos_fijos;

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

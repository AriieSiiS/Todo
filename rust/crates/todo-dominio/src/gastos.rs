//! Gastos y pagos (`financial.dart`): gastos, categorías financieras,
//! métodos de pago y pagos fijos o suscripciones.

use serde::{Deserialize, Serialize};

use crate::enumerado_texto;
use crate::fecha::FechaHora;
use crate::Extra;

enumerado_texto!(
    /// `FixedPaymentFrequency`.
    FrecuenciaPago por_defecto Mensual {
    Semanal = "weekly", Mensual = "monthly", Anual = "yearly", Personalizada = "custom",
});

impl FrecuenciaPago {
    /// `_frequencyLabel`.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Semanal => "Semanal",
            Self::Mensual => "Mensual",
            Self::Anual => "Anual",
            Self::Personalizada => "Personalizada",
        }
    }
}

/// `Expense`. La fecha es un día a medianoche.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gasto {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "date", default = "FechaHora::ahora")]
    pub fecha: FechaHora,
    #[serde(rename = "concept", default)]
    pub concepto: String,
    #[serde(rename = "amount", default)]
    pub importe: f64,
    #[serde(rename = "categoryId", default)]
    pub categoria: String,
    #[serde(rename = "paymentMethodId", default)]
    pub metodo: Option<String>,
    #[serde(rename = "projectIds", default)]
    pub proyectos: Vec<String>,
    #[serde(rename = "note", default)]
    pub nota: Option<String>,
    #[serde(rename = "isRecurringInstance", default)]
    pub recurrente: bool,
    #[serde(rename = "fixedPaymentId", default)]
    pub pago_fijo: Option<String>,
    #[serde(rename = "createdAt", default = "FechaHora::ahora")]
    pub creado: FechaHora,
    #[serde(rename = "updatedAt", default = "FechaHora::ahora")]
    pub actualizado: FechaHora,
    #[serde(flatten)]
    pub extra: Extra,
}

/// `ExpenseCategory`. El icono es un código de MaterialIcons.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CategoriaGasto {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "colorValue", default = "verde")]
    pub color: u32,
    #[serde(rename = "iconCodePoint", default)]
    pub icono: u32,
    #[serde(rename = "isActive", default = "verdadero")]
    pub activa: bool,
    #[serde(rename = "createdAt", default = "FechaHora::ahora")]
    pub creado: FechaHora,
    #[serde(rename = "updatedAt", default = "FechaHora::ahora")]
    pub actualizado: FechaHora,
    #[serde(flatten)]
    pub extra: Extra,
}

/// `PaymentMethodModel`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetodoPago {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "iconCodePoint", default)]
    pub icono: u32,
    #[serde(rename = "colorValue", default = "pizarra")]
    pub color: u32,
    #[serde(rename = "isActive", default = "verdadero")]
    pub activo: bool,
    #[serde(rename = "createdAt", default = "FechaHora::ahora")]
    pub creado: FechaHora,
    #[serde(rename = "updatedAt", default = "FechaHora::ahora")]
    pub actualizado: FechaHora,
    #[serde(flatten)]
    pub extra: Extra,
}

/// `FixedPayment`: una suscripción o pago que se repite.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PagoFijo {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "amount", default)]
    pub importe: f64,
    #[serde(rename = "categoryId", default)]
    pub categoria: String,
    #[serde(rename = "paymentMethodId", default)]
    pub metodo: Option<String>,
    #[serde(rename = "frequency", default)]
    pub frecuencia: FrecuenciaPago,
    /// «Cada cuántos días» de la frecuencia personalizada, como texto.
    #[serde(rename = "customInterval", default)]
    pub intervalo: Option<String>,
    #[serde(rename = "nextPaymentDate", default = "FechaHora::ahora")]
    pub proximo: FechaHora,
    #[serde(rename = "isActive", default = "verdadero")]
    pub activo: bool,
    #[serde(rename = "note", default)]
    pub nota: Option<String>,
    /// Días de antelación del aviso (0 a 60; 0 es no avisar).
    #[serde(rename = "reminderDaysBefore", default = "tres")]
    pub antelacion: i64,
    /// Día del mes preferido para los cobros mensuales y anuales.
    #[serde(rename = "anchorDay", default)]
    pub dia_fijo: Option<u32>,
    #[serde(rename = "createdAt", default = "FechaHora::ahora")]
    pub creado: FechaHora,
    #[serde(rename = "updatedAt", default = "FechaHora::ahora")]
    pub actualizado: FechaHora,
    #[serde(flatten)]
    pub extra: Extra,
}

impl PagoFijo {
    /// Días del intervalo personalizado: el primer número del texto.
    pub fn dias_intervalo(&self) -> Option<i64> {
        let texto = self.intervalo.as_deref()?;
        let numero: String = texto.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect();
        numero.parse().ok().filter(|d| *d > 0)
    }

    /// Antelación del aviso dentro de 0 a 60, como lo lee Dart.
    pub fn dias_aviso(&self) -> i64 {
        self.antelacion.clamp(0, 60)
    }
}

fn verdadero() -> bool {
    true
}

fn tres() -> i64 {
    3
}

/// `Color(0xFF70835D)`.
fn verde() -> u32 {
    0xFF70_835D
}

/// `Color(0xFF6C7B8E)`.
fn pizarra() -> u32 {
    0xFF6C_7B8E
}

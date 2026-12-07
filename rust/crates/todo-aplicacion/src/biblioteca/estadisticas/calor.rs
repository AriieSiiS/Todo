//! Calendario de calor de la lectura (`_ReadingHeatmap`).

use super::*;

/// Transparencia del color del calendario para unos segundos
/// (`_ReadingHeatmap.tone`); `None` es un día sin lectura.
pub fn tono(segundos: i64, maximo: i64) -> Option<f32> {
    if segundos <= 0 {
        return None;
    }
    let nivel = segundos as f64 / maximo.max(1) as f64;
    let paso = if nivel > 0.75 {
        4
    } else if nivel > 0.5 {
        3
    } else if nivel > 0.25 {
        2
    } else {
        1
    };
    Some(0.18 + 0.20 * (paso - 1) as f32 + if paso == 4 { 0.04 } else { 0.0 })
}

/// Las semanas del calendario de calor (`_ReadingHeatmap`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calor {
    pub primer_dia: NaiveDate,
    pub ultimo_dia: NaiveDate,
    /// Lunes de la primera semana.
    pub lunes: NaiveDate,
    pub semanas: usize,
}

pub(super) fn lunes_de(d: NaiveDate) -> NaiveDate {
    d - Duration::days(i64::from(d.weekday().num_days_from_monday()))
}

impl Calor {
    /// Con `desde` y `hasta` (un año entero) no se ajusta a las lecturas.
    pub fn new(diarios: &BTreeMap<NaiveDate, i64>, intervalo: Option<(NaiveDate, NaiveDate)>, hoy: NaiveDate) -> Self {
        let primer_dia = intervalo.map_or_else(|| diarios.keys().next().copied().unwrap_or(hoy), |i| i.0);
        let ultimo_dia = intervalo.map_or_else(|| diarios.keys().next_back().copied().unwrap_or(hoy), |i| i.1);
        let lunes = lunes_de(primer_dia);
        let semanas = ((lunes_de(ultimo_dia) - lunes).num_days() / 7 + 1).max(6) as usize;
        Self { primer_dia, ultimo_dia, lunes, semanas }
    }
}

/// Lo que cabe del calendario en un hueco.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MedidasCalor {
    pub mostradas: usize,
    pub inicio: NaiveDate,
    pub ancho_celda: f32,
    pub alto_celda: f32,
    pub hueco: f32,
}

impl Calor {
    pub const ANCHO_ETIQUETA: f32 = 22.0;

    /// Sin `expandir` se ven las últimas semanas que caben, con celdas
    /// cuadradas de hasta 46; expandido se reparte todo el hueco.
    pub fn medidas(&self, (ancho, alto): (f32, f32), expandir: bool) -> MedidasCalor {
        let (cabecera, pie) = if expandir { (28.0, 24.0) } else { (46.0, 34.0) };
        let ancho_libre = ancho - Self::ANCHO_ETIQUETA;
        let alto_libre = alto - cabecera - pie;
        let hueco = if expandir && ancho < 900.0 { 2.0 } else { 4.0 };
        let caben = ((ancho_libre / 18.0).floor() as usize).max(1);
        let mostradas = if !expandir && self.semanas > caben { caben } else { self.semanas };
        let inicio = self.lunes + Duration::days(7 * (self.semanas - mostradas) as i64);
        let alto_max = ((alto_libre - hueco * 6.0) / 7.0).max(0.0);
        let tope = if expandir { f32::INFINITY } else { alto_max.min(46.0) };
        let ancho_celda = ((ancho_libre - hueco * (mostradas as f32 - 1.0)) / mostradas as f32).clamp(0.0, tope);
        let alto_celda = if expandir { alto_max } else { ancho_celda };
        MedidasCalor { mostradas, inicio, ancho_celda, alto_celda, hueco }
    }

    /// Mes que rotula una semana (expandido, el del domingo).
    pub fn mes(&self, m: &MedidasCalor, semana: usize, expandir: bool) -> u32 {
        let dia = m.inicio + Duration::days(7 * semana as i64 + if expandir { 6 } else { 0 });
        if expandir && dia > self.ultimo_dia {
            self.ultimo_dia.month()
        } else {
            dia.month()
        }
    }

    /// Si el día queda fuera del intervalo (celda vacía al expandir).
    pub fn fuera(&self, dia: NaiveDate, expandir: bool) -> bool {
        expandir && (dia < self.primer_dia || dia > self.ultimo_dia)
    }
}

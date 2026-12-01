//! Textos de fechas y horas tal como los escribe la app de Flutter.

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

const DIAS_CORTOS: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
const DIAS_LARGOS: [&str; 7] = ["Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado", "Domingo"];
const MESES_LARGOS: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const MESES_CORTOS: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];

fn indice_dia(dia: NaiveDate) -> usize {
    dia.weekday().num_days_from_monday() as usize
}

/// «Lun».
pub fn dia_corto(dia: NaiveDate) -> &'static str {
    DIAS_CORTOS[indice_dia(dia)]
}

/// «Lunes».
pub fn dia_largo(dia: NaiveDate) -> &'static str {
    DIAS_LARGOS[indice_dia(dia)]
}

/// «Jue 26» (`_weekdayLabel`).
pub fn etiqueta_dia(dia: NaiveDate) -> String {
    format!("{} {}", dia_corto(dia), dia.day())
}

/// «26/11/2026».
pub fn fecha_numerica(dia: NaiveDate) -> String {
    format!("{}/{}/{}", dia.day(), dia.month(), dia.year())
}

/// «03/12/2026» (`_fechaNumerica`).
pub fn fecha_numerica_cero(dia: NaiveDate) -> String {
    dia.format("%d/%m/%Y").to_string()
}

/// «Lun 3 dic» (`_formatInboxDate`).
pub fn fecha_corta(dia: NaiveDate) -> String {
    format!("{} {} {}", dia_corto(dia), dia.day(), MESES_CORTOS[dia.month0() as usize])
}

/// «ene».
pub fn mes_corto(dia: NaiveDate) -> &'static str {
    MESES_CORTOS[dia.month0() as usize]
}

/// «enero».
pub fn mes_largo(dia: NaiveDate) -> &'static str {
    MESES_LARGOS[dia.month0() as usize]
}

/// «Viernes, 27 de noviembre» (`_dateLabel` del editor).
pub fn fecha_larga(dia: NaiveDate) -> String {
    format!("{}, {} de {}", dia_largo(dia), dia.day(), mes_largo(dia))
}

/// «domingo, 18 de octubre» (`_fechaConDia`).
pub fn fecha_con_dia(dia: NaiveDate) -> String {
    fecha_larga(dia).to_lowercase()
}

/// «3 de diciembre de 2026» (`_fechaLarga`).
pub fn fecha_completa(dia: NaiveDate) -> String {
    format!("{} de {} de {}", dia.day(), mes_largo(dia), dia.year())
}

/// «09:05» (`_timeLabel`).
pub fn hora(momento: NaiveDateTime) -> String {
    format!("{:02}:{:02}", momento.hour(), momento.minute())
}

/// Las 00:00 significan «sin hora» (`_hasVisibleTime`).
pub fn tiene_hora(momento: NaiveDateTime) -> bool {
    momento.hour() != 0 || momento.minute() != 0
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn textos_de_fecha() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        assert_eq!(etiqueta_dia(dia), "Jue 3");
        assert_eq!(fecha_corta(dia), "Jue 3 dic");
        assert_eq!(fecha_numerica(dia), "3/12/2026");
        assert_eq!(dia_largo(dia), "Jueves");
        assert_eq!(fecha_larga(dia), "Jueves, 3 de diciembre");
        let momento = dia.and_hms_opt(9, 5, 0).unwrap();
        assert_eq!(hora(momento), "09:05");
        assert!(tiene_hora(momento));
        assert!(!tiene_hora(dia.and_hms_opt(0, 0, 0).unwrap()));
    }
}

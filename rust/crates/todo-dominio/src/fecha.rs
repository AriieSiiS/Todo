//! Fechas con el mismo significado que `DateTime` de Dart.
//!
//! Dart guarda fechas locales sin zona (`2026-11-27T10:00:00.000`) y fechas
//! UTC con `Z`. Se conserva el texto original para que reescribir el JSON no
//! lo cambie, y se exponen sus componentes como hace Dart.

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Fecha y hora tal como la escribió Dart.
#[derive(Clone, Debug)]
pub struct FechaHora {
    texto: String,
    /// Componentes visibles (en UTC si `utc`, en hora local si no).
    componentes: NaiveDateTime,
    utc: bool,
}

impl FechaHora {
    /// Interpreta un texto ISO 8601 como `DateTime.tryParse` de Dart.
    pub fn leer(texto: &str) -> Option<Self> {
        let limpio = texto.trim();
        if let Ok(con_zona) = DateTime::parse_from_rfc3339(limpio) {
            let utc = con_zona.with_timezone(&Utc);
            return Some(Self { texto: texto.to_owned(), componentes: utc.naive_utc(), utc: true });
        }
        let componentes = leer_local(limpio)?;
        Some(Self { texto: texto.to_owned(), componentes, utc: false })
    }

    /// Crea una fecha local escrita como lo haría Dart (`toIso8601String`).
    pub fn local(componentes: NaiveDateTime) -> Self {
        Self { texto: texto_dart(componentes), componentes, utc: false }
    }

    /// Ahora mismo en hora local (`DateTime.now()`), para los datos que
    /// llegan sin fecha.
    pub fn ahora() -> Self {
        Self::local(Local::now().naive_local())
    }

    pub fn texto(&self) -> &str {
        &self.texto
    }

    /// Componentes tal como los vería Dart en el objeto leído.
    pub fn componentes(&self) -> NaiveDateTime {
        self.componentes
    }

    pub fn dia(&self) -> NaiveDate {
        self.componentes.date()
    }

    /// Instante absoluto, para comparar como `isBefore` de Dart.
    pub fn instante(&self) -> DateTime<Utc> {
        if self.utc {
            return Utc.from_utc_datetime(&self.componentes);
        }
        Local.from_local_datetime(&self.componentes).earliest().map(|l| l.with_timezone(&Utc)).unwrap_or_else(|| Utc.from_utc_datetime(&self.componentes))
    }

    /// Componentes en hora local (para mostrar al usuario).
    pub fn en_local(&self) -> NaiveDateTime {
        if self.utc {
            return self.instante().with_timezone(&Local).naive_local();
        }
        self.componentes
    }
}

/// Formato de `DateTime.toIso8601String()` de Dart: milisegundos siempre y
/// microsegundos solo si no son cero.
fn texto_dart(valor: NaiveDateTime) -> String {
    let micros = valor.and_utc().timestamp_subsec_micros();
    let base = valor.format("%Y-%m-%dT%H:%M:%S");
    if micros.is_multiple_of(1000) {
        format!("{base}.{:03}", micros / 1000)
    } else {
        format!("{base}.{micros:06}")
    }
}

fn leer_local(texto: &str) -> Option<NaiveDateTime> {
    const FORMATOS: [&str; 3] = ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%dT%H:%M"];
    for formato in FORMATOS {
        if let Ok(valor) = NaiveDateTime::parse_from_str(texto, formato) {
            return Some(valor);
        }
    }
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").ok().and_then(|d| d.and_hms_opt(0, 0, 0))
}

impl PartialEq for FechaHora {
    fn eq(&self, otro: &Self) -> bool {
        self.texto == otro.texto
    }
}

impl Serialize for FechaHora {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.texto)
    }
}

impl<'de> Deserialize<'de> for FechaHora {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let texto = String::deserialize(d)?;
        FechaHora::leer(&texto).ok_or_else(|| serde::de::Error::custom(format!("fecha no válida: {texto}")))
    }
}

/// Clave de una ocurrencia (`2026-11-27`), igual que `occurrenceKey` en Dart.
pub fn clave_dia(dia: NaiveDate) -> String {
    dia.format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn conserva_el_texto_original() {
        let f = FechaHora::leer("2026-11-27T10:30:00.000").unwrap();
        assert_eq!(f.texto(), "2026-11-27T10:30:00.000");
        assert_eq!(f.dia(), NaiveDate::from_ymd_opt(2026, 11, 27).unwrap());
    }

    #[test]
    fn utc_usa_componentes_utc() {
        let f = FechaHora::leer("2026-11-16T23:17:11.876085Z").unwrap();
        assert_eq!(f.dia(), NaiveDate::from_ymd_opt(2026, 11, 16).unwrap());
    }

    #[test]
    fn local_se_escribe_como_dart() {
        let n = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap().and_hms_opt(3, 4, 5).unwrap();
        assert_eq!(FechaHora::local(n).texto(), "2026-01-02T03:04:05.000");
    }
}

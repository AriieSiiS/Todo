//! Lectura de argumentos con los mismos errores que Dart.

use std::sync::OnceLock;

use chrono::{FixedOffset, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use regex::Regex;
use serde_json::Value;
use todo_dominio::fecha::clave_dia;

use super::{Argumentos, Rechazo};

/// Ningún campo fuera de la lista.
pub(super) fn solo_estos(argumentos: &Argumentos, campos: &[&str], error: &str) -> Result<(), Rechazo> {
    if argumentos.keys().any(|k| !campos.contains(&k.as_str())) {
        return Err(Rechazo::new(error));
    }
    Ok(())
}

/// Texto de un campo; sin él (o nulo) es vacío salvo que sea obligatorio.
pub(super) fn texto(argumentos: &Argumentos, campo: &str, obligatorio: bool) -> Result<String, Rechazo> {
    match argumentos.get(campo) {
        None | Some(Value::Null) if !obligatorio => Ok(String::new()),
        Some(Value::String(t)) if !(obligatorio && t.trim().is_empty()) => Ok(t.clone()),
        _ => Err(Rechazo::new(format!("El campo {campo} debe contener texto válido."))),
    }
}

/// Verdadero o falso; sin él (o nulo), falso.
pub(super) fn opcion(argumentos: &Argumentos, campo: &str, error: &str) -> Result<bool, Rechazo> {
    match argumentos.get(campo) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(Rechazo::new(error)),
    }
}

fn fecha_invalida() -> Rechazo {
    Rechazo::new("La fecha no tiene un formato ISO 8601 válido.")
}

/// Día `AAAA-MM-DD`.
pub(super) fn dia(texto: &str) -> Result<NaiveDate, Rechazo> {
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").ok().filter(|d| clave_dia(*d) == texto).ok_or_else(fecha_invalida)
}

fn patron() -> &'static Regex {
    static PATRON: OnceLock<Regex> = OnceLock::new();
    PATRON.get_or_init(|| {
        Regex::new(r"^(\d{4}-\d{2}-\d{2})T(\d{2}):(\d{2})(?::(\d{2})(\.\d{1,6})?)?(Z|[+-]\d{2}:\d{2})?$").unwrap_or_else(|_| unreachable!("patrón fijo"))
    })
}

/// Fecha y hora ISO 8601, pasada a hora local (`DateTime.parse(...).toLocal()`).
pub(super) fn momento(texto: &str) -> Result<NaiveDateTime, Rechazo> {
    let partes = patron().captures(texto).ok_or_else(fecha_invalida)?;
    let dia = dia(&partes[1])?;
    let numero = |i: usize| partes.get(i).map_or(Some(0), |m| m.as_str().parse::<u32>().ok());
    let micros = partes.get(5).map_or(Some(0), |m| format!("{:0<6}", &m.as_str()[1..]).parse::<u32>().ok());
    let hora = match (numero(2), numero(3), numero(4), micros) {
        (Some(h), Some(m), Some(s), Some(u)) if s < 60 => NaiveTime::from_hms_micro_opt(h, m, s, u),
        _ => None,
    };
    let local = dia.and_time(hora.ok_or_else(fecha_invalida)?);
    match partes.get(6).map(|m| m.as_str()) {
        None => Ok(local),
        Some(zona) => a_local(local, zona),
    }
}

fn a_local(momento: NaiveDateTime, zona: &str) -> Result<NaiveDateTime, Rechazo> {
    let segundos = if zona == "Z" {
        0
    } else {
        let signo = if zona.starts_with('-') { -1 } else { 1 };
        let horas: i32 = zona[1..3].parse().map_err(|_| fecha_invalida())?;
        let minutos: i32 = zona[4..6].parse().map_err(|_| fecha_invalida())?;
        signo * (horas * 3600 + minutos * 60)
    };
    let desfase = FixedOffset::east_opt(segundos).ok_or_else(fecha_invalida)?;
    let instante = desfase.from_local_datetime(&momento).single().ok_or_else(fecha_invalida)?;
    Ok(instante.with_timezone(&Local).naive_local())
}

//! Avisos que deben estar programados en el sistema
//! (`TaskSchedulerService.buildPlans` de Dart).

use std::collections::HashSet;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime};
use serde_json::Value;
use todo_dominio::avisos::PlanAviso;
use todo_dominio::enumerados::{EstadoNota, EstadoTarea};
use todo_dominio::fecha::FechaHora;
use todo_dominio::tarea::Tarea;
use todo_dominio::Estado;

use crate::ajustes::Aviso;
use crate::Espacio;

/// Días por delante con avisos diarios ya programados.
const DIAS_AVISOS_DIARIOS: i64 = 45;

impl Espacio {
    /// Avisos futuros, ordenados por hora. Vacío si están desactivados.
    pub fn planes_de_aviso(&self) -> Vec<PlanAviso> {
        if !self.aviso_activo(Aviso::Activados) {
            return Vec::new();
        }
        let ahora = self.ahora();
        let mut planes = avisos_de_tareas(&self.estado, ahora);
        if self.aviso_activo(Aviso::ComienzoDelDia) {
            planes.extend(comienzos_del_dia(&self.estado, ahora));
        }
        if self.aviso_activo(Aviso::CierreDelDia) {
            planes.extend(cierres_del_dia(&self.estado, ahora));
        }
        planes.extend(avisos_de_cobro(&self.estado, ahora));
        planes.sort_by_key(|p| p.cuando);
        planes
    }

    /// Cuántos de esos avisos son de tareas (`scheduledTaskNotificationCount`).
    pub fn avisos_de_tareas_programados(&self) -> usize {
        self.planes_de_aviso().iter().filter(|p| p.tarea.is_some()).count()
    }
}

fn avisos_de_tareas(estado: &Estado, ahora: NaiveDateTime) -> Vec<PlanAviso> {
    let mut planes = Vec::new();
    for tarea in &estado.tareas {
        let Some(programada) = tarea.programada.as_ref().map(FechaHora::en_local) else { continue };
        if tarea.estado != EstadoTarea::Activa || en_rutina_pausada(estado, tarea) {
            continue;
        }
        let mut vistas = HashSet::new();
        for regla in reglas(tarea).filter(|r| booleano(r, "enabled")) {
            let cuando = disparo(regla, programada);
            if cuando > ahora && vistas.insert(cuando) {
                planes.push(aviso_de_tarea(tarea, regla, cuando, programada));
            }
        }
    }
    planes
}

/// Reglas de aviso; los datos antiguos solo tienen `reminderRule`.
fn reglas(tarea: &Tarea) -> impl Iterator<Item = &Value> {
    let antigua = if tarea.avisos.is_empty() { tarea.aviso_antiguo.as_ref().filter(|v| v.is_object()) } else { None };
    tarea.avisos.iter().chain(antigua)
}

fn disparo(regla: &Value, programada: NaiveDateTime) -> NaiveDateTime {
    if regla.get("triggerMode").and_then(Value::as_str) == Some("atTime") {
        return programada;
    }
    let minutos = regla.get("minutesBefore").and_then(Value::as_i64).unwrap_or(30);
    programada - Duration::minutes(minutos)
}

fn aviso_de_tarea(tarea: &Tarea, regla: &Value, cuando: NaiveDateTime, programada: NaiveDateTime) -> PlanAviso {
    PlanAviso {
        id: hash(&format!("{}:{}", tarea.id, cuando)) & 0x7fff_ffff,
        titulo: tarea.titulo.clone(),
        cuerpo: format!("Programada para las {}", programada.format("%H:%M")),
        cuando,
        tarea: Some(tarea.id.clone()),
        importante: regla.get("deliveryMode").and_then(Value::as_str) == Some("important"),
    }
}

/// La tarea o alguna superior es una rutina pausada (archivada y en pausa).
fn en_rutina_pausada(estado: &Estado, tarea: &Tarea) -> bool {
    let mut vistas = HashSet::new();
    let mut actual = Some(tarea);
    while let Some(t) = actual {
        if !vistas.insert(t.id.as_str()) {
            break;
        }
        if t.rutina_pausada && t.estado == EstadoTarea::Archivada {
            return true;
        }
        actual = t.tarea_padre.as_deref().and_then(|id| estado.tarea(id));
    }
    false
}

/// Una hora concreta de cada uno de los próximos días que aún no ha pasado.
fn cada_dia(ahora: NaiveDateTime, hora: u32) -> impl Iterator<Item = NaiveDateTime> {
    let hora = NaiveTime::from_hms_opt(hora.min(23), 0, 0).unwrap_or(NaiveTime::MIN);
    (0..DIAS_AVISOS_DIARIOS).map(move |d| (ahora.date() + Duration::days(d)).and_time(hora)).filter(move |c| *c > ahora)
}

fn comienzos_del_dia(estado: &Estado, ahora: NaiveDateTime) -> Vec<PlanAviso> {
    let activas = estado.tareas.iter().filter(|t| t.estado == EstadoTarea::Activa && !en_rutina_pausada(estado, t)).count();
    let cuerpo = format!("Tienes {activas} tareas activas para revisar.");
    cada_dia(ahora, estado.ajustes_dia.siguiente_dia_visible)
        .map(|cuando| diario(100_000_000, "Comienza tu día real", &cuerpo, cuando))
        .collect()
}

fn cierres_del_dia(estado: &Estado, ahora: NaiveDateTime) -> Vec<PlanAviso> {
    let pendientes = estado.notas.iter().filter(|n| n.estado == EstadoNota::Bandeja).count();
    if pendientes == 0 {
        return Vec::new();
    }
    let fin = estado.ajustes_dia.fin_del_dia;
    let hora = if fin == 0 { 23 } else { fin - 1 };
    let cuerpo = format!("Todavía tienes {pendientes} notas sin procesar.");
    cada_dia(ahora, hora).map(|cuando| diario(200_000_000, "Notas pendientes antes del cierre del día", &cuerpo, cuando)).collect()
}

fn diario(base: u32, titulo: &str, cuerpo: &str, cuando: NaiveDateTime) -> PlanAviso {
    PlanAviso { id: base + clave_dia(cuando.date()), titulo: titulo.into(), cuerpo: cuerpo.into(), cuando, tarea: None, importante: false }
}

/// Aviso de cobro de cada pago fijo o suscripción, a las 9:00.
fn avisos_de_cobro(estado: &Estado, ahora: NaiveDateTime) -> Vec<PlanAviso> {
    let pagos = estado.extra.get("fixedPayments").and_then(Value::as_array);
    pagos.into_iter().flatten().filter_map(|pago| aviso_de_cobro(pago, ahora)).collect()
}

fn aviso_de_cobro(pago: &Value, ahora: NaiveDateTime) -> Option<PlanAviso> {
    let antelacion = pago.get("reminderDaysBefore").and_then(Value::as_i64).unwrap_or(3);
    if !pago.get("isActive").and_then(Value::as_bool).unwrap_or(true) || antelacion <= 0 {
        return None;
    }
    let cobro = FechaHora::leer(pago.get("nextPaymentDate")?.as_str()?)?.componentes().date();
    let cuando = (cobro - Duration::days(antelacion)).and_time(NaiveTime::from_hms_opt(9, 0, 0)?);
    if cuando <= ahora {
        return None;
    }
    let nombre = pago.get("name").and_then(Value::as_str).unwrap_or_default();
    let id = pago.get("id").and_then(Value::as_str).unwrap_or_default();
    let importe = format!("{:.2}", pago.get("amount").and_then(Value::as_f64).unwrap_or(0.0)).replace('.', ",");
    let plazo = if antelacion == 1 { "mañana".to_owned() } else { format!("dentro de {antelacion} días") };
    Some(PlanAviso {
        id: 300_000_000 + (hash(&format!("{id}:{}", clave_dia(cobro))) & 0x0fff_ffff),
        titulo: format!("Próximo cobro: {nombre}"),
        cuerpo: format!("Se cobra {plazo} ({importe} €)."),
        cuando,
        tarea: None,
        importante: false,
    })
}

fn booleano(valor: &Value, clave: &str) -> bool {
    valor.get(clave).and_then(Value::as_bool).unwrap_or(false)
}

/// `AAAAMMDD` (`_dateKey` de Dart).
fn clave_dia(fecha: NaiveDate) -> u32 {
    fecha.year().max(0).unsigned_abs() * 10_000 + fecha.month() * 100 + fecha.day()
}

/// FNV-1a de 32 bits: estable entre arranques, al contrario que `hashCode`.
fn hash(texto: &str) -> u32 {
    texto.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

#[cfg(test)]
#[path = "avisos_pruebas.rs"]
mod pruebas;

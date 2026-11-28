//! Resumen semanal (`todo_workspace_resumen.dart`). Solo se calcula al pedirlo.
//!
//! Gastos, enfoque, diario y viajes no se migran como pantallas, pero el
//! resumen los sigue contando: se leen tal cual del JSON guardado.

use std::fmt::Write as _;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use serde_json::Value;
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoTarea};
use todo_dominio::fecha::FechaHora;

use crate::formato;
use crate::Espacio;

/// Semana `[inicio, fin)` comparada por instantes, como `isBefore` de Dart.
struct Semana {
    inicio: NaiveDateTime,
    fin: NaiveDateTime,
}

impl Semana {
    fn contiene(&self, f: &FechaHora) -> bool {
        let i = f.instante();
        i >= FechaHora::local(self.inicio).instante() && i < FechaHora::local(self.fin).instante()
    }

    fn contiene_texto(&self, texto: Option<&str>) -> bool {
        texto.and_then(FechaHora::leer).is_some_and(|f| self.contiene(&f))
    }
}

fn dia(d: NaiveDate) -> String {
    format!("{} de {}", d.day(), formato::mes_largo(d))
}

fn decimal(valor: f64, cifras: usize) -> String {
    format!("{valor:.cifras$}").replace('.', ",")
}

fn dinero(valor: f64) -> String {
    format!("{} €", decimal(valor, 2))
}

fn duracion(segundos: i64) -> String {
    let minutos = segundos / 60;
    if minutos < 60 {
        return format!("{minutos} min");
    }
    format!("{} h {:02} min", minutos / 60, minutos % 60)
}

fn texto<'a>(v: &'a Value, clave: &str) -> Option<&'a str> {
    v.get(clave).and_then(Value::as_str)
}

fn numero(v: &Value, clave: &str) -> f64 {
    v.get(clave).and_then(Value::as_f64).unwrap_or(0.0)
}

fn fecha(v: &Value, clave: &str) -> Option<NaiveDate> {
    texto(v, clave).and_then(FechaHora::leer).map(|f| f.dia())
}

impl Espacio {
    /// Lunes de la semana del día lógico (`weekStartFor`).
    pub fn inicio_semana(&self) -> NaiveDate {
        let hoy = self.dia_logico();
        hoy - Duration::days(i64::from(hoy.weekday().num_days_from_monday()))
    }

    fn lista_extra(&self, clave: &str) -> &[Value] {
        self.estado.extra.get(clave).and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }

    /// `buildWeeklySummary`: texto con formato Markdown sencillo.
    pub fn resumen_semanal(&self, inicio: NaiveDate) -> String {
        let fin = inicio + Duration::days(7);
        let semana = Semana { inicio: inicio.and_time(NaiveDateTime::default().time()), fin: fin.and_time(NaiveDateTime::default().time()) };
        let ultimo = fin - Duration::days(1);
        let mut s = format!("# Resumen de la semana\n{} – {} de {}\n\n", dia(inicio), dia(ultimo), ultimo.year());
        self.resumen_tareas(&mut s, &semana);
        self.resumen_biblioteca(&mut s, &semana);
        self.resumen_gastos(&mut s, &semana, fin);
        self.resumen_enfoque(&mut s, &semana);
        self.resumen_diario(&mut s, &semana);
        self.resumen_viajes(&mut s, inicio, fin);
        s.trim_end().to_owned()
    }

    fn resumen_tareas(&self, s: &mut String, semana: &Semana) {
        let mut hechas: Vec<&str> = Vec::new();
        for tarea in self.estado.tareas.iter().filter(|t| !t.es_subtarea()) {
            if tarea.recurrencia.es_recurrente() {
                let veces = tarea.ocurrencias_completadas.values().filter(|v| semana.contiene_texto(v.as_str())).count();
                hechas.extend(std::iter::repeat_n(tarea.titulo.as_str(), veces));
            } else if tarea.estado == EstadoTarea::Completada && tarea.completada_en.as_ref().is_some_and(|f| semana.contiene(f)) {
                hechas.push(&tarea.titulo);
            }
        }
        s.push_str("## Tareas\n");
        if hechas.is_empty() {
            s.push_str("No hay tareas completadas esta semana.\n");
        } else {
            let _ = writeln!(s, "Has completado {}.", hechas.len());
            for titulo in hechas.iter().take(10) {
                let _ = writeln!(s, "- {titulo}");
            }
            if hechas.len() > 10 {
                let _ = writeln!(s, "- … y {} más", hechas.len() - 10);
            }
        }
        let completada_en_semana =
            |t: &&todo_dominio::tarea::Tarea| t.estado == EstadoTarea::Completada && t.completada_en.as_ref().is_some_and(|f| semana.contiene(f));
        let plantas = self.estado.tareas.iter().filter(|t| t.planta_origen.is_some()).filter(completada_en_semana).count();
        if plantas > 0 {
            let _ = writeln!(s, "Cuidados de plantas hechos: {plantas}.");
        }
        let inicio = FechaHora::local(semana.inicio).instante();
        let atrasadas = self
            .estado
            .tareas
            .iter()
            .filter(|t| !t.es_subtarea() && t.estado == EstadoTarea::Activa && t.programada.as_ref().is_some_and(|p| p.instante() < inicio))
            .count();
        if atrasadas > 0 {
            let _ = writeln!(s, "Tareas activas con fecha anterior a la semana: {atrasadas}.");
        }
        s.push('\n');
    }

    fn resumen_biblioteca(&self, s: &mut String, semana: &Semana) {
        let terminadas: Vec<_> = self
            .estado
            .biblioteca
            .iter()
            .filter(|b| b.estado == EstadoBiblioteca::Completado && semana.contiene_texto(b.completado.as_ref().map(todo_dominio::fecha::FechaHora::texto)))
            .collect();
        s.push_str("## Biblioteca\n");
        if terminadas.is_empty() {
            s.push_str("No has terminado nada esta semana.\n");
        }
        for b in terminadas {
            let nota = b.valoracion.map(|v| format!(" ({})", decimal(v, 1))).unwrap_or_default();
            let _ = writeln!(s, "- {}{nota}", b.titulo);
        }
        s.push('\n');
    }

    fn resumen_gastos(&self, s: &mut String, semana: &Semana, fin: NaiveDate) {
        let gastos: Vec<&Value> = self.lista_extra("expenses").iter().filter(|g| semana.contiene_texto(texto(g, "date"))).collect();
        s.push_str("## Gastos\n");
        if gastos.is_empty() {
            s.push_str("No hay gastos registrados.\n");
        } else {
            let total: f64 = gastos.iter().map(|g| numero(g, "amount")).sum();
            let _ = writeln!(s, "Total: {} en {} gastos.", dinero(total), gastos.len());
            let mut por_categoria: Vec<(String, f64)> = Vec::new();
            for g in &gastos {
                let nombre = self.categoria_gasto(texto(g, "categoryId")).unwrap_or("Sin categoría");
                match por_categoria.iter_mut().find(|(n, _)| n == nombre) {
                    Some((_, suma)) => *suma += numero(g, "amount"),
                    None => por_categoria.push((nombre.to_owned(), numero(g, "amount"))),
                }
            }
            por_categoria.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (nombre, suma) in por_categoria.iter().take(3) {
                let _ = writeln!(s, "- {nombre}: {}", dinero(*suma));
            }
        }
        self.cobros_proximos(s, fin);
        s.push('\n');
    }

    fn categoria_gasto(&self, id: Option<&str>) -> Option<&str> {
        let id = id?;
        self.lista_extra("expenseCategories").iter().find(|c| texto(c, "id") == Some(id)).and_then(|c| texto(c, "name"))
    }

    /// Pagos fijos activos con cobro en la semana siguiente.
    fn cobros_proximos(&self, s: &mut String, fin: NaiveDate) {
        let hasta = fin + Duration::days(7);
        let mut pagos: Vec<(NaiveDate, &Value)> = self
            .lista_extra("fixedPayments")
            .iter()
            .filter(|p| p.get("isActive").and_then(Value::as_bool).unwrap_or(true))
            .filter_map(|p| Some((fecha(p, "nextPaymentDate")?, p)))
            .filter(|(d, _)| *d >= fin && *d < hasta)
            .collect();
        if pagos.is_empty() {
            return;
        }
        pagos.sort_by_key(|(d, _)| *d);
        s.push_str("Cobros de la semana próxima:\n");
        for (d, p) in pagos {
            let _ = writeln!(s, "- {}: {} ({})", texto(p, "name").unwrap_or_default(), dinero(numero(p, "amount")), dia(d));
        }
    }

    fn resumen_enfoque(&self, s: &mut String, semana: &Semana) {
        let sesiones: Vec<&Value> = self.lista_extra("focusSessions").iter().filter(|f| semana.contiene_texto(texto(f, "startedAt"))).collect();
        let segundos: i64 = sesiones.iter().map(|f| f.get("actualSeconds").and_then(Value::as_i64).unwrap_or(0)).sum();
        s.push_str("## Enfoque\n");
        if segundos == 0 {
            s.push_str("No has registrado sesiones.\n");
        } else {
            let _ = writeln!(s, "{} repartidos en {} sesiones.", duracion(segundos), sesiones.len());
        }
        s.push('\n');
    }

    fn resumen_diario(&self, s: &mut String, semana: &Semana) {
        let entradas: Vec<&Value> = self.lista_extra("journalEntries").iter().filter(|e| semana.contiene_texto(texto(e, "date"))).collect();
        let animos: Vec<i64> = entradas.iter().map(|e| e.get("mood").and_then(Value::as_i64).unwrap_or(0).clamp(0, 5)).filter(|&m| m > 0).collect();
        s.push_str("## Diario\n");
        if entradas.is_empty() {
            s.push_str("No has escrito entradas.\n");
        } else {
            let _ = write!(s, "Entradas: {} de 7 días.", entradas.len());
            if !animos.is_empty() {
                let media = animos.iter().sum::<i64>() as f64 / animos.len() as f64;
                let _ = write!(s, " Ánimo medio: {} de 5.", decimal(media, 1));
            }
            s.push('\n');
        }
        s.push('\n');
    }

    fn resumen_viajes(&self, s: &mut String, inicio: NaiveDate, fin: NaiveDate) {
        let hasta = fin + Duration::days(7);
        let viajes: Vec<(&Value, NaiveDate, NaiveDate)> = self
            .lista_extra("trips")
            .iter()
            .filter(|v| !v.get("archived").and_then(Value::as_bool).unwrap_or(false))
            .filter_map(|v| {
                let ida = fecha(v, "startDate")?;
                Some((v, ida, fecha(v, "endDate").unwrap_or(ida)))
            })
            .filter(|(_, ida, vuelta)| *ida <= hasta && *vuelta >= inicio)
            .collect();
        if viajes.is_empty() {
            return;
        }
        s.push_str("## Viajes\n");
        for (v, ida, vuelta) in viajes {
            let destino = texto(v, "destination").filter(|d| !d.is_empty()).map(|d| format!(" ({d})")).unwrap_or_default();
            let _ = writeln!(s, "- {}{destino}: {} – {}", texto(v, "name").unwrap_or_default(), dia(ida), dia(vuelta));
        }
    }
}

//! Datos del Wrapped de videojuegos (`resumen_juegos.dart`).

use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike};
use serde_json::Value;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};

use super::libros::{racha, Racha};
use super::modelo::AjustesTipo;
use super::obras::{obras_de, Comun, Criterio, Entrada, Obra};
use super::pantalla::contar;

/// Logros y horas guardados en disco por la conexión de Steam, por appid.
#[derive(Clone, Debug, Default)]
pub struct DatosSteam {
    /// Contenido de cada `logros.json`.
    pub logros: HashMap<u64, Value>,
    /// Minutos del plan familiar (`horas_familia.json`).
    pub minutos: HashMap<u64, f64>,
}

/// Un logro desbloqueado en el año.
#[derive(Clone, Debug)]
pub struct Logro<'a> {
    pub juego: Obra<'a>,
    pub nombre: String,
    pub descripcion: String,
    pub cuando: DateTime<Local>,
    /// Porcentaje de jugadores que lo tienen (rareza).
    pub porcentaje_global: Option<f64>,
    pub icono: Option<String>,
}

/// Juego con sus logros del año y sus horas en Steam.
#[derive(Clone, Debug)]
pub struct JuegoConLogros<'a> {
    pub juego: Obra<'a>,
    pub del_anio: usize,
    pub desbloqueados: usize,
    pub total: usize,
    /// Minutos jugados en total según Steam (no solo en el año).
    pub minutos: Option<f64>,
    /// Día del último logro si se consiguieron todos.
    pub completado_en: Option<DateTime<Local>>,
}

impl JuegoConLogros<'_> {
    pub fn porcentaje(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.desbloqueados as f64 / self.total as f64 * 100.0
        }
    }
}

/// Id de Steam de un juego, de su enlace o de su nota («Steam appid: N»).
pub fn app_de_juego(juego: &ElementoBiblioteca) -> Option<u64> {
    let digitos = |t: &str| t.trim_start().split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok());
    let enlace = juego.enlace.as_deref().and_then(|e| e.split("store.steampowered.com/app/").nth(1)).and_then(digitos);
    let nota = juego.ficha.note.as_deref().and_then(|n| {
        let i = n.to_lowercase().find("steam appid:")?;
        digitos(&n[i + "steam appid:".len()..])
    });
    enlace.or(nota)
}

#[derive(Clone, Debug, Default)]
pub struct ResumenJuegos<'a> {
    pub comun: Comun<'a>,
    pub logros: Vec<Logro<'a>>,
    pub por_logros: Vec<JuegoConLogros<'a>>,
    pub logros_por_dia: BTreeMap<NaiveDate, usize>,
    pub logros_por_hora: [usize; 24],
    pub logros_por_dia_semana: [usize; 7],
    pub logros_por_mes: [usize; 12],
    pub logro_mas_raro: Option<Logro<'a>>,
    pub dia_record: Option<NaiveDate>,
    pub logros_dia_record: usize,
    pub juego_dia_record: Option<Obra<'a>>,
    pub racha: Racha,
    /// Juegos con todos los logros, conseguidos este año.
    pub completados: Vec<JuegoConLogros<'a>>,
    /// Jugados este año, por horas totales en Steam.
    pub por_horas: Vec<JuegoConLogros<'a>>,
    pub plataformas: Vec<(String, usize)>,
}

struct PorLogros<'r, 'a> {
    por_logros: &'r [JuegoConLogros<'a>],
    por_horas: &'r [JuegoConLogros<'a>],
}

impl<'a> Criterio<'a> for PorLogros<'_, 'a> {
    fn peso(&self, obra: Obra<'a>) -> i64 {
        let logros = self.por_logros.iter().find(|j| j.juego.id == obra.id).map_or(0, |j| j.del_anio as i64);
        let minutos = self.por_horas.iter().find(|j| j.juego.id == obra.id).and_then(|j| j.minutos).unwrap_or(0.0);
        logros * 600 + minutos.round() as i64
    }

    fn creador(&self, obra: Obra<'a>) -> Option<&'a str> {
        obra.ficha.developer.as_deref()
    }

    fn destacado_sin_nota(&self, terminados: &[Obra<'a>]) -> Option<Obra<'a>> {
        let con_logros = terminados.iter().copied().filter(|j| self.por_logros.iter().any(|p| p.juego.id == j.id && p.del_anio > 0));
        con_logros
            .fold(None, |m: Option<Obra<'a>>, j| if m.is_some_and(|m| self.peso(m) >= self.peso(j)) { m } else { Some(j) })
            .or_else(|| terminados.last().copied())
    }
}

impl<'a> ResumenJuegos<'a> {
    pub fn calcular(entrada: Entrada<'a>, steam: &DatosSteam, ajustes: AjustesTipo) -> Self {
        let juegos = obras_de(entrada.biblioteca, |e| e.tipo == TipoBiblioteca::Juego, &ajustes);
        let mut r = ResumenJuegos { comun: Comun::nuevo(entrada.anio, ajustes, &juegos), ..Self::default() };
        r.calcular_steam(&juegos, steam);
        let criterio = PorLogros { por_logros: &r.por_logros, por_horas: &r.por_horas };
        r.comun.completar(entrada, &juegos, |m| m.tipo == TipoBiblioteca::Juego, &criterio);
        let plataformas = r.comun.terminados.iter().filter_map(|j| j.ficha.platform.as_deref().map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned));
        r.plataformas = contar(plataformas);
        r
    }

    pub fn hay_logros(&self) -> bool {
        !self.logros.is_empty()
    }

    pub fn hay_datos(&self) -> bool {
        !self.comun.terminados.is_empty() || self.hay_logros()
    }

    pub fn minutos_jugados(&self) -> f64 {
        self.por_horas.iter().filter_map(|j| j.minutos).sum()
    }

    pub fn logros_de(&self, juego: Obra<'_>) -> usize {
        self.por_logros.iter().find(|j| j.juego.id == juego.id).map_or(0, |j| j.del_anio)
    }

    pub fn minutos_de(&self, juego: Obra<'_>) -> Option<f64> {
        self.por_horas.iter().find(|j| j.juego.id == juego.id).and_then(|j| j.minutos)
    }

    pub fn criterio(&self) -> impl Criterio<'a> + '_ {
        PorLogros { por_logros: &self.por_logros, por_horas: &self.por_horas }
    }

    fn calcular_steam(&mut self, juegos: &[Obra<'a>], steam: &DatosSteam) {
        let anio = self.comun.anio;
        let mut jugados: Vec<&str> = self.comun.terminados.iter().map(|j| j.id.as_str()).collect();
        jugados.extend(juegos.iter().filter(|j| j.estado == EstadoBiblioteca::EnCurso).map(|j| j.id.as_str()));
        for &juego in juegos {
            let app = app_de_juego(juego);
            let datos = app.and_then(|a| steam.logros.get(&a));
            let info = self.logros_del_juego(juego, datos);
            if info.del_anio > 0 {
                jugados.push(juego.id.as_str());
            }
            let guardados = datos.and_then(|d| d.get("playtime_minutes")).and_then(Value::as_f64);
            let minutos = app.and_then(|a| guardados.or_else(|| steam.minutos.get(&a).copied()));
            let info = JuegoConLogros { minutos, ..info };
            if info.del_anio > 0 {
                self.por_logros.push(info.clone());
            }
            if jugados.contains(&juego.id.as_str()) && minutos.unwrap_or(0.0) > 0.0 {
                self.por_horas.push(info.clone());
            }
            if info.completado_en.is_some_and(|c| c.year() == anio) {
                self.completados.push(info);
            }
        }
        self.por_logros.sort_by_key(|j| std::cmp::Reverse(j.del_anio));
        self.por_horas.sort_by(|a, b| b.minutos.unwrap_or(0.0).total_cmp(&a.minutos.unwrap_or(0.0)));
        self.logros.sort_by_key(|l| l.cuando);
        self.calcular_records();
    }

    /// Recorre los logros de un juego y apunta los del año.
    fn logros_del_juego(&mut self, juego: Obra<'a>, datos: Option<&Value>) -> JuegoConLogros<'a> {
        let mut info = JuegoConLogros { juego, del_anio: 0, desbloqueados: 0, total: 0, minutos: None, completado_en: None };
        let mut ultimo: Option<DateTime<Local>> = None;
        let lista = datos.and_then(|d| d.get("achievements")).and_then(Value::as_array);
        for a in lista.into_iter().flatten().filter(|a| a.is_object()) {
            info.total += 1;
            if a.get("unlocked") != Some(&Value::Bool(true)) {
                continue;
            }
            info.desbloqueados += 1;
            let Some(cuando) = a.get("unlock_time").and_then(Value::as_i64).filter(|t| *t > 0).and_then(|t| DateTime::from_timestamp(t, 0)) else { continue };
            let cuando = cuando.with_timezone(&Local);
            ultimo = ultimo.max(Some(cuando));
            if cuando.year() == self.comun.anio {
                info.del_anio += 1;
                self.apuntar(juego, a, cuando);
            }
        }
        info.completado_en = ultimo.filter(|_| info.total > 0 && info.desbloqueados == info.total);
        info
    }

    fn apuntar(&mut self, juego: Obra<'a>, a: &Value, cuando: DateTime<Local>) {
        let texto = |c: &str| {
            a.get(c)
                .map(|v| v.as_str().map_or_else(|| if v.is_null() { String::new() } else { v.to_string() }, str::to_owned))
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        let logro = Logro {
            juego,
            nombre: texto("name"),
            descripcion: texto("description"),
            cuando,
            porcentaje_global: a.get("global_percent").and_then(Value::as_f64),
            icono: a.get("icon_path").and_then(Value::as_str).map(str::to_owned),
        };
        *self.logros_por_dia.entry(cuando.date_naive()).or_default() += 1;
        self.logros_por_hora[cuando.hour() as usize] += 1;
        self.logros_por_dia_semana[cuando.weekday().num_days_from_monday() as usize] += 1;
        self.logros_por_mes[cuando.month0() as usize] += 1;
        if let Some(rareza) = logro.porcentaje_global.filter(|r| *r > 0.0) {
            if self.logro_mas_raro.as_ref().is_none_or(|m| rareza < m.porcentaje_global.unwrap_or(101.0)) {
                self.logro_mas_raro = Some(logro.clone());
            }
        }
        self.logros.push(logro);
    }

    fn calcular_records(&mut self) {
        for (&dia, &n) in &self.logros_por_dia {
            if n > self.logros_dia_record {
                self.logros_dia_record = n;
                self.dia_record = Some(dia);
            }
        }
        if let Some(dia) = self.dia_record {
            let del_dia: Vec<String> = self.logros.iter().filter(|l| l.cuando.date_naive() == dia).map(|l| l.juego.id.clone()).collect();
            let cuenta = contar(del_dia.into_iter());
            let primero = cuenta.iter().map(|(_, n)| *n).max().and_then(|max| {
                self.logros.iter().filter(|l| l.cuando.date_naive() == dia).find(|l| cuenta.iter().any(|(id, n)| *id == l.juego.id && *n == max))
            });
            self.juego_dia_record = primero.map(|l| l.juego);
        }
        self.racha = racha(self.logros_por_dia.keys().copied());
    }
}

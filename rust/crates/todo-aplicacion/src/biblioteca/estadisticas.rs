//! Estadísticas de lectura de KOReader (`ReadingStatisticsSummary`,
//! `BookStatisticsPanel` y sus gráficas).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Timelike};
use serde_json::Value;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;

/// Una hora de lectura (`ReadingPeriod`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Periodo {
    pub inicio: i64,
    pub segundos: i64,
    pub paginas: i64,
}

impl Periodo {
    fn de(v: &Value) -> Option<Self> {
        let n = |clave: &str| v.get(clave).and_then(Value::as_i64).filter(|n| *n >= 0);
        Some(Self { inicio: n("start")?, segundos: n("seconds")?, paginas: n("pages")? })
    }

    pub fn local(&self) -> DateTime<Local> {
        DateTime::from_timestamp(self.inicio, 0).unwrap_or_default().with_timezone(&Local)
    }
}

/// Las horas de un documento (`BookReadingStatistics`).
#[derive(Clone, Debug, Default)]
pub struct Fuente {
    pub unidad: &'static str,
    pub periodos: Vec<Periodo>,
}

fn unidad(v: Option<&str>) -> &'static str {
    match v {
        Some("screen") => "screen",
        Some("page") => "page",
        Some("estimated_page") => "estimated_page",
        _ => "unknown",
    }
}

/// Las estadísticas guardadas en la lectura del libro, con su clave y
/// cuándo se leyeron (`observedAt`).
pub fn fuentes_con_clave(e: &ElementoBiblioteca) -> Vec<(String, i64, Fuente)> {
    let Some(mapa) = e.lectura().and_then(|l| l.0.get("statistics")).and_then(Value::as_object) else { return Vec::new() };
    mapa.iter()
        .map(|(clave, f)| {
            let fuente = Fuente {
                unidad: unidad(f.get("pageUnit").and_then(Value::as_str)),
                periodos: f.get("periods").and_then(Value::as_array).map(|l| l.iter().filter_map(Periodo::de).collect()).unwrap_or_default(),
            };
            (clave.clone(), f.get("observedAt").and_then(Value::as_i64).unwrap_or(0), fuente)
        })
        .collect()
}

/// Las estadísticas guardadas en la lectura del libro.
pub fn fuentes(e: &ElementoBiblioteca) -> Vec<Fuente> {
    fuentes_con_clave(e).into_iter().map(|(_, _, f)| f).collect()
}

/// Cada fuente una sola vez, la del libro que la vio por última vez
/// (`latestReadingSources`), en el orden en que aparecen.
pub fn recientes<'a>(libros: &[&'a ElementoBiblioteca]) -> Vec<(&'a ElementoBiblioteca, Fuente)> {
    let mut lista: Vec<(String, i64, &ElementoBiblioteca, Fuente)> = Vec::new();
    for &libro in libros {
        for (clave, visto, fuente) in fuentes_con_clave(libro) {
            match lista.iter_mut().find(|(c, ..)| *c == clave) {
                Some(hueco) if visto >= hueco.1 => *hueco = (clave, visto, libro, fuente),
                Some(_) => {}
                None => lista.push((clave, visto, libro, fuente)),
            }
        }
    }
    lista.into_iter().map(|(_, _, libro, fuente)| (libro, fuente)).collect()
}

/// Si la fuente tiene mapa de páginas (`readingStatisticsHasPageMap`).
pub fn con_mapa(f: &Fuente) -> bool {
    matches!(f.unidad, "page" | "estimated_page")
}

/// La unidad común de las fuentes con páginas (`_statisticsPageUnit`).
pub fn unidad_comun(fuentes: &[Fuente]) -> &'static str {
    let unidades: BTreeSet<&str> =
        fuentes.iter().filter(|f| f.periodos.iter().any(|p| p.paginas > 0)).map(|f| if f.unidad == "estimated_page" { "page" } else { f.unidad }).collect();
    match unidades.len() {
        0 => "page",
        1 => unidades.into_iter().next().unwrap_or("page"),
        _ => "unknown",
    }
}

/// `_statisticsPageTitle`.
pub fn titulo_paginas(unidad: &str) -> &'static str {
    match unidad {
        "screen" => "Pantallas leídas",
        "page" | "estimated_page" => "Páginas leídas",
        _ => "Posiciones registradas",
    }
}

/// `readingPageUnitLabel`.
pub fn etiqueta_unidad(unidad: &str, plural: bool) -> &'static str {
    match (unidad, plural) {
        ("screen", false) => "pantalla",
        ("screen", true) => "pantallas",
        ("page" | "estimated_page", false) => "página",
        ("page" | "estimated_page", true) => "páginas",
        (_, false) => "posición",
        (_, true) => "posiciones",
    }
}

/// `readingDuration`: «0 min», «<1 min», «12 min», «2 h 5 min».
pub fn duracion(segundos: i64) -> String {
    match segundos {
        0 => "0 min".to_owned(),
        s if s < 60 => "<1 min".to_owned(),
        s if s < 3600 => format!("{} min", s / 60),
        s => {
            let minutos = s / 60;
            if minutos % 60 == 0 {
                format!("{} h", minutos / 60)
            } else {
                format!("{} h {} min", minutos / 60, minutos % 60)
            }
        }
    }
}

/// Duración corta de las barras por meses: «45 m», «2 h», «2.5 h».
pub fn corta(segundos: i64) -> String {
    let minutos = (segundos as f64 / 60.0).round() as i64;
    if minutos < 60 {
        format!("{minutos} m")
    } else if minutos % 60 == 0 {
        format!("{} h", minutos / 60)
    } else {
        format!("{:.1} h", minutos as f64 / 60.0)
    }
}

/// `_readingDate`: día/mes/año.
pub fn fecha(d: NaiveDate) -> String {
    format!("{}/{}/{}", d.day(), d.month(), d.year())
}

/// `ReadingStatisticsSummary`.
#[derive(Clone, Debug, Default)]
pub struct Resumen {
    pub segundos: i64,
    pub paginas: i64,
    pub diarios: BTreeMap<NaiveDate, i64>,
    pub mensuales: [i64; 12],
}

impl Resumen {
    pub fn de(fuentes: &[Fuente], anio: Option<i32>) -> Self {
        let mut r = Self::default();
        for p in fuentes.iter().flat_map(|f| &f.periodos).filter(|p| p.segundos > 0) {
            let momento = p.local();
            if anio.is_some_and(|a| a != momento.year()) {
                continue;
            }
            r.segundos += p.segundos;
            r.paginas += p.paginas;
            *r.diarios.entry(momento.date_naive()).or_default() += p.segundos;
            r.mensuales[momento.month0() as usize] += p.segundos;
        }
        r
    }

    pub fn dias(&self) -> usize {
        self.diarios.len()
    }

    pub fn mejor_racha(&self) -> usize {
        let (mut mejor, mut actual, mut anterior) = (0, 0, None::<NaiveDate>);
        for &d in self.diarios.keys() {
            actual = if anterior.is_some_and(|a| a + Duration::days(1) == d) { actual + 1 } else { 1 };
            mejor = mejor.max(actual);
            anterior = Some(d);
        }
        mejor
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarcaLectura {
    Inicio,
    Fin,
}

impl MarcaLectura {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Inicio => "Primera lectura",
            Self::Fin => "Lectura terminada",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HitosLectura {
    pub inicio: Option<NaiveDate>,
    pub fin: Option<NaiveDate>,
}

impl HitosLectura {
    pub fn fechas(self) -> impl Iterator<Item = (MarcaLectura, NaiveDate)> {
        [(MarcaLectura::Inicio, self.inicio), (MarcaLectura::Fin, self.fin)].into_iter().filter_map(|(marca, dia)| dia.map(|dia| (marca, dia)))
    }

    pub fn en(self, dia: NaiveDate) -> impl Iterator<Item = MarcaLectura> {
        self.fechas().filter_map(move |(marca, fecha)| (fecha == dia).then_some(marca))
    }

    /// La finalización puede quedar fuera de las sesiones registradas.
    pub fn intervalo(self, diarios: &BTreeMap<NaiveDate, i64>, hoy: NaiveDate) -> (NaiveDate, NaiveDate) {
        let fechas = [diarios.keys().next().copied(), diarios.keys().next_back().copied(), self.fin].into_iter().flatten();
        (fechas.clone().min().unwrap_or(hoy), fechas.max().unwrap_or(hoy))
    }
}

#[derive(Clone, Debug)]
pub struct DiasMarcados {
    pub fechas: Vec<NaiveDate>,
    pub hitos: HitosLectura,
}

/// Una gráfica de barras (`_ReadingBars`).
#[derive(Clone, Debug, Default)]
pub struct Barras {
    pub titulo: &'static str,
    pub valores: Vec<i64>,
    pub etiquetas: Vec<String>,
    pub avisos: Vec<String>,
    /// Se rotula una de cada tantas barras.
    pub cada: usize,
    pub dias: Option<DiasMarcados>,
}

pub struct MesLectura {
    pub fecha: NaiveDate,
    pub segundos: i64,
    pub marca: Option<MarcaLectura>,
}

fn primer_dia_del_mes(dia: NaiveDate) -> NaiveDate {
    dia - Duration::days(i64::from(dia.day0()))
}

/// Todo lo que pinta la pestaña Estadísticas de un libro.
#[derive(Clone, Debug, Default)]
pub struct Estadisticas {
    pub unidad: &'static str,
    pub resumen: Resumen,
    pub paginas_diarias: BTreeMap<NaiveDate, i64>,
    pub horas: [i64; 24],
    pub anio: i32,
    pub fin: Option<NaiveDate>,
}

impl Estadisticas {
    pub fn de(e: &ElementoBiblioteca, hoy: NaiveDate) -> Self {
        let fuentes = fuentes(e);
        let resumen = Resumen::de(&fuentes, None);
        let mut paginas_diarias = BTreeMap::new();
        let mut horas = [0; 24];
        for p in fuentes.iter().flat_map(|f| &f.periodos).filter(|p| p.segundos > 0) {
            let momento = p.local();
            horas[momento.hour() as usize] += p.segundos;
            *paginas_diarias.entry(momento.date_naive()).or_default() += p.paginas;
        }
        let anio = resumen.diarios.keys().next_back().map_or(hoy.year(), Datelike::year);
        let fin = e.completado.as_ref().filter(|_| e.estado == EstadoBiblioteca::Completado).map(|d| d.dia());
        Self { unidad: unidad_comun(&fuentes), resumen, paginas_diarias, horas, anio, fin }
    }

    pub fn hitos(&self) -> HitosLectura {
        HitosLectura { inicio: self.resumen.diarios.keys().next().copied(), fin: self.fin }
    }

    pub fn por_meses(&self) -> (HitosLectura, Vec<MesLectura>) {
        let hitos = self.hitos();
        let visibles = match (hitos.inicio, hitos.fin) {
            (Some(inicio), Some(fin)) if primer_dia_del_mes(inicio) != primer_dia_del_mes(fin) => hitos,
            _ => HitosLectura::default(),
        };
        let varios_anios = visibles.fechas().any(|(_, dia)| dia.year() != self.anio);
        let mut meses = BTreeMap::new();
        if !varios_anios {
            meses.extend((1..=12).filter_map(|mes| NaiveDate::from_ymd_opt(self.anio, mes, 1).map(|dia| (dia, 0))));
        }
        for (&dia, &segundos) in &self.resumen.diarios {
            if varios_anios || dia.year() == self.anio {
                *meses.entry(primer_dia_del_mes(dia)).or_default() += segundos;
            }
        }
        for (_, dia) in visibles.fechas() {
            meses.entry(primer_dia_del_mes(dia)).or_default();
        }
        let columnas = meses.into_iter().map(|(fecha, segundos)| {
            let marca = visibles.fechas().find_map(|(marca, dia)| (primer_dia_del_mes(dia) == fecha).then_some(marca));
            MesLectura { fecha, segundos, marca }
        });
        (visibles, columnas.collect())
    }

    /// Las cuatro cifras de arriba: etiqueta y valor.
    pub fn cifras(&self) -> [(&'static str, String); 4] {
        let racha = self.resumen.mejor_racha();
        [
            ("Tiempo leído", duracion(self.resumen.segundos)),
            (titulo_paginas(self.unidad), self.resumen.paginas.to_string()),
            ("Días de lectura", self.resumen.dias().to_string()),
            ("Mejor racha", format!("{racha} {}", if racha == 1 { "día" } else { "días" })),
        ]
    }

    /// Las cuatro notas de abajo.
    pub fn notas(&self) -> [(&'static str, String); 4] {
        let r = &self.resumen;
        let raya = || "—".to_owned();
        let ritmo =
            if r.paginas == 0 { raya() } else { format!("{} s / {}", (r.segundos as f64 / r.paginas as f64).round(), etiqueta_unidad(self.unidad, false)) };
        let media = if r.dias() == 0 { raya() } else { duracion((r.segundos as f64 / r.dias() as f64).round() as i64) };
        let primera = r.diarios.keys().next().map_or_else(raya, |d| fecha(*d));
        let ultima = r.diarios.keys().next_back().map_or_else(raya, |d| fecha(*d));
        [("Ritmo medio", ritmo), ("Media por día de lectura", media), ("Primera lectura", primera), ("Última lectura", ultima)]
    }

    /// «Por días»: entre 14 y 60 días hasta la última lectura o la finalización.
    pub fn por_dias(&self, hoy: NaiveDate) -> Barras {
        let dias = &self.resumen.diarios;
        let hitos = self.hitos();
        let (primero, ultimo) = hitos.intervalo(dias, hoy);
        let tramo = ((ultimo - primero).num_days() + 1).clamp(14, 60);
        let fechas: Vec<NaiveDate> = (0..tramo).rev().map(|i| ultimo - Duration::days(i)).collect();
        let segundos = |d: &NaiveDate| dias.get(d).copied().unwrap_or(0);
        let aviso = |d: &NaiveDate| {
            let paginas = self.paginas_diarias.get(d).copied().unwrap_or(0);
            format!("{} · {} · {paginas} {}", fecha(*d), duracion(segundos(d)), etiqueta_unidad(self.unidad, true))
        };
        Barras {
            titulo: "Cada día de lectura",
            valores: fechas.iter().map(segundos).collect(),
            etiquetas: fechas.iter().map(|d| d.day().to_string()).collect(),
            avisos: fechas.iter().map(aviso).collect(),
            cada: if tramo > 31 {
                5
            } else if tramo > 20 {
                2
            } else {
                1
            },
            dias: Some(DiasMarcados { fechas, hitos }),
        }
    }

    /// «Por hora».
    pub fn por_hora(&self) -> Barras {
        Barras {
            titulo: "A qué hora lees",
            valores: self.horas.to_vec(),
            etiquetas: (0..24).map(|h| h.to_string()).collect(),
            avisos: (0..24).map(|h| format!("{h}:00 – {}:00 · {}", h + 1, duracion(self.horas[h]))).collect(),
            cada: 3,
            dias: None,
        }
    }
}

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

fn lunes_de(d: NaiveDate) -> NaiveDate {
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

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap_or_default()
    }

    #[test]
    fn duraciones_como_flutter() {
        assert_eq!(duracion(0), "0 min");
        assert_eq!(duracion(30), "<1 min");
        assert_eq!(duracion(125), "2 min");
        assert_eq!(duracion(7200), "2 h");
        assert_eq!(duracion(7500), "2 h 5 min");
        assert_eq!(corta(1800), "30 m");
        assert_eq!(corta(9000), "2.5 h");
    }

    #[test]
    fn racha_y_unidad() {
        let mut r = Resumen::default();
        for dia in [1, 2, 3, 5, 6] {
            r.diarios.insert(d(2026, 3, dia), 60);
        }
        assert_eq!(r.mejor_racha(), 3);
        let f = |u, p| Fuente { unidad: u, periodos: vec![Periodo { inicio: 0, segundos: 1, paginas: p }] };
        assert_eq!(unidad_comun(&[f("estimated_page", 1), f("page", 2)]), "page");
        assert_eq!(unidad_comun(&[f("screen", 1), f("page", 2)]), "unknown");
        assert_eq!(unidad_comun(&[f("screen", 0)]), "page");
    }

    #[test]
    fn lee_las_horas_del_libro() {
        let e: ElementoBiblioteca = serde_json::from_value(json!({"id": "l", "type": "book", "title": "L", "status": "inProgress", "reading": {
            "statistics": {"a": {"observedAt": 1, "pageUnit": "page", "periods": [{"start": 1_794_974_400, "seconds": 600, "pages": 6}, {"start": 1_794_978_000, "seconds": 0, "pages": 0}]}}
        }}))
        .unwrap_or_default();
        let s = Estadisticas::de(&e, d(2026, 11, 28));
        assert_eq!(s.resumen.segundos, 600);
        assert_eq!(s.cifras()[1], ("Páginas leídas", "6".to_owned()));
        assert_eq!(s.notas()[0].1, "100 s / página");
        assert_eq!(s.por_dias(d(2026, 11, 28)).valores.len(), 14);
    }

    #[test]
    fn por_dias_incluye_la_finalizacion_sin_inventar_lectura() {
        let libro: ElementoBiblioteca = serde_json::from_value(json!({
            "id": "l", "type": "book", "title": "L", "status": "completed", "completedDate": "2026-03-08T12:00:00"
        }))
        .unwrap();
        let hoy = d(2026, 3, 10);
        let mut estadisticas = Estadisticas::de(&libro, hoy);
        estadisticas.resumen.diarios.insert(d(2026, 3, 3), 60);
        let grafica = estadisticas.por_dias(hoy);
        assert_eq!(grafica.etiquetas.last().map(String::as_str), Some("8"));
        assert_eq!(grafica.valores.last(), Some(&0));
        let dias = grafica.dias.unwrap();
        assert_eq!(dias.hitos.en(d(2026, 3, 3)).collect::<Vec<_>>(), [MarcaLectura::Inicio]);
        assert_eq!(dias.hitos.en(d(2026, 3, 8)).collect::<Vec<_>>(), [MarcaLectura::Fin]);
        assert_eq!(dias.hitos.intervalo(&estadisticas.resumen.diarios, hoy), (d(2026, 3, 3), d(2026, 3, 8)));
        assert_eq!(dias.hitos.en(d(2026, 3, 9)).count(), 0);
    }

    #[test]
    fn admite_inicio_y_fin_el_mismo_dia_y_solo_marca_obras_completadas() {
        let mut libro: ElementoBiblioteca = serde_json::from_value(json!({
            "id": "l", "type": "book", "title": "L", "status": "inProgress", "completedDate": "2026-03-08T12:00:00"
        }))
        .unwrap();
        let dia = d(2026, 3, 8);
        assert_eq!(Estadisticas::de(&libro, dia).hitos().fechas().count(), 0);
        libro.estado = EstadoBiblioteca::Completado;
        let mut estadisticas = Estadisticas::de(&libro, dia);
        assert_eq!(estadisticas.hitos().en(dia).collect::<Vec<_>>(), [MarcaLectura::Fin]);
        estadisticas.resumen.diarios.insert(dia, 60);
        assert_eq!(estadisticas.hitos().en(dia).collect::<Vec<_>>(), [MarcaLectura::Inicio, MarcaLectura::Fin]);
    }

    #[test]
    fn por_meses_marca_el_inicio_y_el_fin_aunque_cambie_el_anio() {
        let mut datos = Estadisticas { anio: 2026, fin: Some(d(2027, 1, 2)), ..Estadisticas::default() };
        datos.resumen.diarios.insert(d(2026, 12, 31), 600);
        let (_, meses) = datos.por_meses();
        assert_eq!(
            meses.iter().map(|m| (m.fecha, m.segundos, m.marca)).collect::<Vec<_>>(),
            [(d(2026, 12, 1), 600, Some(MarcaLectura::Inicio)), (d(2027, 1, 1), 0, Some(MarcaLectura::Fin))]
        );
    }

    #[test]
    fn por_meses_solo_marca_fechas_en_meses_distintos() {
        let mut datos = Estadisticas { anio: 2026, fin: Some(d(2026, 11, 30)), ..Estadisticas::default() };
        datos.resumen.diarios.insert(d(2026, 11, 28), 600);
        let (hitos, meses) = datos.por_meses();
        assert_eq!(hitos.fechas().count(), 0);
        assert_eq!(meses.len(), 12);
        assert_eq!((meses[10].segundos, meses[10].marca), (600, None));
        datos.fin = Some(d(2026, 12, 4));
        let (hitos, meses) = datos.por_meses();
        assert_eq!(hitos.fechas().count(), 2);
        assert_eq!(meses[10].marca, Some(MarcaLectura::Inicio));
        assert_eq!((meses[11].segundos, meses[11].marca), (0, Some(MarcaLectura::Fin)));
    }

    #[test]
    fn calendario_de_seis_semanas_al_menos() {
        let mut diarios = BTreeMap::new();
        diarios.insert(d(2026, 11, 25), 60);
        let c = Calor::new(&diarios, None, d(2026, 11, 28));
        assert_eq!((c.lunes, c.semanas), (d(2026, 11, 23), 6));
        let m = c.medidas((600.0, 300.0), false);
        assert_eq!(m.mostradas, 6);
        assert!(m.ancho_celda <= 46.0);
    }
}

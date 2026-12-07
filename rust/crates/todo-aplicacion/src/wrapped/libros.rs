//! Datos del Wrapped de libros (`resumen_libros.dart`). Se calcula al
//! abrirlo, así que un libro terminado el 31 de diciembre cuenta aunque el
//! aviso saliera antes.

use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike};
use serde_json::Value;
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoPublicacion, TipoBiblioteca};

use super::modelo::{normalizar, AjustesTipo};
use super::obras::{dia_terminado, obras_de, terminado_en, Comun, Criterio, Entrada, Obra};
use crate::biblioteca::colecciones::{es_tomo, Catalogo};
use crate::biblioteca::estadisticas::{con_mapa, recientes};
use crate::biblioteca::progreso::paginas_libro;

/// Libro con el tiempo y las páginas del Kindle en el año.
#[derive(Clone, Debug)]
pub struct LibroConLectura<'a> {
    pub libro: Obra<'a>,
    pub segundos: i64,
    pub paginas: i64,
    pub dias: usize,
}

#[derive(Clone, Debug)]
pub struct Cita<'a> {
    pub libro: Obra<'a>,
    pub texto: String,
    pub nota: Option<String>,
}

/// Racha de días seguidos, con sus fechas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Racha {
    pub dias: usize,
    pub inicio: Option<NaiveDate>,
    pub fin: Option<NaiveDate>,
}

/// La racha más larga de días seguidos de una lista ordenada.
pub fn racha(dias: impl Iterator<Item = NaiveDate>) -> Racha {
    let mut mejor = Racha::default();
    let (mut actual, mut inicio, mut previo) = (0, None, None::<NaiveDate>);
    for dia in dias {
        if previo.and_then(|p| p.succ_opt()) == Some(dia) {
            actual += 1;
        } else {
            actual = 1;
            inicio = Some(dia);
        }
        if actual > mejor.dias {
            mejor = Racha { dias: actual, inicio, fin: Some(dia) };
        }
        previo = Some(dia);
    }
    mejor
}

#[derive(Clone, Debug, Default)]
pub struct ResumenLibros<'a> {
    pub comun: Comun<'a>,
    pub mangas: usize,
    pub tomos: usize,
    pub capitulos: i64,
    pub mangas_al_dia: Vec<MangaAlDia<'a>>,
    pub segundos: i64,
    pub segundos_anterior: i64,
    pub paginas_kindle: i64,
    pub segundos_por_dia: BTreeMap<NaiveDate, i64>,
    pub segundos_por_mes: [i64; 12],
    pub segundos_por_hora: [i64; 24],
    pub segundos_por_dia_semana: [i64; 7],
    pub por_tiempo: Vec<LibroConLectura<'a>>,
    pub racha: Racha,
    pub dia_record: Option<NaiveDate>,
    pub segundos_dia_record: i64,
    pub libro_dia_record: Option<Obra<'a>>,
    /// Terminado en menos días desde que se empezó en el Kindle.
    pub libro_mas_rapido: Option<Obra<'a>>,
    pub dias_libro_mas_rapido: i64,
    pub paginas_por_libro: Vec<(Obra<'a>, i64)>,
    pub paginas: i64,
    pub paginas_anterior: i64,
    pub fisicos: usize,
    pub digitales: usize,
    pub citas: Vec<Cita<'a>>,
    pub cita_destacada: Option<Cita<'a>>,
}

#[derive(Clone, Debug)]
pub struct MangaAlDia<'a> {
    pub titulo: &'a str,
    pub tomos: usize,
    pub capitulos: Option<i64>,
    pub terminado: bool,
}

fn capitulos(obra: Obra<'_>) -> Option<i64> {
    obra.progreso_total.filter(|&n| n > 0)
}

fn mangas_al_dia<'a>(obras: &[Obra<'a>], catalogo: &Catalogo, anio: i32) -> Vec<MangaAlDia<'a>> {
    let mut grupos: BTreeMap<String, Vec<Obra<'a>>> = BTreeMap::new();
    for &obra in obras.iter().filter(|o| es_tomo(o)) {
        grupos.entry(normalizar(obra.saga.as_deref().unwrap_or_default())).or_default().push(obra);
    }
    let mut resultados: Vec<_> = grupos.into_values().filter_map(|grupo| manga_al_dia(&grupo, catalogo, anio)).collect();
    resultados.sort_by_key(|m| std::cmp::Reverse(m.tomos));
    resultados
}

/// Un manga del que se han leído todos los tomos publicados, si el último cayó en `anio`.
fn manga_al_dia<'a>(grupo: &[Obra<'a>], catalogo: &Catalogo, anio: i32) -> Option<MangaAlDia<'a>> {
    let plantillas = catalogo.tomos_de(grupo[0]);
    let total = plantillas.iter().copied().chain(grupo.iter().copied()).filter_map(|o| o.numero_saga).max()?;
    if total < 2 || plantillas.is_empty() {
        return None;
    }
    let leidos: Vec<_> = (1..=total)
        .map(|numero| {
            grupo
                .iter()
                .copied()
                .filter(|o| o.numero_saga == Some(numero) && o.estado == EstadoBiblioteca::Completado)
                .filter_map(|o| dia_terminado(o).map(|d| (o, d)))
                .min_by_key(|(_, d)| *d)
        })
        .collect::<Option<_>>()?;
    let (ultimo, dia) = leidos.iter().max_by_key(|(_, d)| *d)?;
    if dia.year() != anio {
        return None;
    }
    let capitulos =
        leidos.iter().map(|(o, _)| capitulos(o).or_else(|| plantillas.iter().find(|t| t.numero_saga == o.numero_saga).and_then(|t| capitulos(t)))).sum();
    let publicacion = plantillas
        .iter()
        .find(|o| o.numero_saga == Some(total))
        .and_then(|o| o.publicacion)
        .or_else(|| leidos.iter().find(|(o, _)| o.numero_saga == Some(total)).and_then(|(o, _)| o.publicacion));
    let terminado = publicacion == Some(EstadoPublicacion::Terminada);
    Some(MangaAlDia { titulo: ultimo.saga.as_deref()?, tomos: leidos.len(), capitulos, terminado })
}

/// Peso de un libro: sus segundos de Kindle.
struct PorTiempo<'r, 'a>(&'r [LibroConLectura<'a>]);

impl<'a> Criterio<'a> for PorTiempo<'_, 'a> {
    fn peso(&self, obra: Obra<'a>) -> i64 {
        segundos_en(self.0, obra)
    }

    fn creador(&self, obra: Obra<'a>) -> Option<&'a str> {
        obra.ficha.author.as_deref()
    }

    fn destacado_sin_nota(&self, terminados: &[Obra<'a>]) -> Option<Obra<'a>> {
        self.0.first().map(|l| l.libro).or_else(|| terminados.last().copied())
    }
}

fn segundos_en(lista: &[LibroConLectura<'_>], obra: Obra<'_>) -> i64 {
    lista.iter().find(|l| l.libro.id == obra.id).map_or(0, |l| l.segundos)
}

/// Acumulado de un libro mientras se recorren los periodos.
#[derive(Default)]
struct Suma {
    segundos: i64,
    paginas: i64,
    dias: Vec<NaiveDate>,
}

/// Lo que se va sumando por libro y por día al recorrer el Kindle.
#[derive(Default)]
struct Acumulado<'a> {
    por_libro: Vec<(Obra<'a>, Suma)>,
    por_dia_y_libro: HashMap<NaiveDate, Vec<(Obra<'a>, i64)>>,
    primer_dia: HashMap<&'a str, NaiveDate>,
}

impl<'a> Acumulado<'a> {
    fn sumar(&mut self, libro: Obra<'a>, dia: NaiveDate, segundos: i64, paginas: i64) {
        let i = self.por_libro.iter().position(|(l, _)| l.id == libro.id).unwrap_or_else(|| {
            self.por_libro.push((libro, Suma::default()));
            self.por_libro.len() - 1
        });
        let suma = &mut self.por_libro[i].1;
        suma.segundos += segundos;
        suma.paginas += paginas;
        if !suma.dias.contains(&dia) {
            suma.dias.push(dia);
        }
        let del_dia = self.por_dia_y_libro.entry(dia).or_default();
        match del_dia.iter_mut().find(|(l, _)| l.id == libro.id) {
            Some((_, s)) => *s += segundos,
            None => del_dia.push((libro, segundos)),
        }
    }
}

impl<'a> ResumenLibros<'a> {
    pub fn calcular(entrada: Entrada<'a>, ajustes: AjustesTipo) -> Self {
        let libros = obras_de(entrada.biblioteca, |e| e.tipo == TipoBiblioteca::Libro, &ajustes);
        let mut r = ResumenLibros { comun: Comun::nuevo(entrada.anio, ajustes, &libros), ..Self::default() };
        for &obra in &r.comun.terminados {
            if es_tomo(obra) {
                r.tomos += 1;
                let total =
                    capitulos(obra).or_else(|| entrada.catalogo.tomos_de(obra).into_iter().find(|t| t.numero_saga == obra.numero_saga).and_then(capitulos));
                r.capitulos += total.unwrap_or_default();
            } else if obra.ficha.creador.as_deref() == Some("Manga") {
                r.mangas += 1;
            }
        }
        r.mangas_al_dia = mangas_al_dia(&libros, entrada.catalogo, entrada.anio);
        r.calcular_kindle(&libros);
        r.calcular_paginas(&libros);
        r.comun.completar(entrada, &libros, |m| m.tipo == TipoBiblioteca::Libro, &PorTiempo(&r.por_tiempo));
        r.calcular_formatos();
        r.calcular_citas(&libros);
        r
    }

    pub fn libros_terminados(&self) -> usize {
        self.comun.terminados.len() - self.tomos - self.mangas
    }

    pub fn hay_kindle(&self) -> bool {
        self.segundos > 0
    }

    pub fn hay_datos(&self) -> bool {
        !self.comun.terminados.is_empty() || self.hay_kindle()
    }

    pub fn dias_con_lectura(&self) -> usize {
        self.segundos_por_dia.len()
    }

    /// Páginas por hora en el Kindle, si hay datos suficientes.
    pub fn paginas_por_hora(&self) -> Option<i64> {
        (self.paginas_kindle > 20 && self.segundos > 1800).then(|| (self.paginas_kindle as f64 / self.segundos as f64 * 3600.0).round() as i64)
    }

    pub fn segundos_de(&self, obra: Obra<'_>) -> i64 {
        segundos_en(&self.por_tiempo, obra)
    }

    pub fn criterio(&self) -> impl Criterio<'a> + '_ {
        PorTiempo(&self.por_tiempo)
    }

    /// Recorre las horas del Kindle; una fuente que esté en dos fichas cuenta
    /// una vez, con la versión más reciente.
    fn calcular_kindle(&mut self, libros: &[Obra<'a>]) {
        let anio = self.comun.anio;
        let mut acumulado = Acumulado::default();
        for (libro, fuente) in recientes(libros) {
            let paginable = con_mapa(&fuente);
            for p in fuente.periodos.iter().filter(|p| p.segundos > 0) {
                let fecha: DateTime<Local> = p.local();
                let dia = fecha.date_naive();
                acumulado.primer_dia.entry(libro.id.as_str()).and_modify(|d| *d = (*d).min(dia)).or_insert(dia);
                if fecha.year() == anio - 1 {
                    self.segundos_anterior += p.segundos;
                }
                if fecha.year() != anio {
                    continue;
                }
                let paginas = if paginable { p.paginas } else { 0 };
                self.segundos += p.segundos;
                self.paginas_kindle += paginas;
                *self.segundos_por_dia.entry(dia).or_default() += p.segundos;
                self.segundos_por_mes[fecha.month0() as usize] += p.segundos;
                self.segundos_por_hora[fecha.hour() as usize] += p.segundos;
                self.segundos_por_dia_semana[fecha.weekday().num_days_from_monday() as usize] += p.segundos;
                acumulado.sumar(libro, dia, p.segundos, paginas);
            }
        }
        let Acumulado { por_libro, por_dia_y_libro, primer_dia } = acumulado;
        self.por_tiempo =
            por_libro.into_iter().map(|(libro, s)| LibroConLectura { libro, segundos: s.segundos, paginas: s.paginas, dias: s.dias.len() }).collect();
        self.por_tiempo.sort_by_key(|l| std::cmp::Reverse(l.segundos));
        self.racha = racha(self.segundos_por_dia.keys().copied());
        self.calcular_records(&por_dia_y_libro, &primer_dia);
    }

    fn calcular_records(&mut self, por_dia_y_libro: &HashMap<NaiveDate, Vec<(Obra<'a>, i64)>>, primer_dia: &HashMap<&str, NaiveDate>) {
        for (&dia, &segundos) in &self.segundos_por_dia {
            if segundos > self.segundos_dia_record {
                self.segundos_dia_record = segundos;
                self.dia_record = Some(dia);
            }
        }
        let del_record = self.dia_record.and_then(|d| por_dia_y_libro.get(&d));
        self.libro_dia_record =
            del_record.and_then(|l| l.iter().fold(None, |m: Option<&(Obra<'a>, i64)>, x| if m.is_some_and(|m| m.1 >= x.1) { m } else { Some(x) })).map(|x| x.0);
        for &libro in &self.comun.terminados {
            let (Some(&empezado), Some(fin)) = (primer_dia.get(libro.id.as_str()), libro.completado.as_ref().map(|c| c.dia())) else { continue };
            let dias = (fin - empezado).num_days() + 1;
            if dias > 0 && (self.libro_mas_rapido.is_none() || dias < self.dias_libro_mas_rapido) {
                self.libro_mas_rapido = Some(libro);
                self.dias_libro_mas_rapido = dias;
            }
        }
    }

    fn calcular_paginas(&mut self, libros: &[Obra<'a>]) {
        let total = |e: Obra<'_>| paginas_libro(e.ficha.pages.as_deref(), e.lectura(), false);
        for &libro in &self.comun.terminados {
            if let Some(n) = total(libro).filter(|n| *n > 0) {
                self.paginas_por_libro.push((libro, n));
                self.paginas += n;
            }
        }
        let anio = self.comun.anio;
        self.paginas_anterior = libros.iter().filter(|e| terminado_en(e, anio - 1)).filter_map(|e| total(e)).sum();
    }

    fn calcular_formatos(&mut self) {
        for libro in &self.comun.terminados {
            let formato = normalizar(libro.ficha.format.as_deref().unwrap_or_default());
            if formato.contains("fisic") || formato.contains("papel") {
                self.fisicos += 1;
            } else if ["ebook", "electr", "kindle", "digital"].iter().any(|f| formato.contains(f)) {
                self.digitales += 1;
            }
        }
    }

    fn calcular_citas(&mut self, libros: &[Obra<'a>]) {
        for &libro in libros {
            for cita in libro.lectura().map(|l| l.citas()).unwrap_or_default() {
                if let Some(c) = cita_del_anio(libro, cita, self.comun.anio) {
                    self.citas.push(c);
                }
            }
        }
        if self.citas.is_empty() {
            return;
        }
        if let Some(buscada) = self.comun.ajustes.cita.as_deref().map(normalizar) {
            self.cita_destacada = self.citas.iter().find(|c| normalizar(&c.texto).contains(&buscada)).cloned();
            if self.cita_destacada.is_some() {
                return;
            }
        }
        // Una cita de largo cómodo, preferiblemente del libro del año.
        let destacado = self.comun.destacado.map(|d| d.id.as_str());
        let puntos = |c: &Cita<'_>| {
            let largo = c.texto.chars().count();
            let base = if (50..=220).contains(&largo) {
                100
            } else if largo <= 320 {
                40
            } else {
                0
            };
            let del_anio = if Some(c.libro.id.as_str()) == destacado { 30 } else { 0 };
            base + del_anio + c.libro.valoracion.unwrap_or(0.0).round() as i64 * 4
        };
        self.cita_destacada =
            self.citas.iter().fold(None, |m: Option<&Cita<'a>>, c| if m.is_some_and(|m| puntos(m) >= puntos(c)) { m } else { Some(c) }).cloned();
    }
}

fn cita_del_anio<'a>(libro: Obra<'a>, cita: &Value, anio: i32) -> Option<Cita<'a>> {
    let texto = cita.get("text").and_then(Value::as_str).unwrap_or_default().trim();
    if texto.is_empty() {
        return None;
    }
    let mut instante = cita.get("observed_at").and_then(Value::as_f64).map_or(0, |n| n as i64);
    if instante > 100_000_000_000 {
        instante /= 1000;
    }
    let fecha = DateTime::from_timestamp(instante, 0)?.with_timezone(&Local);
    if fecha.year() != anio {
        return None;
    }
    let nota = cita.get("note").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).map(str::to_owned);
    Some(Cita { libro, texto: texto.to_owned(), nota })
}

/// Día local de un libro terminado (para las diapositivas).
pub fn dia_de(libro: Obra<'_>) -> Option<NaiveDate> {
    dia_terminado(libro)
}

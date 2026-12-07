//! Datos del Wrapped de series y películas (`resumen_pantalla.dart`).

use std::collections::{BTreeMap, HashMap};

use chrono::Datelike;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca, TipoMedio};

use super::modelo::{normalizar, AjustesTipo};
use super::obras::{dia_terminado, obras_de, Comun, Criterio, Entrada, Obra};
use crate::biblioteca::temporadas;

/// Minutos de una obra, si son estimados y sus episodios.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Minutos {
    pub minutos: i64,
    pub estimado: bool,
    pub episodios: i64,
}

fn numero_antes(texto: &str, sufijos: &[&str]) -> Option<i64> {
    let bytes = texto.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let inicio = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let resto = texto[i..].trim_start();
        if sufijos.iter().any(|s| encaja(resto, s)) {
            return texto[inicio..i].parse().ok();
        }
    }
    None
}

/// `resto` empieza por el sufijo y después no sigue una letra (`\b`).
fn encaja(resto: &str, sufijo: &str) -> bool {
    resto.strip_prefix(sufijo).is_some_and(|d| !d.starts_with(|c: char| c.is_alphanumeric()))
}

/// «41-61 min»: la media del rango.
fn rango(texto: &str) -> Option<i64> {
    let (izquierda, derecha) = texto.split_once('-')?;
    let a: i64 = izquierda.trim_end().rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    let derecha = derecha.trim_start();
    let fin = derecha.find(|c: char| !c.is_ascii_digit()).unwrap_or(derecha.len());
    let b: i64 = derecha[..fin].parse().ok()?;
    derecha[fin..].trim_start().starts_with("min").then_some((a + b) / 2)
}

fn episodios_registrados(obra: &ElementoBiblioteca, duracion: &str) -> Option<i64> {
    obra.progreso_total.filter(|n| *n > 0).or_else(|| {
        if obra.temporada.is_none() || obra.temporadas == Some(1) {
            numero_antes(duracion, &["episodios", "episodio"]).filter(|n| *n > 0)
        } else {
            None
        }
    })
}

/// Cuánto dura una película o serie según su ficha. Entiende «137 min»,
/// «2 h 52 min», «41-61 min», «24 episodios»…; lo que falta se estima (110
/// minutos por película, 24 por episodio de anime y 45 de otras series).
pub fn minutos_de_obra(obra: &ElementoBiblioteca) -> Minutos {
    let texto = obra.ficha.duration.as_deref().unwrap_or_default().to_lowercase();
    let horas = numero_antes(&texto, &["h"]);
    let sueltos = numero_antes(&texto, &["min", "m"]);
    let minutos = rango(&texto).or_else(|| horas.map(|h| h * 60 + sueltos.unwrap_or(0))).or(sueltos);
    if obra.ficha.medio != Some(TipoMedio::Serie) {
        return Minutos { minutos: minutos.unwrap_or(110), estimado: minutos.is_none(), episodios: 0 };
    }
    let f = &obra.ficha;
    let pista = format!("{} {} {}", f.format.as_deref().unwrap_or("null"), f.country.as_deref().unwrap_or("null"), f.genre.as_deref().unwrap_or("null"));
    let pista = normalizar(&pista);
    let anime = pista.contains("anime") || pista.contains("japon");
    let por_episodio = minutos.filter(|m| *m <= 80).unwrap_or(if anime { 24 } else { 45 });
    let registrados = episodios_registrados(obra, &texto);
    let estimados = if obra.temporada.is_some() { 1 } else { obra.temporadas.unwrap_or(1) } * if anime { 12 } else { 10 };
    Minutos {
        minutos: por_episodio * registrados.unwrap_or(estimados),
        estimado: minutos.filter(|m| *m <= 80).is_none() || registrados.is_none(),
        episodios: registrados.unwrap_or_default(),
    }
}

#[derive(Clone, Debug)]
pub struct SerieVista<'a> {
    pub titulo: &'a str,
    pub temporadas: i64,
    pub episodios: Option<i64>,
}

/// Series que quedaron al día en este año, aunque alguna temporada se viera antes.
fn series_vistas<'a>(obras: &[Obra<'a>], anio: i32) -> Vec<SerieVista<'a>> {
    let mut grupos: BTreeMap<String, Vec<Obra<'a>>> = BTreeMap::new();
    for &obra in obras.iter().filter(|o| o.temporada.is_some() && o.ficha.medio == Some(TipoMedio::Serie)) {
        grupos.entry(normalizar(temporadas::titulo(obra))).or_default().push(obra);
    }
    grupos
        .into_values()
        .filter_map(|grupo| {
            let total = grupo.iter().filter_map(|o| o.temporadas).chain(grupo.iter().filter_map(|o| o.temporada)).max()?;
            if !grupo.iter().any(|o| o.temporadas.is_some()) {
                return None;
            }
            let vistas: Vec<_> = (1..=total)
                .map(|numero| {
                    grupo
                        .iter()
                        .copied()
                        .filter(|o| o.temporada == Some(numero) && o.estado == EstadoBiblioteca::Completado)
                        .filter_map(|o| dia_terminado(o).map(|d| (d, o)))
                        .min_by_key(|(d, _)| *d)
                })
                .collect::<Option<_>>()?;
            let (ultimo, obra) = vistas.iter().max_by_key(|(d, _)| *d)?;
            if ultimo.year() != anio {
                return None;
            }
            let episodios =
                vistas.iter().map(|(_, o)| episodios_registrados(o, &o.ficha.duration.as_deref().unwrap_or_default().to_lowercase())).sum::<Option<i64>>();
            Some(SerieVista { titulo: temporadas::titulo(obra), temporadas: total, episodios })
        })
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct ResumenPantalla<'a> {
    pub comun: Comun<'a>,
    pub peliculas: Vec<Obra<'a>>,
    pub series: Vec<Obra<'a>>,
    pub series_vistas: Vec<SerieVista<'a>>,
    pub minutos: HashMap<&'a str, Minutos>,
    pub minutos_peliculas: i64,
    pub minutos_series: i64,
    pub episodios: i64,
    pub hay_estimaciones: bool,
    pub mas_larga: Option<Obra<'a>>,
    pub mas_corta: Option<Obra<'a>>,
    pub paises: Vec<(String, usize)>,
    pub plataformas: Vec<(String, usize)>,
    pub estrenos: Vec<Obra<'a>>,
    pub en_cine: Vec<Obra<'a>>,
    pub repetidas: Vec<Obra<'a>>,
    pub terminados_por_dia_semana: [usize; 7],
}

struct PorMinutos<'r, 'a>(&'r HashMap<&'a str, Minutos>);

impl<'a> Criterio<'a> for PorMinutos<'_, 'a> {
    fn peso(&self, obra: Obra<'a>) -> i64 {
        self.0.get(obra.id.as_str()).map_or(0, |m| m.minutos)
    }

    fn creador(&self, obra: Obra<'a>) -> Option<&'a str> {
        obra.ficha.creador.as_deref()
    }
}

/// Cuenta y ordena de más a menos (y por nombre en los empates).
pub fn contar(nombres: impl Iterator<Item = String>) -> Vec<(String, usize)> {
    let mut lista: Vec<(String, usize)> = Vec::new();
    for nombre in nombres {
        match lista.iter_mut().find(|(n, _)| *n == nombre) {
            Some((_, c)) => *c += 1,
            None => lista.push((nombre, 1)),
        }
    }
    lista.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    lista
}

impl<'a> ResumenPantalla<'a> {
    pub fn calcular(entrada: Entrada<'a>, ajustes: AjustesTipo) -> Self {
        let obras = obras_de(entrada.biblioteca, |e| e.tipo == TipoBiblioteca::PeliSerie, &ajustes);
        let mut r = ResumenPantalla { comun: Comun::nuevo(entrada.anio, ajustes, &obras), ..Self::default() };
        r.calcular_propios();
        r.series_vistas = series_vistas(&obras, entrada.anio);
        r.series_vistas.sort_by_key(|s| std::cmp::Reverse(s.temporadas));
        r.comun.completar(entrada, &obras, |m| m.tipo == TipoBiblioteca::PeliSerie, &PorMinutos(&r.minutos));
        r
    }

    pub fn minutos_totales(&self) -> i64 {
        self.minutos_peliculas + self.minutos_series
    }

    pub fn hay_datos(&self) -> bool {
        !self.comun.terminados.is_empty()
    }

    pub fn minutos_de(&self, obra: Obra<'_>) -> Minutos {
        self.minutos.get(obra.id.as_str()).copied().unwrap_or_default()
    }

    pub fn criterio(&self) -> impl Criterio<'a> + '_ {
        PorMinutos(&self.minutos)
    }

    fn calcular_propios(&mut self) {
        let anio = self.comun.anio;
        let terminados = self.comun.terminados.clone();
        for &o in &terminados {
            let m = minutos_de_obra(o);
            self.minutos.insert(o.id.as_str(), m);
            self.hay_estimaciones |= m.estimado;
            if o.ficha.medio == Some(TipoMedio::Serie) {
                self.series.push(o);
                self.minutos_series += m.minutos;
                self.episodios += m.episodios;
            } else {
                self.peliculas.push(o);
                self.minutos_peliculas += m.minutos;
                self.extremos(o, m);
            }
            if o.ficha.anio_salida == Some(i64::from(anio)) {
                self.estrenos.push(o);
            }
            if normalizar(o.ficha.format.as_deref().unwrap_or_default()).contains("cine") {
                self.en_cine.push(o);
            }
            if o.veces() > 1 {
                self.repetidas.push(o);
            }
            if let Some(dia) = dia_terminado(o) {
                self.terminados_por_dia_semana[dia.weekday().num_days_from_monday() as usize] += 1;
            }
        }
        let paises = terminados
            .iter()
            .flat_map(|o| o.ficha.country.as_deref().unwrap_or_default().replace(" y ", ",").split(',').map(|p| pais(p.trim())).collect::<Vec<_>>());
        self.paises = contar(paises.filter(|p| !p.is_empty()));
        let plataformas = terminados.iter().filter_map(|o| o.ficha.platform.as_deref().map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned));
        self.plataformas = contar(plataformas);
    }

    fn extremos(&mut self, o: Obra<'a>, m: Minutos) {
        if m.estimado {
            return;
        }
        let de = |x: Option<Obra<'a>>, minutos: &HashMap<&str, Minutos>| x.and_then(|x| minutos.get(x.id.as_str())).map(|m| m.minutos);
        if de(self.mas_larga, &self.minutos).is_none_or(|l| m.minutos > l) {
            self.mas_larga = Some(o);
        }
        if de(self.mas_corta, &self.minutos).is_none_or(|c| m.minutos < c) {
            self.mas_corta = Some(o);
        }
    }
}

/// Nombre de país unificado («Japon» → «Japón»).
fn pais(texto: &str) -> String {
    let clave = normalizar(texto);
    let conocido = match clave.as_str() {
        "" => return String::new(),
        "japon" => "Japón",
        "espana" => "España",
        "canada" => "Canadá",
        "reino unido" => "Reino Unido",
        "estados unidos" | "eeuu" => "Estados Unidos",
        "francia" => "Francia",
        "mexico" => "México",
        "corea del sur" => "Corea del Sur",
        _ => {
            let mut letras = texto.chars();
            return letras.next().map_or_else(String::new, |p| p.to_uppercase().chain(letras).collect());
        }
    };
    conocido.to_owned()
}

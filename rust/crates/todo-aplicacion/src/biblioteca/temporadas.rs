//! Desglose de series en fichas con estado y progreso propios.

use todo_dominio::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoProposito, TipoBiblioteca, TipoMedio};

use crate::Espacio;

const SEPARADOR: &str = " · Temporada ";

pub(super) fn es_serie(obra: &ElementoBiblioteca) -> bool {
    obra.tipo == TipoBiblioteca::PeliSerie && obra.ficha.medio == Some(TipoMedio::Serie)
}

pub(super) fn numero_del_titulo(titulo: &str) -> Option<i64> {
    let (_, numero) = titulo.rsplit_once(SEPARADOR)?;
    numero.parse::<i64>().ok().filter(|n| (1..=1000).contains(n))
}

/// Título de la serie sin el número que Todo añade a cada ficha.
pub fn titulo(obra: &ElementoBiblioteca) -> &str {
    if obra.temporada.is_some() {
        return obra.titulo.rsplit_once(SEPARADOR).map_or(obra.titulo.as_str(), |(serie, _)| serie);
    }
    &obra.titulo
}

pub(super) fn fijar(obra: &mut ElementoBiblioteca, temporada: i64) {
    if numero_del_titulo(&obra.titulo).is_some() {
        obra.titulo.truncate(obra.titulo.rfind(SEPARADOR).unwrap_or(obra.titulo.len()));
    }
    obra.titulo.push_str(&format!("{SEPARADOR}{temporada}"));
    obra.temporada = Some(temporada);
    obra.progreso_temporada = Some(temporada);
}

pub(super) fn clave_temporada(clave: &str, numero: i64) -> String {
    if numero == 1 {
        clave.to_owned()
    } else {
        format!("{clave}-temporada-{numero}")
    }
}

/// Conserva el identificador original en la temporada con el progreso o
/// el cierre de la serie. Las temporadas nuevas reutilizan la portada.
pub(super) fn desglosar(obra: ElementoBiblioteca) -> Vec<ElementoBiblioteca> {
    if !es_serie(&obra) || obra.temporada.is_some() {
        return vec![obra];
    }
    let actual = obra.progreso_temporada.filter(|n| (1..=1000).contains(n));
    let total = obra.temporadas.unwrap_or(1).clamp(1, 1000).max(actual.unwrap_or(1));
    let principal = if obra.estado == EstadoBiblioteca::Completado { total } else { actual.unwrap_or(1) };
    (1..=total)
        .map(|numero| {
            let mut temporada = obra.clone();
            fijar(&mut temporada, numero);
            temporada.nueva_temporada = obra.nueva_temporada && numero == total;
            if numero > 1 {
                temporada.ficha.anio_salida =
                    obra.extra.get("seasonYears").and_then(|anios| anios.get((numero - 1) as usize)).and_then(serde_json::Value::as_i64);
            }
            temporada.claves_catalogo = obra.claves_catalogo.iter().map(|clave| clave_temporada(clave, numero)).collect();
            if numero != principal {
                temporada.id = crate::tareas::nuevo_id("library");
                temporada.proposito = None;
                temporada.poner_completado(None);
                temporada.estado = match obra.estado {
                    EstadoBiblioteca::Completado => EstadoBiblioteca::Completado,
                    EstadoBiblioteca::EnCurso if numero < principal => EstadoBiblioteca::Completado,
                    _ => EstadoBiblioteca::Pendiente,
                };
                if obra.estado == EstadoBiblioteca::Completado {
                    temporada.anio_grupo = obra.anio().map(i64::from);
                }
                temporada.valoracion = None;
                temporada.veces = Some(1);
            }
            if numero != actual.unwrap_or(principal) {
                temporada.progreso_actual = None;
                temporada.progreso_total = None;
            }
            temporada
        })
        .collect()
}

/// Propósito de una temporada, conservando el año y los datos del objetivo.
fn asociar(temporada: &mut ElementoBiblioteca, proposito: &mut PropositoBiblioteca) {
    proposito.titulo.clone_from(&temporada.titulo);
    proposito.temporada = temporada.temporada;
    proposito.elemento = Some(temporada.id.clone());
    proposito.estado = if temporada.estado == EstadoBiblioteca::Completado { EstadoProposito::Completado } else { EstadoProposito::Pendiente };
    temporada.proposito = Some(proposito.id.clone());
}

impl Espacio {
    /// Actualiza una copia del estado ya cargado; solo hay que guardarla
    /// cuando todavía quedaban fichas sin desglosar.
    pub fn desglosar_series_guardadas(&mut self) -> bool {
        if !self.estado.biblioteca.iter().any(|o| es_serie(o) && o.temporada.is_none()) {
            return false;
        }
        let anteriores = std::mem::take(&mut self.estado.biblioteca);
        for obra in anteriores {
            if !es_serie(&obra) || obra.temporada.is_some() {
                self.estado.biblioteca.push(obra);
                continue;
            }
            let original = obra.id.clone();
            let objetivo = self.estado.propositos.iter().position(|g| g.elemento.as_deref() == Some(&original) || obra.proposito.as_deref() == Some(&g.id));
            let mut temporadas = desglosar(obra);
            if let Some(i) = objetivo {
                let base = self.estado.propositos[i].clone();
                for temporada in &mut temporadas {
                    if temporada.id == original {
                        asociar(temporada, &mut self.estado.propositos[i]);
                    } else {
                        let mut nueva = base.clone();
                        nueva.id = crate::tareas::nuevo_id("library_goal");
                        asociar(temporada, &mut nueva);
                        self.estado.propositos.push(nueva);
                    }
                }
            }
            self.estado.biblioteca.extend(temporadas);
        }
        self.marcar_cambio();
        true
    }
}

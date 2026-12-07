//! Órdenes del MCP sobre Biblioteca: añadir, editar y borrar obras.
//!
//! Pasan por el mismo editor que la ventana de la obra (`DatosObra`), así
//! que guardan igual que la app: fecha de finalización, actividad, página
//! del libro y propósito enlazado.

use chrono::NaiveTime;
use serde_json::{json, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoPublicacion, TipoBiblioteca, TipoMedio};
use todo_dominio::fecha::FechaHora;

use super::campos::{dia, texto};
use super::recibos::{self, Operacion};
use super::{huella, Argumentos, Rechazo, Resultado};
use crate::biblioteca::alta::PAGINA_NO_VALIDA;
use crate::biblioteca::editor::{nota_admitida, DatosObra, FORMATOS_LIBRO, TIPOS_LIBRO};
use crate::biblioteca::ficha::enlace_externo;
use crate::biblioteca::progreso::paginas_libro;
use crate::Espacio;

const CREAR: &[&str] = &[
    "request_id",
    "type",
    "title",
    "status",
    "completed_date",
    "cover_url",
    "external_url",
    "rating",
    "note",
    "platform",
    "developer",
    "author",
    "media_type",
    "release_year",
    "creator_or_director",
    "genre",
    "format",
    "duration",
    "pages",
    "current_page",
    "country",
    "universe_name",
    "collection_name",
    "collection_number",
    "show_collection_number",
    "season_count",
    "next_season_confirmed",
    "progress_current",
    "progress_total",
    "progress_season",
    "publication_status",
];

const EDITAR: &[&str] = &[
    "request_id",
    "item_id",
    "expected_version",
    "type",
    "title",
    "status",
    "completed_date",
    "cover_url",
    "external_url",
    "rating",
    "note",
    "platform",
    "developer",
    "author",
    "media_type",
    "release_year",
    "creator_or_director",
    "genre",
    "format",
    "duration",
    "pages",
    "current_page",
    "country",
    "universe_name",
    "collection_name",
    "collection_number",
    "show_collection_number",
    "season_count",
    "next_season_confirmed",
    "progress_current",
    "progress_total",
    "progress_season",
    "publication_status",
];

const BORRAR: &[&str] = &["request_id", "item_id", "expected_version", "confirm"];

pub(super) fn campos(nombre: &str) -> Option<&'static [&'static str]> {
    match nombre {
        "create_library_item" => Some(CREAR),
        "update_library_item" => Some(EDITAR),
        "delete_library_item" => Some(BORRAR),
        _ => None,
    }
}

/// La obra con su versión, para consultarla antes de cambiarla.
pub(super) fn obra_agente(obra: &ElementoBiblioteca) -> Value {
    let mut valor = serde_json::to_value(obra).unwrap_or_default();
    let version = huella(&valor);
    if let Value::Object(mapa) = &mut valor {
        mapa.insert("item_version".into(), version.into());
    }
    valor
}

pub(super) fn ejecutar(espacio: &mut Espacio, nombre: &str, argumentos: &Argumentos, operacion: Operacion) -> Resultado {
    if nombre == "create_library_item" {
        return crear(espacio, argumentos, operacion);
    }
    let id = revisar(espacio, argumentos)?;
    if nombre == "delete_library_item" {
        return borrar(espacio, argumentos, &id, operacion);
    }
    let anterior = espacio.obra(&id).cloned().unwrap_or_default();
    let mut d = DatosObra::de(&anterior);
    rellenar(&mut d, argumentos)?;
    espacio.editar_obra(&id, &d).map_err(Rechazo::new)?;
    let obra = espacio.obra(&id).map(obra_agente).unwrap_or_default();
    Ok(recibos::terminar(espacio, operacion, json!({"item": obra})))
}

fn crear(espacio: &mut Espacio, argumentos: &Argumentos, operacion: Operacion) -> Resultado {
    let tipo = tipo(&texto(argumentos, "type", true)?)?;
    let estado = match argumentos.contains_key("status") {
        true => estado(&texto(argumentos, "status", true)?)?,
        false => EstadoBiblioteca::Pendiente,
    };
    let mut d = DatosObra::nuevo(tipo, estado);
    if tipo == TipoBiblioteca::Juego {
        d.plataforma = "PC".into();
    }
    rellenar(&mut d, argumentos)?;
    if d.titulo.trim().is_empty() {
        return Err(Rechazo::new("La obra necesita un título."));
    }
    let pagina = match d.pagina.trim() {
        "" => None,
        p => {
            let total = paginas_libro(Some(d.paginas.trim()).filter(|t| !t.is_empty()), None, true);
            let valida = p.parse::<i64>().ok().filter(|p| total.is_some_and(|t| (0..=t).contains(p)));
            Some(valida.ok_or_else(|| Rechazo::new(PAGINA_NO_VALIDA))?)
        }
    };
    let antes = espacio.estado.biblioteca.len();
    let id = espacio.crear_obra(&d);
    if let Some(p) = pagina {
        espacio.poner_pagina_libro(&id, p);
    }
    let unida = espacio.estado.biblioteca.len() == antes;
    let obra = espacio.obra(&id).map(obra_agente).unwrap_or_default();
    Ok(recibos::terminar(espacio, operacion, json!({"created": obra, "merged_with_existing": unida})))
}

/// Id de la obra pedida, si sigue igual que cuando se consultó.
fn revisar(espacio: &Espacio, argumentos: &Argumentos) -> Result<String, Rechazo> {
    let id = texto(argumentos, "item_id", true)?;
    let obra = espacio.obra(&id).ok_or_else(|| Rechazo::new("La obra ya no existe en Biblioteca."))?;
    let actual = obra_agente(obra).get("item_version").cloned().unwrap_or_default();
    if Some(texto(argumentos, "expected_version", true)?.as_str()) != actual.as_str() {
        return Err(Rechazo::new("La obra cambió desde la consulta. Vuelve a consultarla antes de modificarla."));
    }
    Ok(id)
}

fn borrar(espacio: &mut Espacio, argumentos: &Argumentos, id: &str, operacion: Operacion) -> Resultado {
    if argumentos.get("confirm") != Some(&Value::Bool(true)) {
        return Err(Rechazo::new("Confirma el borrado permanente de la obra."));
    }
    let titulo = espacio.obra(id).map(|o| o.titulo.clone()).unwrap_or_default();
    espacio.borrar_obra(id);
    Ok(recibos::terminar(espacio, operacion, json!({"deleted_ids": [id], "deleted_titles": [titulo]})))
}

fn tipo(valor: &str) -> Result<TipoBiblioteca, Rechazo> {
    match valor {
        "game" => Ok(TipoBiblioteca::Juego),
        "book" => Ok(TipoBiblioteca::Libro),
        "movieSeries" => Ok(TipoBiblioteca::PeliSerie),
        _ => Err(Rechazo::new("El tipo debe ser game, book o movieSeries.")),
    }
}

fn estado(valor: &str) -> Result<EstadoBiblioteca, Rechazo> {
    match valor {
        "pending" => Ok(EstadoBiblioteca::Pendiente),
        "inProgress" => Ok(EstadoBiblioteca::EnCurso),
        "completed" => Ok(EstadoBiblioteca::Completado),
        _ => Err(Rechazo::new("El estado debe ser pending, inProgress o completed.")),
    }
}

/// Texto que se puede vaciar con `null` o "".
fn libre(argumentos: &Argumentos, campo: &str) -> Result<Option<String>, Rechazo> {
    match argumentos.get(campo) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(String::new())),
        Some(Value::String(t)) => Ok(Some(t.trim().to_owned())),
        Some(_) => Err(Rechazo::new(format!("El campo {campo} debe contener texto o null."))),
    }
}

/// Entero en un rango, o `null` para vaciarlo.
fn entero(argumentos: &Argumentos, campo: &str, minimo: i64, maximo: i64) -> Result<Option<String>, Rechazo> {
    match argumentos.get(campo) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(String::new())),
        Some(v) => v
            .as_i64()
            .filter(|n| (minimo..=maximo).contains(n))
            .map(|n| Some(n.to_string()))
            .ok_or_else(|| Rechazo::new(format!("El campo {campo} debe ser un entero entre {minimo} y {maximo}, o null."))),
    }
}

fn booleano(argumentos: &Argumentos, campo: &str) -> Result<Option<bool>, Rechazo> {
    match argumentos.get(campo) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(Rechazo::new(format!("El campo {campo} debe ser booleano."))),
    }
}

/// Pasa al editor los campos presentes; los ausentes se quedan como están.
pub(super) fn rellenar(d: &mut DatosObra, argumentos: &Argumentos) -> Result<(), Rechazo> {
    rellenar_estado(d, argumentos)?;
    rellenar_opciones(d, argumentos)?;
    rellenar_valoracion(d, argumentos)?;
    rellenar_textos(d, argumentos)?;
    rellenar_numeros(d, argumentos)?;
    comprobar_tipo(d, argumentos)
}

/// Tipo, estado, título y fecha de finalización.
fn rellenar_estado(d: &mut DatosObra, argumentos: &Argumentos) -> Result<(), Rechazo> {
    if argumentos.contains_key("type") {
        d.tipo = tipo(&texto(argumentos, "type", true)?)?;
    }
    if argumentos.contains_key("status") {
        d.estado = estado(&texto(argumentos, "status", true)?)?;
    }
    if argumentos.contains_key("title") {
        d.titulo = texto(argumentos, "title", true)?.trim().to_owned();
    }
    if let Some(fecha) = libre(argumentos, "completed_date")? {
        d.completado = match fecha.as_str() {
            "" => None,
            f => Some(FechaHora::local(dia(f)?.and_time(NaiveTime::MIN))),
        };
        if d.completado.is_some() && !argumentos.contains_key("status") {
            d.estado = EstadoBiblioteca::Completado;
        }
    }
    Ok(())
}

/// Medio, publicación y enlace externo.
fn rellenar_opciones(d: &mut DatosObra, argumentos: &Argumentos) -> Result<(), Rechazo> {
    if let Some(medio) = libre(argumentos, "media_type")? {
        d.medio = match medio.as_str() {
            "" | "movie" => TipoMedio::Pelicula,
            "series" => TipoMedio::Serie,
            _ => return Err(Rechazo::new("media_type debe ser movie o series.")),
        };
    }
    if let Some(publicacion) = libre(argumentos, "publication_status")? {
        d.publicacion = match publicacion.as_str() {
            "" => None,
            "ongoing" => Some(EstadoPublicacion::EnEmision),
            "finished" => Some(EstadoPublicacion::Terminada),
            _ => return Err(Rechazo::new("publication_status debe ser ongoing o finished.")),
        };
    }
    if let Some(enlace) = libre(argumentos, "external_url")? {
        if !enlace.is_empty() && enlace_externo(Some(&enlace)).is_none() {
            return Err(Rechazo::new("external_url no es un enlace http o https válido."));
        }
        d.enlace = enlace;
    }
    Ok(())
}

/// Nota de 0 a 5 con hasta dos decimales, o `null` para quitarla.
fn rellenar_valoracion(d: &mut DatosObra, argumentos: &Argumentos) -> Result<(), Rechazo> {
    match argumentos.get("rating") {
        None => {}
        Some(Value::Null) => d.valoracion = String::new(),
        Some(v) => {
            let nota = v.as_f64().filter(|n| (0.0..=5.0).contains(n)).ok_or_else(|| Rechazo::new("rating debe ser un número entre 0 y 5, o null."))?;
            let nota = (nota * 100.0).round() / 100.0;
            if !nota_admitida(&nota.to_string()) {
                return Err(Rechazo::new("rating admite hasta dos decimales."));
            }
            d.valoracion = nota.to_string();
        }
    }
    Ok(())
}

fn rellenar_textos(d: &mut DatosObra, argumentos: &Argumentos) -> Result<(), Rechazo> {
    let textos: [(&str, &mut String); 13] = [
        ("cover_url", &mut d.portada),
        ("note", &mut d.nota),
        ("platform", &mut d.plataforma),
        ("developer", &mut d.desarrollador),
        ("author", &mut d.autor),
        ("creator_or_director", &mut d.creador),
        ("genre", &mut d.genero),
        ("format", &mut d.formato),
        ("duration", &mut d.duracion),
        ("pages", &mut d.paginas),
        ("country", &mut d.pais),
        ("universe_name", &mut d.universo),
        ("collection_name", &mut d.saga),
    ];
    for (campo, destino) in textos {
        if let Some(valor) = libre(argumentos, campo)? {
            *destino = valor;
        }
    }
    Ok(())
}

fn rellenar_numeros(d: &mut DatosObra, argumentos: &Argumentos) -> Result<(), Rechazo> {
    let numeros: [(&str, i64, i64, &mut String); 7] = [
        ("release_year", 1, 9999, &mut d.anio_salida),
        ("collection_number", 1, 100_000, &mut d.numero_saga),
        ("season_count", 1, 1000, &mut d.temporadas),
        ("progress_current", 0, 1_000_000, &mut d.progreso_actual),
        ("progress_total", 1, 1_000_000, &mut d.progreso_total),
        ("progress_season", 1, 1000, &mut d.progreso_temporada),
        ("current_page", 0, 1_000_000, &mut d.pagina),
    ];
    for (campo, minimo, maximo, destino) in numeros {
        if let Some(valor) = entero(argumentos, campo, minimo, maximo)? {
            *destino = valor;
        }
    }
    if let Some(ver) = booleano(argumentos, "show_collection_number")? {
        d.ver_numero_saga = ver;
    }
    if let Some(nueva) = booleano(argumentos, "next_season_confirmed")? {
        d.nueva_temporada = nueva;
    }
    Ok(())
}

/// Lo que depende del tipo: en libros, tipo de libro y formato válidos.
fn comprobar_tipo(d: &mut DatosObra, argumentos: &Argumentos) -> Result<(), Rechazo> {
    if d.tipo == TipoBiblioteca::Libro {
        if argumentos.contains_key("creator_or_director") && !TIPOS_LIBRO.contains(&d.creador.as_str()) {
            return Err(Rechazo::new("En libros, creator_or_director indica el tipo: Libro, Manga o Cómic."));
        }
        if argumentos.contains_key("format") && !FORMATOS_LIBRO.contains(&d.formato.as_str()) {
            return Err(Rechazo::new("En libros, format debe ser Físico o eBook."));
        }
        d.normalizar_libro();
    } else if argumentos.contains_key("current_page") {
        return Err(Rechazo::new("current_page solo se aplica a libros."));
    }
    if d.estado != EstadoBiblioteca::Completado {
        d.completado = None;
    }
    Ok(())
}

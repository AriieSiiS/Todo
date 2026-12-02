//! Lectura de KOReader (`kindle_reading.dart`): progreso, citas y
//! estadísticas de un libro, con cursores por documento para no aplicar dos
//! veces el mismo lote.

use std::collections::HashSet;

use serde_json::{json, Map, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_dominio::fecha::FechaHora;

use super::recibos::{self, id_valido, Operacion};
use super::{huella, kindle, Argumentos, Rechazo, Respuesta, Resultado};
use crate::Espacio;

/// Un lote de lectura ya validado.
struct Lote {
    documento: String,
    fuente: String,
    titulo: String,
    autor: String,
    pagina: String,
    capitulo: String,
    posicion: String,
    destino: String,
    unidad: String,
    total: i64,
    secuencia: i64,
    observado: i64,
    progreso: f64,
    citas: Vec<Value>,
    estadisticas: Option<(String, Value)>,
}

pub(super) fn sincronizar(espacio: &mut Espacio, argumentos: &Argumentos, operacion: Operacion) -> Resultado {
    let lote = leer(argumentos)?;
    let Some(i) = libro_de(&espacio.estado.biblioteca, &lote) else {
        let libros = kindle::libros(espacio).get("books").cloned().unwrap_or_default();
        return Ok(Respuesta::lectura(json!({"status": "needs_link", "books": libros})));
    };
    let ahora = FechaHora::local(espacio.ahora());
    aplicar(&mut espacio.estado.biblioteca[i], &lote, ahora);
    recortar_recibos(espacio);
    let id = espacio.estado.biblioteca[i].id.clone();
    Ok(recibos::terminar(espacio, operacion, json!({"status": "saved", "reading": true, "library_item_id": id})))
}

/// `readingPageUnit`: cualquier otro valor es `unknown`.
fn unidad(valor: Option<&Value>) -> String {
    match valor.and_then(Value::as_str) {
        Some(u @ ("screen" | "page" | "estimated_page")) => u.to_owned(),
        _ => "unknown".to_owned(),
    }
}

/// Texto de como mucho `limite` unidades UTF-16 (`String.length` en Dart).
fn limitado(mapa: &Map<String, Value>, clave: &str, limite: usize, opcional: bool) -> Result<String, Rechazo> {
    match mapa.get(clave) {
        None | Some(Value::Null) if opcional => Ok(String::new()),
        Some(Value::String(t)) if t.encode_utf16().count() <= limite => Ok(t.clone()),
        _ => Err(Rechazo::new(format!("El campo {clave} no es válido."))),
    }
}

fn invalido() -> Rechazo {
    Rechazo::new("Los datos de lectura no son válidos.")
}

fn leer(a: &Argumentos) -> Result<Lote, Rechazo> {
    let (documento, fuente) = (limitado(a, "document_id", 64, false)?, limitado(a, "source_id", 128, false)?);
    let (titulo, autor) = (limitado(a, "title", 512, false)?, limitado(a, "author", 512, false)?);
    let (pagina, capitulo) = (limitado(a, "page", 256, false)?, limitado(a, "chapter", 1024, true)?);
    let unidad = unidad(a.get("page_unit"));
    if a.get("page_unit").is_some_and(|v| !v.is_null() && v.as_str() != Some(unidad.as_str())) {
        return Err(Rechazo::new("La unidad de paginación no es válida."));
    }
    let (posicion, destino) = (limitado(a, "position", 8192, false)?, limitado(a, "library_item_id", 128, true)?);
    let total = match a.get("total_pages") {
        None | Some(Value::Null) => Some(0),
        Some(v) => v.as_i64().filter(|n| (0..=10_000_000).contains(n)),
    };
    let numeros = (total, a.get("sequence").and_then(Value::as_i64), a.get("observed_at").and_then(Value::as_i64), a.get("progress").and_then(Value::as_f64));
    let (Some(total), Some(secuencia), Some(observado), Some(progreso)) = numeros else { return Err(invalido()) };
    let ahora = chrono::Utc::now().timestamp();
    let valido = documento_valido(&documento) && id_valido(&fuente) && !titulo.trim().is_empty() && secuencia >= 1 && (0..=ahora + 300).contains(&observado);
    if !valido || !progreso.is_finite() || !(0.0..=1.0).contains(&progreso) {
        return Err(invalido());
    }
    let lista = a.get("quotes").and_then(Value::as_array).filter(|l| l.len() <= 20).ok_or_else(invalido)?;
    let estadisticas = estadisticas(a.get("statistics"), observado, &unidad)?;
    let citas = lista.iter().map(|c| cita(c, &documento, observado)).collect::<Result<Vec<_>, _>>()?;
    Ok(Lote { documento, fuente, titulo, autor, pagina, capitulo, posicion, destino, unidad, total, secuencia, observado, progreso, citas, estadisticas })
}

fn documento_valido(texto: &str) -> bool {
    (32..=64).contains(&texto.len()) && texto.chars().all(|c| c.is_ascii_hexdigit())
}

fn cita(valor: &Value, documento: &str, observado: i64) -> Result<Value, Rechazo> {
    const CLAVES: [&str; 7] = ["anchor", "text", "note", "page", "page_unit", "chapter", "created_at"];
    let mapa = valor.as_object().filter(|m| m.keys().all(|k| CLAVES.contains(&k.as_str()))).ok_or_else(|| Rechazo::new("La cita no es válida."))?;
    let ancla = limitado(mapa, "anchor", 16_384, false)?;
    let texto = limitado(mapa, "text", 65_536, false)?;
    if ancla.is_empty() || texto.trim().is_empty() {
        return Err(Rechazo::new("La cita necesita texto y posición."));
    }
    Ok(json!({
        "id": huella(&json!([documento, ancla])),
        "document_id": documento,
        "anchor": ancla,
        "text": texto,
        "note": limitado(mapa, "note", 65_536, false)?,
        "page": limitado(mapa, "page", 256, false)?,
        "page_unit": unidad(mapa.get("page_unit")),
        "chapter": limitado(mapa, "chapter", 1024, false)?,
        "created_at": limitado(mapa, "created_at", 64, false)?,
        "observed_at": observado,
    }))
}

/// Estadísticas horarias de KOReader: clave `origen:libro` y su JSON.
fn estadisticas(valor: Option<&Value>, observado: i64, unidad_lote: &str) -> Result<Option<(String, Value)>, Rechazo> {
    let Some(valor) = valor.filter(|v| !v.is_null()) else { return Ok(None) };
    let mapa = valor.as_object();
    let origen = mapa.and_then(|m| m.get("origin")).and_then(Value::as_str).filter(|o| id_valido(o));
    let libro = mapa.and_then(|m| m.get("book_id")).and_then(Value::as_i64).filter(|n| *n >= 1);
    let (Some(mapa), Some(origen), Some(libro)) = (mapa, origen, libro) else {
        return Err(Rechazo::new("La fuente de estadísticas no es válida."));
    };
    let unidad = match mapa.get("page_unit") {
        None => unidad_lote.to_owned(),
        Some(v) if v.as_str() == Some(unidad(Some(v)).as_str()) => unidad(Some(v)),
        Some(_) => return Err(Rechazo::new("La unidad de estadísticas no es válida.")),
    };
    let periodos = periodos(mapa.get("periods"))?;
    if periodos.iter().any(|p| p.0 > chrono::Utc::now().timestamp() + 3600) {
        return Err(Rechazo::new("Hay estadísticas de lectura con fecha futura."));
    }
    let lista: Vec<Value> = periodos.iter().map(|(inicio, segundos, paginas)| json!({"start": inicio, "seconds": segundos, "pages": paginas})).collect();
    Ok(Some((format!("{origen}:{libro}"), json!({"observedAt": observado, "pageUnit": unidad, "periods": lista}))))
}

/// Periodos (inicio, segundos, páginas) ordenados por hora (`BookReadingStatistics.fromJson`).
fn periodos(valor: Option<&Value>) -> Result<Vec<(i64, i64, i64)>, Rechazo> {
    let lista = valor.and_then(Value::as_array).filter(|l| l.len() <= 12_000).ok_or_else(|| Rechazo::new("Las estadísticas de lectura no son válidas."))?;
    let mut vistos = HashSet::new();
    let mut periodos = Vec::with_capacity(lista.len());
    for item in lista {
        let mapa = item.as_object().ok_or_else(|| Rechazo::new("El registro de lectura no es válido."))?;
        let numero = |clave: &str, maximo: i64| mapa.get(clave).and_then(Value::as_i64).filter(|n| (0..=maximo).contains(n));
        let periodo = match (numero("start", i64::MAX), numero("seconds", 360_000), numero("pages", 100_000)) {
            (Some(inicio), Some(segundos), Some(paginas)) if inicio % 3600 == 0 => (inicio, segundos, paginas),
            _ => return Err(Rechazo::new("El registro horario de lectura no es válido.")),
        };
        if !vistos.insert(periodo.0) {
            return Err(Rechazo::new("Hay horas de lectura repetidas."));
        }
        periodos.push(periodo);
    }
    periodos.sort_by_key(|p| p.0);
    Ok(periodos)
}

fn documentos(libro: &ElementoBiblioteca) -> Vec<&str> {
    let lista = libro.reading.as_ref().and_then(|r| r.get("documents")).and_then(Value::as_array);
    lista.map(|l| l.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}

/// `_libraryTitleKey`: minúsculas, solo letras (con tildes y ñ) y cifras.
fn clave_titulo(texto: &str) -> String {
    texto.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "áéíóúüñ".contains(*c)).collect()
}

/// El libro del lote: por documento, por ficha elegida o por título y autor.
fn libro_de(biblioteca: &[ElementoBiblioteca], lote: &Lote) -> Option<usize> {
    let libros: Vec<usize> = (0..biblioteca.len()).filter(|i| biblioteca[*i].tipo == TipoBiblioteca::Libro).collect();
    let buscar = |f: &dyn Fn(&ElementoBiblioteca) -> bool| -> Vec<usize> { libros.iter().copied().filter(|i| f(&biblioteca[*i])).collect() };
    let mut encontrados = buscar(&|b| documentos(b).contains(&lote.documento.as_str()));
    if encontrados.is_empty() && !lote.destino.is_empty() {
        encontrados = buscar(&|b| b.id == lote.destino);
    }
    if encontrados.is_empty() && lote.destino.is_empty() && !lote.autor.trim().is_empty() {
        let (titulo, autor) = (clave_titulo(&lote.titulo), clave_titulo(&lote.autor));
        encontrados = buscar(&|b| clave_titulo(&b.titulo) == titulo && clave_titulo(b.ficha.author.as_deref().unwrap_or_default()) == autor);
    }
    (encontrados.len() == 1).then(|| encontrados[0])
}

fn aplicar(libro: &mut ElementoBiblioteca, lote: &Lote, ahora: FechaHora) {
    let viejo = libro.reading.clone().filter(Value::is_object);
    let cursor = format!("{}:{}", lote.fuente, lote.documento);
    let previo = viejo.as_ref().and_then(|v| v.get("cursors")?.get(&cursor)?.as_i64()).unwrap_or(0);
    if lote.secuencia <= previo {
        return;
    }
    let mas_nuevo = viejo.as_ref().is_none_or(|v| lote.observado >= v.get("observedAt").and_then(Value::as_i64).unwrap_or(0));
    libro.reading = Some(nueva_lectura(viejo.as_ref(), lote, &cursor, mas_nuevo));
    if mas_nuevo && libro.estado == EstadoBiblioteca::Pendiente && lote.progreso >= 0.01 {
        libro.estado = EstadoBiblioteca::EnCurso;
        libro.completado = None;
    }
    libro.actualizado = Some(ahora);
}

fn nueva_lectura(viejo: Option<&Value>, lote: &Lote, cursor: &str, mas_nuevo: bool) -> Value {
    let antes = |clave: &str| viejo.and_then(|v| v.get(clave));
    let texto = |clave: &str, nuevo: &str| if mas_nuevo { nuevo.to_owned() } else { antes(clave).and_then(Value::as_str).unwrap_or_default().to_owned() };
    let numero = |clave: &str| antes(clave).and_then(Value::as_i64).unwrap_or(0);
    let borradas: Vec<String> = antes("deletedQuoteIds").and_then(Value::as_array).map(|l| l.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    json!({
        "progress": if mas_nuevo { lote.progreso } else { antes("progress").and_then(Value::as_f64).unwrap_or(0.0) },
        "observedAt": if mas_nuevo { lote.observado } else { numero("observedAt") },
        "page": texto("page", &lote.pagina),
        "totalPages": if mas_nuevo && lote.total > 0 { lote.total } else { numero("totalPages") },
        "pageUnit": if mas_nuevo { lote.unidad.clone() } else { unidad(antes("pageUnit")) },
        "position": texto("position", &lote.posicion),
        "chapter": texto("chapter", &lote.capitulo),
        "statistics": estadisticas_unidas(antes("statistics"), lote),
        "documents": documentos_unidos(antes("documents"), &lote.documento),
        "cursors": cursores(antes("cursors"), cursor, lote.secuencia),
        "quotes": citas_unidas(antes("quotes"), lote, &borradas),
        "deletedQuoteIds": borradas,
    })
}

fn estadisticas_unidas(antes: Option<&Value>, lote: &Lote) -> Value {
    let mut mapa = antes.and_then(Value::as_object).cloned().unwrap_or_default();
    if let Some((clave, nuevas)) = &lote.estadisticas {
        let previa = mapa.get(clave).and_then(|s| s.get("observedAt")).and_then(Value::as_i64).unwrap_or(-1);
        if lote.observado >= previa {
            mapa.insert(clave.clone(), nuevas.clone());
        }
    }
    Value::Object(mapa)
}

fn documentos_unidos(antes: Option<&Value>, documento: &str) -> Value {
    let mut lista: Vec<Value> = antes.and_then(Value::as_array).cloned().unwrap_or_default();
    if !lista.iter().any(|d| d.as_str() == Some(documento)) {
        lista.push(documento.into());
    }
    Value::Array(lista)
}

fn cursores(antes: Option<&Value>, cursor: &str, secuencia: i64) -> Value {
    let mut mapa = antes.and_then(Value::as_object).cloned().unwrap_or_default();
    mapa.insert(cursor.to_owned(), secuencia.into());
    Value::Object(mapa)
}

/// Citas viejas y nuevas por id; una nueva sustituye a la vieja si es más
/// reciente y la vieja no se editó a mano. Las borradas no vuelven.
fn citas_unidas(antes: Option<&Value>, lote: &Lote, borradas: &[String]) -> Value {
    let mut unidas = Map::new();
    for cita in antes.and_then(Value::as_array).into_iter().flatten() {
        if let Some(id) = cita.get("id").and_then(Value::as_str) {
            unidas.insert(id.to_owned(), cita.clone());
        }
    }
    for cita in &lote.citas {
        let id = cita.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
        let sustituir = unidas.get(&id).is_none_or(|p| {
            p.get("manual_edit") != Some(&Value::Bool(true)) && lote.observado >= p.get("observed_at").and_then(Value::as_i64).unwrap_or(0)
        });
        if sustituir {
            unidas.insert(id, cita.clone());
        }
    }
    Value::Array(unidas.into_iter().filter(|(id, _)| !borradas.contains(id)).map(|(_, c)| c).collect())
}

/// Los cursores ya evitan repetir lotes: solo se guardan los 255 últimos
/// recibos de lectura para no llenar el registro con cambios de página.
fn recortar_recibos(espacio: &mut Espacio) {
    let recibos = recibos::mapa(espacio);
    let de_lectura: Vec<String> = recibos
        .iter()
        .filter(|(_, r)| r.get("result").and_then(|x| x.get("reading")) == Some(&Value::Bool(true)))
        .map(|(clave, _)| clave.clone())
        .collect();
    let sobran = de_lectura.len().saturating_sub(255);
    for clave in de_lectura.into_iter().take(sobran) {
        recibos.shift_remove(&clave);
    }
}

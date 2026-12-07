//! Órdenes del MCP sobre Colecciones: consultar sagas y sus obras, ponerles
//! estado en Biblioteca, quitarlas o recuperarlas, editar sus datos y borrar
//! una colección. Solo las atiende Todo abierto, que tiene el catálogo y
//! sabe copiar portadas (`Contexto`).

use serde_json::{json, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;

use super::biblioteca::rellenar;
use super::campos::{opcion, texto};
use super::recibos::{self, Operacion};
use super::{huella, Argumentos, Rechazo, Resultado};
use crate::biblioteca::colecciones::{clave_obra, es_tomo, estado_obra, obra_en_biblioteca, Catalogo, Coleccion, Portadas};
use crate::biblioteca::editor::DatosObra;
use crate::busqueda::normalizar;
use crate::Espacio;

/// Lo que hace falta de la interfaz para atender Colecciones.
pub struct Contexto<'a> {
    pub catalogo: &'a Catalogo,
    pub portadas: &'a dyn Portadas,
}

const EDITAR: &[&str] = &[
    "request_id",
    "collection_id",
    "expected_version",
    "work_key",
    "restore_original",
    "title",
    "cover_url",
    "external_url",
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
    "country",
    "universe_name",
    "collection_name",
    "collection_number",
    "show_collection_number",
    "season_count",
    "next_season_confirmed",
    "progress_total",
    "publication_status",
];

pub(super) fn campos(nombre: &str) -> Option<&'static [&'static str]> {
    match nombre {
        "list_collections" => Some(&["query"]),
        "get_collection" => Some(&["collection_id"]),
        "set_collection_work_status" => Some(&["request_id", "collection_id", "expected_version", "work_key", "status"]),
        "set_collection_work_hidden" => Some(&["request_id", "collection_id", "expected_version", "work_key", "hidden"]),
        "edit_collection_work" => Some(EDITAR),
        "delete_collection" => Some(&["request_id", "collection_id", "expected_version", "confirm"]),
        _ => None,
    }
}

pub(super) fn es_consulta(nombre: &str) -> bool {
    matches!(nombre, "list_collections" | "get_collection")
}

/// Sin catálogo (agente con Todo cerrado) no se atiende.
pub(super) fn sin_catalogo() -> Rechazo {
    Rechazo::new("Abre Todo para consultar o modificar Colecciones.")
}

pub(super) fn consultar(espacio: &Espacio, nombre: &str, argumentos: &Argumentos, cx: &Contexto) -> Result<Value, Rechazo> {
    if nombre == "list_collections" {
        return Ok(listar(espacio, &texto(argumentos, "query", false)?, cx.catalogo));
    }
    let c = buscar(espacio, argumentos, cx.catalogo)?;
    Ok(json!({"collection": detalle(espacio, c, cx.catalogo), "source": "app"}))
}

pub(super) fn ejecutar(espacio: &mut Espacio, nombre: &str, argumentos: &Argumentos, operacion: Operacion, cx: &Contexto) -> Resultado {
    let cat = cx.catalogo;
    let c = buscar(espacio, argumentos, cat)?;
    if texto(argumentos, "expected_version", true)? != version(espacio, c, cat) {
        return Err(Rechazo::new("La colección cambió desde la consulta. Vuelve a consultarla con get_collection."));
    }
    let mut cuerpo = json!({});
    match nombre {
        "delete_collection" => {
            if argumentos.get("confirm") != Some(&Value::Bool(true)) {
                return Err(Rechazo::new("Confirma el borrado de la colección."));
            }
            let fichas = Catalogo::fichas_de(espacio, c);
            cat.borrar(espacio, c);
            cuerpo = json!({"deleted_collection": c.nombre, "library_items_without_saga": fichas});
        }
        "set_collection_work_hidden" => {
            let obra = &cat.obras[obra(argumentos, c, cat)?];
            let oculta = opcion(argumentos, "hidden", "hidden debe ser booleano.")?;
            espacio.poner_coleccion_oculta(&clave_obra(c, obra), oculta);
            if !cat.vigente(espacio, c) {
                cat.disolver_sin_obras(espacio);
                cuerpo = json!({"collection_dissolved": true});
            }
        }
        "set_collection_work_status" => {
            let estado = match texto(argumentos, "status", true)?.as_str() {
                "pending" => EstadoBiblioteca::Pendiente,
                "inProgress" => EstadoBiblioteca::EnCurso,
                "completed" => EstadoBiblioteca::Completado,
                _ => return Err(Rechazo::new("El estado debe ser pending, inProgress o completed.")),
            };
            let obra = cat.obras[obra(argumentos, c, cat)?].clone();
            cat.poner_estado(espacio, &obra, estado, cx.portadas);
        }
        _ => editar(espacio, argumentos, c, cat)?,
    }
    if let (Value::Object(mapa), Some(vigente)) = (&mut cuerpo, cat.por_id(&c.id).filter(|c| cat.vigente(espacio, c))) {
        mapa.insert("collection".into(), detalle(espacio, vigente, cat));
    }
    Ok(recibos::terminar(espacio, operacion, cuerpo))
}

/// `onCatalogSave`: los cambios propios de la obra, o vuelta a los originales.
fn editar(espacio: &mut Espacio, argumentos: &Argumentos, c: &Coleccion, cat: &Catalogo) -> Result<(), Rechazo> {
    let i = obra(argumentos, c, cat)?;
    let clave = clave_obra(c, &cat.obras[i]);
    if opcion(argumentos, "restore_original", "restore_original debe ser booleano.")? {
        espacio.poner_edicion_coleccion(&clave, None);
        return Ok(());
    }
    let mut editada = cat.editada(espacio, c, i, &Default::default());
    let mut d = DatosObra::de(&editada);
    rellenar(&mut d, argumentos)?;
    if d.titulo.trim().is_empty() {
        return Err(Rechazo::new("La obra necesita un título."));
    }
    d.aplicar(&mut editada);
    espacio.guardar_edicion_coleccion(&clave, &editada);
    Ok(())
}

fn buscar<'a>(espacio: &Espacio, argumentos: &Argumentos, cat: &'a Catalogo) -> Result<&'a Coleccion, Rechazo> {
    let id = texto(argumentos, "collection_id", true)?;
    cat.por_id(&id).filter(|c| cat.vigente(espacio, c)).ok_or_else(|| Rechazo::new("La colección no existe o se borró."))
}

/// Posición en el catálogo de la obra de la colección con esa clave
/// (`coleccion/obra`).
fn obra(argumentos: &Argumentos, c: &Coleccion, cat: &Catalogo) -> Result<usize, Rechazo> {
    let clave = texto(argumentos, "work_key", true)?;
    c.obras().into_iter().find(|&i| clave_obra(c, &cat.obras[i]) == clave).ok_or_else(|| Rechazo::new("La obra no está en esta colección."))
}

fn listar(espacio: &Espacio, consulta: &str, cat: &Catalogo) -> Value {
    let buscado = normalizar(consulta);
    let lista: Vec<Value> = cat
        .colecciones
        .iter()
        .filter(|c| cat.vigente(espacio, c))
        .filter(|c| buscado.is_empty() || c.nombres().any(|n| normalizar(n).contains(&buscado)))
        .map(|c| {
            let visibles: Vec<&ElementoBiblioteca> =
                c.obras().into_iter().map(|i| &cat.obras[i]).filter(|o| !espacio.coleccion_oculta(&clave_obra(c, o))).collect();
            let cuenta = |e: EstadoBiblioteca| visibles.iter().filter(|o| estado_obra(espacio, o) == Some(e)).count();
            json!({
                "id": c.id, "name": c.nombre, "aliases": c.alias, "works": visibles.len(),
                "not_in_library": visibles.iter().filter(|o| estado_obra(espacio, o).is_none()).count(),
                "pending": cuenta(EstadoBiblioteca::Pendiente), "in_progress": cuenta(EstadoBiblioteca::EnCurso),
                "completed": cuenta(EstadoBiblioteca::Completado),
            })
        })
        .collect();
    json!({"collections": lista, "count": lista.len(), "source": "app"})
}

fn detalle(espacio: &Espacio, c: &Coleccion, cat: &Catalogo) -> Value {
    let portadas = Catalogo::portadas_enlazadas(espacio);
    let grupos: Vec<Value> = cat
        .grupos_ordenados(espacio, c, c.grupos.iter().collect())
        .into_iter()
        .map(|g| {
            let obras: Vec<Value> = cat.obras_del_apartado(espacio, c, g).into_iter().map(|i| obra_agente(espacio, c, cat, i, &portadas)).collect();
            json!({"name": g.nombre, "works": obras})
        })
        .collect();
    let mut valor = json!({"id": c.id, "name": c.nombre, "aliases": c.alias, "groups": grupos});
    let version = huella(&valor);
    valor["collection_version"] = version.into();
    valor
}

fn obra_agente(espacio: &Espacio, c: &Coleccion, cat: &Catalogo, i: usize, portadas: &std::collections::HashMap<String, String>) -> Value {
    let original = &cat.obras[i];
    let clave = clave_obra(c, original);
    let o = cat.editada(espacio, c, i, portadas);
    let f = &o.ficha;
    let ficha = obra_en_biblioteca(espacio, original);
    let estado = estado_obra(espacio, original);
    json!({
        "work_key": clave,
        "title": o.titulo,
        "type": o.tipo.texto(),
        "volume": es_tomo(original).then_some(o.numero_saga).flatten(),
        "collection_number": o.numero_saga,
        "release_year": f.anio_salida,
        "author": f.author, "creator_or_director": f.creador, "platform": f.platform, "media_type": f.medio.map(|m| m.texto()),
        "genre": f.genre, "note": f.note, "external_url": o.enlace,
        "expected_date": cat.fecha_prevista(original),
        "hidden": espacio.coleccion_oculta(&clave),
        "edited": espacio.edicion_coleccion(&clave).is_some(),
        "library_status": estado.map(|e| e.texto()),
        "library_item_id": ficha.map(|f| f.id.clone()),
    })
}

/// Versión de la colección: lo que devuelve `get_collection`.
fn version(espacio: &Espacio, c: &Coleccion, cat: &Catalogo) -> String {
    detalle(espacio, c, cat)["collection_version"].as_str().unwrap_or_default().to_owned()
}

//! Catálogo de Colecciones (`coleccion.dart` y la lógica de
//! `library_colecciones.dart`): sagas con sus apartados, obras quitadas,
//! orden propio, ediciones y tomos de manga.
//!
//! Cada obra existe una sola vez en `Catalogo::obras`; los apartados guardan
//! su posición, así una obra compartida por dos colecciones es la misma.

mod biblioteca;
mod visibilidad;

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};

pub use biblioteca::{dia_de_salida, estado_en_plural, estado_obra, estado_tomo, obra_en_biblioteca, Portadas};
pub use visibilidad::PortadaElegida;

/// Parte de una saga, como «Saga principal» o «Spin-offs».
#[derive(Clone, Debug, Default)]
pub struct Grupo {
    pub nombre: String,
    /// Posiciones en `Catalogo::obras`.
    pub obras: Vec<usize>,
}

/// Saga del catálogo.
#[derive(Clone, Debug, Default)]
pub struct Coleccion {
    pub id: String,
    pub nombre: String,
    /// Otros nombres de saga o universo que abren esta colección.
    pub alias: Vec<String>,
    /// Portada inicial de la tarjeta, antes de elegir una desde la app.
    pub portada: Option<String>,
    /// Imagen apaisada para el fondo de su vista.
    pub fondo: Option<String>,
    /// Fecha prevista de las obras que aún no han salido, por su id (vacía
    /// si todavía no hay fecha).
    pub fechas: HashMap<String, String>,
    pub grupos: Vec<Grupo>,
}

impl Coleccion {
    pub fn nombres(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.nombre.as_str()).chain(self.alias.iter().map(String::as_str))
    }

    pub fn obras(&self) -> Vec<usize> {
        self.grupos.iter().flat_map(|g| g.obras.iter().copied()).collect()
    }

    /// `_coleccionDeTipo`: solo los apartados y obras de ese tipo.
    pub fn de_tipo(&self, tipo: Option<TipoBiblioteca>, cat: &Catalogo) -> Coleccion {
        let Some(tipo) = tipo else { return self.clone() };
        let grupos = self
            .grupos
            .iter()
            .map(|g| Grupo { nombre: g.nombre.clone(), obras: g.obras.iter().copied().filter(|&i| cat.obras[i].tipo == tipo).collect() })
            .filter(|g| !g.obras.is_empty())
            .collect();
        Coleccion { grupos, ..self.clone() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Catalogo {
    pub obras: Vec<ElementoBiblioteca>,
    pub colecciones: Vec<Coleccion>,
}

type Campos = Map<String, Value>;

fn texto<'a>(campos: &'a Campos, clave: &str) -> Option<&'a str> {
    campos.get(clave).and_then(Value::as_str)
}

fn lista<'a>(campos: &'a Campos, clave: &str) -> Vec<&'a Campos> {
    campos.get(clave).and_then(Value::as_array).map_or(Vec::new(), |l| l.iter().filter_map(Value::as_object).collect())
}

/// Entradas de todos los apartados de una colección.
fn entradas(campos: &Campos) -> Vec<&Campos> {
    lista(campos, "grupos").into_iter().flat_map(|g| lista(g, "obras")).collect()
}

/// `_obra`: la obra como elemento pendiente, con su saga y su clave.
fn obra(coleccion: &Campos, campos: &Campos) -> ElementoBiblioteca {
    let id_coleccion = texto(coleccion, "id").unwrap_or_default();
    let mut todo = campos.clone();
    todo.insert("status".into(), "pending".into());
    todo.insert("universeName".into(), coleccion.get("universo").cloned().unwrap_or(Value::Null));
    let saga = campos.get("collectionName").filter(|v| !v.is_null()).or_else(|| coleccion.get("nombre")).cloned().unwrap_or(Value::Null);
    todo.insert("collectionName".into(), saga);
    todo.insert("showCollectionNumber".into(), Value::Bool(campos.get("collectionNumber").is_some_and(|v| !v.is_null())));
    let clave = format!("{id_coleccion}/{}", texto(campos, "id").unwrap_or_default());
    todo.insert("catalogKeys".into(), Value::Array(vec![Value::String(clave)]));
    serde_json::from_value(Value::Object(todo)).unwrap_or_default()
}

/// `_coleccion`: la colección con sus apartados; las referencias usan las
/// obras ya creadas.
fn coleccion(campos: &Campos, indice: &HashMap<String, Vec<usize>>) -> Coleccion {
    let id = texto(campos, "id").unwrap_or_default().to_owned();
    let fechas = entradas(campos).into_iter().filter_map(|e| Some((texto(e, "id")?.to_owned(), texto(e, "fechaPrevista")?.to_owned()))).collect();
    let grupos = lista(campos, "grupos")
        .into_iter()
        .map(|g| {
            let obras = lista(g, "obras")
                .into_iter()
                .filter_map(|e| match texto(e, "ref") {
                    None => indice.get(&format!("{id}/{}", texto(e, "id").unwrap_or_default())),
                    Some(r) => indice.get(r),
                })
                .flatten()
                .copied()
                .collect();
            Grupo { nombre: texto(g, "nombre").unwrap_or_default().to_owned(), obras }
        })
        .collect();
    let alias = campos.get("alias").and_then(Value::as_array).map_or(Vec::new(), |l| l.iter().filter_map(Value::as_str).map(str::to_owned).collect());
    Coleccion {
        id,
        nombre: texto(campos, "nombre").unwrap_or_default().to_owned(),
        alias,
        portada: texto(campos, "portada").map(str::to_owned),
        fondo: texto(campos, "fondo").map(str::to_owned),
        fechas,
        grupos,
    }
}

fn clave_nombre(nombre: Option<&str>) -> String {
    nombre.unwrap_or_default().trim().to_lowercase()
}

impl Catalogo {
    /// Colección de una serie, con temporadas guardadas y del catálogo.
    pub fn de_temporadas(&self, espacio: &crate::Espacio, origen: &ElementoBiblioteca) -> Option<Self> {
        origen.temporada?;
        let nombre = super::temporadas::titulo(origen);
        let clave = crate::busqueda::normalizar(nombre);
        let mut temporadas = std::collections::BTreeMap::new();
        let hermanas = |obra: &ElementoBiblioteca| {
            super::temporadas::es_serie(obra) && crate::busqueda::normalizar(super::temporadas::titulo(obra)) == clave
        };
        for obra in self.obras.iter().chain(&espacio.estado.biblioteca).filter(|o| hermanas(o)) {
            if let Some(numero) = obra.temporada {
                temporadas.insert(numero, obra.clone());
            }
        }
        temporadas.insert(origen.temporada?, origen.clone());
        let mut obras: Vec<_> = temporadas.into_values().collect();
        for obra in &mut obras {
            if espacio.obra(&obra.id).is_some() {
                obra.claves_catalogo.clear();
            }
        }
        let grupos = vec![Grupo { nombre: "Temporadas".into(), obras: (0..obras.len()).collect() }];
        let coleccion = Coleccion { id: format!("temporadas:{clave}"), nombre: nombre.into(), grupos, ..Coleccion::default() };
        Some(Self { obras, colecciones: vec![coleccion] })
    }

    /// `Coleccion.desdeJson`: lee `assets/colecciones/colecciones.json`. Un
    /// universo incluye las colecciones cuyo `universo` es su nombre, y
    /// también las que indique `incluye`.
    pub fn desde_json(texto_json: &str) -> Self {
        let datos: Value = serde_json::from_str(texto_json).unwrap_or(Value::Null);
        let crudas = datos.as_object().map_or(Vec::new(), |d| lista(d, "colecciones"));
        let mut obras = Vec::new();
        let mut indice = HashMap::new();
        for campos in &crudas {
            for entrada in entradas(campos).into_iter().filter(|e| !e.contains_key("ref")) {
                let original = obra(campos, entrada);
                let clave = original.claves_catalogo[0].clone();
                let inicio = obras.len();
                for mut nueva in super::temporadas::desglosar(original.clone()) {
                    nueva.id = nueva.temporada.map_or_else(|| original.id.clone(), |n| super::temporadas::clave_temporada(&original.id, n));
                    obras.push(nueva);
                }
                indice.insert(clave, (inicio..obras.len()).collect());
            }
        }
        let propias: Vec<Coleccion> = crudas.iter().map(|c| coleccion(c, &indice)).collect();
        let universos: Vec<String> = crudas.iter().map(|c| clave_nombre(texto(c, "universo"))).collect();
        let incluye: Vec<Vec<usize>> = crudas
            .iter()
            .map(|c| {
                let ids = c.get("incluye").and_then(Value::as_array).map_or(Vec::new(), |l| l.iter().filter_map(Value::as_str).collect());
                ids.into_iter().filter_map(|id| propias.iter().position(|p| p.id == id)).collect()
            })
            .collect();
        let relaciones = Relaciones { propias: &propias, universos: &universos, incluye: &incluye };
        let colecciones = (0..propias.len()).map(|i| relaciones.completa(i, &mut Vec::new())).collect();
        Self { obras, colecciones }
    }

    pub fn por_id(&self, id: &str) -> Option<&Coleccion> {
        self.colecciones.iter().find(|c| c.id == id)
    }

    /// `_coleccionPorNombre`: la colección de una saga o universo.
    pub fn por_nombre(&self, nombre: &str) -> Option<&Coleccion> {
        let buscado = crate::busqueda::normalizar(nombre);
        self.colecciones.iter().find(|c| c.nombres().any(|n| crate::busqueda::normalizar(n) == buscado))
    }

    /// `_fechaPrevista`: vacía si no se conoce y `None` si ya salió.
    pub fn fecha_prevista(&self, obra: &ElementoBiblioteca) -> Option<&str> {
        self.colecciones
            .iter()
            .find(|c| c.fechas.contains_key(&obra.id) && c.obras().iter().any(|&i| self.obras[i].id == obra.id))
            .and_then(|c| c.fechas.get(&obra.id))
            .map(String::as_str)
    }

    /// `_tomosDe`: tomos del catálogo de la misma serie.
    pub fn tomos_de(&self, obra: &ElementoBiblioteca) -> Vec<&ElementoBiblioteca> {
        let saga = clave_nombre(obra.saga.as_deref());
        self.obras.iter().filter(|o| es_tomo(o) && clave_nombre(o.saga.as_deref()) == saga).collect()
    }

    /// `_clavesPorTitulo`: claves de las obras con el mismo tipo y título
    /// (una peli puede estar en su saga y en la de su director).
    pub fn claves_por_titulo(&self, item: &ElementoBiblioteca) -> Vec<String> {
        let titulo = crate::busqueda::normalizar(&item.titulo);
        let mut claves = Vec::new();
        for c in &self.colecciones {
            for i in c.obras() {
                let o = &self.obras[i];
                if !es_tomo(o) && o.tipo == item.tipo && crate::busqueda::normalizar(&o.titulo) == titulo {
                    claves.extend(o.claves_catalogo.iter().cloned());
                }
            }
        }
        claves
    }
}

struct Relaciones<'a> {
    propias: &'a [Coleccion],
    universos: &'a [String],
    incluye: &'a [Vec<usize>],
}

impl Relaciones<'_> {
    fn incluidas(&self, i: usize) -> Vec<usize> {
        let nombres: HashSet<String> = self.propias[i].nombres().map(|n| clave_nombre(Some(n))).collect();
        let mut lista = self.incluye[i].clone();
        lista.extend((0..self.propias.len()).filter(|&o| o != i && !self.incluye[i].contains(&o) && nombres.contains(&self.universos[o])));
        lista
    }

    fn completa(&self, i: usize, visitadas: &mut Vec<usize>) -> Coleccion {
        visitadas.push(i);
        let hijas: Vec<Coleccion> =
            self.incluidas(i).into_iter().filter(|o| !visitadas.contains(o)).map(|o| self.completa(o, &mut visitadas.clone())).collect();
        con_incluidas(&self.propias[i], &hijas)
    }
}

/// `_conIncluidas`: los apartados de las otras tras los propios, sin repetir
/// obras.
fn con_incluidas(base: &Coleccion, otras: &[Coleccion]) -> Coleccion {
    let mut c = base.clone();
    if otras.is_empty() {
        return c;
    }
    let mut vistas: HashSet<usize> = base.obras().into_iter().collect();
    for otra in otras {
        for grupo in &otra.grupos {
            let nuevas: Vec<usize> = grupo.obras.iter().copied().filter(|i| vistas.insert(*i)).collect();
            if nuevas.is_empty() {
                continue;
            }
            let (g, o) = (grupo.nombre.to_lowercase(), otra.nombre.to_lowercase());
            let nombre = if g.contains(&o) || o.contains(&g) { grupo.nombre.clone() } else { format!("{} · {}", otra.nombre, grupo.nombre) };
            c.grupos.push(Grupo { nombre, obras: nuevas });
        }
    }
    let mut fechas = HashMap::new();
    for otra in otras {
        fechas.extend(otra.fechas.clone());
    }
    fechas.extend(base.fechas.clone());
    c.fechas = fechas;
    c
}

/// Tomo individual de un manga.
pub fn es_tomo(obra: &ElementoBiblioteca) -> bool {
    obra.tipo == TipoBiblioteca::Libro && obra.ficha.creador.as_deref() == Some("Manga") && obra.numero_saga.is_some() && obra.saga.is_some()
}

/// `_claveObra`: la de su colección de origen, igual aunque se vea en otra.
pub fn clave_obra(c: &Coleccion, obra: &ElementoBiblioteca) -> String {
    obra.claves_catalogo.first().cloned().unwrap_or_else(|| format!("{}/{}", c.id, obra.id))
}

/// `_claveBorrada`.
pub fn clave_borrada(c: &Coleccion) -> String {
    format!("{}/borrada", c.id)
}

pub fn clave_grupo(c: &Coleccion, grupo: &str) -> String {
    format!("{}/grupo:{grupo}", c.id)
}

pub fn clave_orden(c: &Coleccion, grupo: &str) -> String {
    format!("{}/orden:{grupo}", c.id)
}

pub fn clave_orden_apartados(c: &Coleccion) -> String {
    format!("{}/orden-apartados", c.id)
}

pub fn clave_portada(c: &Coleccion) -> String {
    format!("{}/portada", c.id)
}

pub fn clave_seccion(nombre: &str) -> String {
    format!("colecciones/seccion:{nombre}")
}

/// `_segunOrden`: los que no aparecen siguen al final en su orden.
pub fn segun_orden<T>(elementos: Vec<T>, orden: Option<&[String]>, clave: impl Fn(&T) -> String) -> Vec<T> {
    let Some(orden) = orden else { return elementos };
    let posicion: HashMap<&str, usize> = orden.iter().enumerate().map(|(i, c)| (c.as_str(), i)).collect();
    let mut con: Vec<(usize, T)> = elementos
        .into_iter()
        .enumerate()
        .map(|(i, e)| {
            let c = clave(&e);
            (posicion.get(c.as_str()).copied().unwrap_or(orden.len() + i), e)
        })
        .collect();
    con.sort_by_key(|(p, _)| *p);
    con.into_iter().map(|(_, e)| e).collect()
}

/// `_soltar`: pone `movida` en el orden guardado junto a la que la sigue en
/// `vista` (o tras la que la precede), para que las obras que no se ven
/// conserven su sitio.
pub fn orden_tras_soltar(mut orden: Vec<String>, vista: &[String], movida: &str) -> Vec<String> {
    let Some(i) = vista.iter().position(|id| id == movida) else { return orden };
    if vista.len() < 2 {
        return orden;
    }
    orden.retain(|id| id != movida);
    let buscar = |id: &String| orden.iter().position(|o| o == id);
    let sitio = match (vista.get(i + 1), i.checked_sub(1)) {
        (Some(siguiente), _) => buscar(siguiente),
        (None, Some(anterior)) => buscar(&vista[anterior]).map(|p| p + 1),
        (None, None) => None,
    };
    orden.insert(sitio.unwrap_or(orden.len()), movida.to_owned());
    orden
}

/// Mueve `buscado` a la posición `destino` (o al final si se pasa).
pub fn mover_a<T: PartialEq>(lista: &mut Vec<T>, buscado: &T, destino: usize) {
    if let Some(i) = lista.iter().position(|x| x == buscado) {
        let x = lista.remove(i);
        lista.insert(destino.min(lista.len()), x);
    }
}

/// Resumen de la cabecera de una colección (`_resumen`).
pub fn resumen(obras: &[(&ElementoBiblioteca, Option<EstadoBiblioteca>)]) -> String {
    let completadas = obras.iter().filter(|(_, e)| *e == Some(EstadoBiblioteca::Completado)).count();
    if !obras.is_empty() && obras.iter().all(|(o, _)| es_tomo(o)) {
        return format!("{} tomos · {completadas} leídos", obras.len());
    }
    if !obras.is_empty() && obras.iter().all(|(o, _)| o.temporada.is_some()) {
        let unidad = if obras.len() == 1 { "temporada" } else { "temporadas" };
        return format!("{} {unidad} · {completadas} vistas", obras.len());
    }
    let nombre = unidad(obras.iter().map(|(o, _)| *o));
    let en_biblioteca = obras.iter().filter(|(_, e)| e.is_some()).count();
    format!("{} {nombre} · {en_biblioteca} en tu Biblioteca · {completadas} completadas", obras.len())
}

/// «juegos», «libros», «pelis y series» u «obras» si se mezclan.
pub fn unidad<'a>(obras: impl Iterator<Item = &'a ElementoBiblioteca>) -> String {
    let tipos: HashSet<TipoBiblioteca> = obras.map(|o| o.tipo).collect();
    match tipos.iter().next() {
        Some(t) if tipos.len() == 1 => super::textos::tipo_plural(*t).to_lowercase(),
        _ => "obras".to_owned(),
    }
}

#[cfg(test)]
mod pruebas;

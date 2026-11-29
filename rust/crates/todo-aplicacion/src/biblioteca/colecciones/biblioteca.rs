//! Las obras del catálogo frente a la Biblioteca: su ficha, su estado,
//! añadirlas, los tomos de manga y las colecciones que desaparecen.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde_json::Value;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoPublicacion, TipoBiblioteca};

use super::{clave_borrada, clave_obra, clave_orden, clave_orden_apartados, clave_portada, es_tomo, segun_orden, Catalogo, Coleccion, Grupo};
use crate::biblioteca::editor::DatosObra;
use crate::busqueda::normalizar;
use crate::Espacio;

/// Copia de portadas a la carpeta de Biblioteca (la hace la interfaz).
pub trait Portadas {
    /// `_copyLibraryCoverBytes`: copia con un nombre nuevo y da la ruta.
    fn copiar(&self, origen: &str) -> Option<String>;
    /// `_portadaDeTomo`: copia una sola vez, con el nombre dado.
    fn copiar_con_nombre(&self, origen: &str, nombre: &str) -> Option<String>;
}

/// `_obraEnBiblioteca`: la ficha de la obra, si existe. Los tomos de un
/// manga comparten la de la serie; las enlazadas se reconocen por su clave y
/// las demás por tipo y título.
pub fn obra_en_biblioteca<'a>(e: &'a Espacio, obra: &ElementoBiblioteca) -> Option<&'a ElementoBiblioteca> {
    let lista = &e.estado.biblioteca;
    if es_tomo(obra) {
        let serie = normalizar(obra.saga.as_deref().unwrap_or_default());
        return lista
            .iter()
            .find(|i| i.tipo == TipoBiblioteca::Libro && (normalizar(&i.titulo) == serie || i.saga.as_deref().map(normalizar) == Some(serie.clone())));
    }
    if let Some(clave) = obra.claves_catalogo.first() {
        if let Some(i) = lista.iter().find(|i| i.claves_catalogo.contains(clave)) {
            return Some(i);
        }
    }
    let titulo = normalizar(&obra.titulo);
    lista.iter().find(|i| i.claves_catalogo.is_empty() && i.tipo == obra.tipo && normalizar(&i.titulo) == titulo)
}

/// `_estadoObra`: en un tomo, el suyo (leído, leyéndose o `None` sin leer).
pub fn estado_obra(e: &Espacio, obra: &ElementoBiblioteca) -> Option<EstadoBiblioteca> {
    let item = obra_en_biblioteca(e, obra)?;
    if !es_tomo(obra) {
        return Some(item.estado);
    }
    let tomo = obra.numero_saga?;
    if item.tomos_leidos.contains(&tomo) {
        Some(EstadoBiblioteca::Completado)
    } else {
        (item.tomo_actual == Some(tomo)).then_some(EstadoBiblioteca::EnCurso)
    }
}

/// `_estadoEnPlural`.
pub fn estado_en_plural(estado: EstadoBiblioteca, tomos: bool) -> &'static str {
    match (estado, tomos) {
        (EstadoBiblioteca::Pendiente, true) => "sin leer",
        (EstadoBiblioteca::Pendiente, false) => "pendientes",
        (EstadoBiblioteca::EnCurso, true) => "leyendo",
        (EstadoBiblioteca::EnCurso, false) => "en curso",
        (EstadoBiblioteca::Completado, true) => "leídos",
        (EstadoBiblioteca::Completado, false) => "completadas",
    }
}

/// `_estadoTomo`.
pub fn estado_tomo(estado: Option<EstadoBiblioteca>) -> &'static str {
    match estado {
        Some(EstadoBiblioteca::Completado) => "Leído",
        Some(EstadoBiblioteca::EnCurso) => "Leyendo",
        _ => "Sin leer",
    }
}

const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];

/// `_diaDeSalida`: el día si la fecha prevista es exacta, como «18 de
/// febrero de 2027».
pub fn dia_de_salida(texto: &str) -> Option<NaiveDate> {
    let bajo = texto.to_lowercase();
    let palabras: Vec<&str> = bajo.split_whitespace().collect();
    palabras.windows(5).find_map(|v| {
        let dia: u32 = v[0].trim_start_matches(|c: char| !c.is_ascii_digit()).parse().ok().filter(|_| v[0].len() <= 2)?;
        let mes = MESES.iter().position(|m| *m == v[2])? as u32 + 1;
        let anio: i32 = v[4].get(..4)?.parse().ok()?;
        (v[1] == "de" && v[3] == "de").then_some(())?;
        NaiveDate::from_ymd_opt(anio, mes, dia)
    })
}

/// Nombre de la copia de la portada de un tomo (`_portadaDeTomo`).
fn nombre_portada_tomo(tomo: &ElementoBiblioteca) -> String {
    let mut slug = String::new();
    for c in normalizar(tomo.saga.as_deref().unwrap_or_default()).chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            slug.push(c);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    format!("cover_tomo_{slug}_{}.jpg", tomo.numero_saga.unwrap_or_default())
}

/// La sinopsis del primer tomo sin la frase de la edición.
fn sin_edicion(nota: &str) -> String {
    let Some(inicio) = nota.find("Tomo 1 de la edición") else { return nota.trim().to_owned() };
    let fin = nota[inicio..].find('.').map_or(nota.len(), |p| inicio + p + 1);
    format!("{}{}", nota[..inicio].trim_end(), &nota[fin..]).trim().to_owned()
}

impl Espacio {
    /// `linkLibraryItemsToCatalog`: no cambia la fecha de modificación.
    pub fn enlazar_con_catalogo(&mut self, enlaces: &HashMap<String, Vec<String>>) {
        let mut cambiado = false;
        for item in &mut self.estado.biblioteca {
            let Some(claves) = enlaces.get(&item.id) else { continue };
            for clave in claves {
                if !item.claves_catalogo.contains(clave) {
                    item.claves_catalogo.push(clave.clone());
                    cambiado = true;
                }
            }
        }
        if cambiado {
            self.marcar_cambio();
        }
    }

    /// `dissolveLibraryCollections`: quita la saga o el universo de las fichas
    /// cuya colección ha desaparecido.
    pub fn disolver_colecciones(&mut self, nombres: &[String]) {
        let clave = |v: Option<&str>| v.unwrap_or_default().trim().to_lowercase();
        let buscados: Vec<String> = nombres.iter().map(|n| clave(Some(n))).collect();
        let mut cambiado = false;
        for item in &mut self.estado.biblioteca {
            let saga = buscados.contains(&clave(item.saga.as_deref()));
            let universo = buscados.contains(&clave(item.universo.as_deref()));
            if saga {
                item.saga = None;
                item.numero_saga = None;
                item.ver_numero_saga = false;
            }
            if universo {
                item.universo = None;
            }
            cambiado |= saga || universo;
        }
        if cambiado {
            self.marcar_cambio();
        }
    }
}

impl Catalogo {
    /// `_coleccionVigente`: con menos de dos obras sin quitar ya no es saga.
    pub fn vigente(&self, e: &Espacio, c: &Coleccion) -> bool {
        let ocultas = e.colecciones_ocultas();
        !ocultas.contains(&clave_borrada(c).as_str())
            && c.obras().into_iter().filter(|&i| !ocultas.contains(&clave_obra(c, &self.obras[i]).as_str())).count() >= 2
    }

    /// `_disolverColeccionesSinObras`.
    pub fn disolver_sin_obras(&self, e: &mut Espacio) {
        let nombres: Vec<String> =
            self.colecciones.iter().filter(|c| !self.vigente(e, c)).flat_map(|c| c.nombres().map(str::to_owned).collect::<Vec<_>>()).collect();
        if !nombres.is_empty() {
            e.disolver_colecciones(&nombres);
        }
    }

    /// Fichas de Biblioteca que perderían la saga o el universo al borrarla.
    pub fn fichas_de(e: &Espacio, c: &Coleccion) -> usize {
        let nombres: Vec<String> = c.nombres().map(str::to_lowercase).collect();
        let tiene = |v: Option<&str>| nombres.contains(&v.unwrap_or_default().to_lowercase());
        e.estado.biblioteca.iter().filter(|i| tiene(i.saga.as_deref()) || tiene(i.universo.as_deref())).count()
    }

    /// `_borrarColeccion` ya confirmado.
    pub fn borrar(&self, e: &mut Espacio, c: &Coleccion) {
        e.poner_coleccion_oculta(&clave_borrada(c), true);
        self.disolver_sin_obras(e);
    }

    /// `_enlazarBibliotecaConCatalogo`: empareja por tipo y título las
    /// fichas aún sin enlace.
    pub fn enlazar(&self, e: &mut Espacio) {
        let enlaces: HashMap<String, Vec<String>> = e
            .estado
            .biblioteca
            .iter()
            .filter(|i| i.claves_catalogo.is_empty())
            .map(|i| (i.id.clone(), self.claves_por_titulo(i)))
            .filter(|(_, c)| !c.is_empty())
            .collect();
        if !enlaces.is_empty() {
            e.enlazar_con_catalogo(&enlaces);
        }
    }

    /// Apartados en el orden elegido a mano.
    pub fn grupos_ordenados<'a>(&self, e: &Espacio, c: &'a Coleccion, grupos: Vec<&'a Grupo>) -> Vec<&'a Grupo> {
        segun_orden(grupos, e.orden_coleccion(&clave_orden_apartados(c)).as_deref(), |g| g.nombre.clone())
    }

    /// `_obrasDelApartado`.
    pub fn obras_del_apartado(&self, e: &Espacio, c: &Coleccion, g: &Grupo) -> Vec<usize> {
        segun_orden(g.obras.clone(), e.orden_coleccion(&clave_orden(c, &g.nombre)).as_deref(), |&i| self.obras[i].id.clone())
    }

    /// `_obrasEnSuOrden`.
    pub fn obras_en_su_orden(&self, e: &Espacio, c: &Coleccion) -> Vec<usize> {
        self.grupos_ordenados(e, c, c.grupos.iter().collect()).into_iter().flat_map(|g| self.obras_del_apartado(e, c, g)).collect()
    }

    /// `_portadasEnlazadas`: portada de Biblioteca por clave del catálogo.
    pub fn portadas_enlazadas(e: &Espacio) -> HashMap<String, String> {
        let mut portadas = HashMap::new();
        for item in &e.estado.biblioteca {
            let Some(ruta) = item.portada.as_deref().filter(|r| !r.is_empty()) else { continue };
            for clave in &item.claves_catalogo {
                portadas.entry(clave.clone()).or_insert_with(|| ruta.to_owned());
            }
        }
        portadas
    }

    /// `_obraEditada`: con los cambios propios y la portada de su ficha.
    pub fn editada(&self, e: &Espacio, c: &Coleccion, i: usize, portadas: &HashMap<String, String>) -> ElementoBiblioteca {
        let obra = &self.obras[i];
        let clave = clave_obra(c, obra);
        let mut editada = match e.edicion_coleccion(&clave) {
            None => obra.clone(),
            Some(cambios) => {
                let mut campos = serde_json::to_value(obra).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default();
                campos.extend(cambios.clone());
                campos.insert("id".into(), Value::String(obra.id.clone()));
                campos.insert("status".into(), "pending".into());
                serde_json::from_value(Value::Object(campos)).unwrap_or_else(|_| obra.clone())
            }
        };
        if let Some(p) = portadas.get(&clave).filter(|_| !es_tomo(obra)) {
            editada.portada = Some(p.clone());
        }
        editada
    }

    /// `_portadaColeccion`: la elegida a mano para la tarjeta, si la hay.
    pub fn portada_coleccion(&self, e: &Espacio, c: &Coleccion) -> Option<String> {
        let seleccion = e.edicion_coleccion(&clave_portada(c))?;
        let ruta = seleccion.get("coverUrl").and_then(Value::as_str);
        let clave = seleccion.get("workKey").and_then(Value::as_str);
        let original = self.por_id(&c.id).unwrap_or(c);
        for i in original.obras() {
            let obra = &self.obras[i];
            let clave_o = clave_obra(original, obra);
            let editada = e.edicion_coleccion(&clave_o).and_then(|m| m.get("coverUrl")).and_then(Value::as_str);
            let coincide = match clave {
                Some(k) => k == clave_o,
                None => ruta.is_some_and(|r| Some(r) == obra.portada.as_deref() || Some(r) == editada),
            };
            if coincide {
                let enlazada = (!es_tomo(obra)).then(|| obra_en_biblioteca(e, obra)).flatten().and_then(|i| i.portada.clone());
                return enlazada.or(editada.map(str::to_owned)).or_else(|| obra.portada.clone());
            }
        }
        ruta.map(str::to_owned)
    }

    /// `_ponerEstadoObra`: la añade con ese estado o cambia el que tenía.
    pub fn poner_estado(&self, e: &mut Espacio, obra: &ElementoBiblioteca, estado: EstadoBiblioteca, portadas: &dyn Portadas) {
        if es_tomo(obra) {
            if obra_en_biblioteca(e, obra).is_none() {
                self.anadir_serie(e, obra, portadas);
            }
            self.poner_estado_tomo(e, obra, estado, portadas);
            return;
        }
        match obra_en_biblioteca(e, obra).map(|i| i.id.clone()) {
            Some(id) => {
                e.poner_estado_obra(&id, estado, None);
            }
            None => self.anadir_obra(e, obra, estado, portadas),
        }
    }

    /// `_anadirObraABiblioteca`: copia la portada y la crea enlazada.
    fn anadir_obra(&self, e: &mut Espacio, obra: &ElementoBiblioteca, estado: EstadoBiblioteca, portadas: &dyn Portadas) {
        let portada = obra.portada.as_deref().and_then(|p| portadas.copiar(p));
        if obra_en_biblioteca(e, obra).is_some() {
            return;
        }
        let mut d = DatosObra::de(obra);
        d.estado = estado;
        d.completado = None;
        d.portada = portada.unwrap_or_default();
        let id = e.crear_obra(&d);
        let mut claves = obra.claves_catalogo.clone();
        for clave in self.claves_por_titulo(obra) {
            if !claves.contains(&clave) {
                claves.push(clave);
            }
        }
        e.enlazar_con_catalogo(&HashMap::from([(id, claves)]));
    }

    /// `_anadirSerieABiblioteca`: la ficha del manga a partir de su primer
    /// tomo.
    fn anadir_serie(&self, e: &mut Espacio, tomo: &ElementoBiblioteca, portadas: &dyn Portadas) {
        let mut tomos = self.tomos_de(tomo);
        tomos.sort_by_key(|t| t.numero_saga);
        let primero = tomos.first().copied().unwrap_or(tomo);
        let portada = primero.portada.as_deref().and_then(|p| portadas.copiar(p));
        if obra_en_biblioteca(e, tomo).is_some() {
            return;
        }
        let serie = tomo.saga.clone().unwrap_or_default();
        let base = ElementoBiblioteca {
            tipo: TipoBiblioteca::Libro,
            titulo: serie.clone(),
            estado: EstadoBiblioteca::Pendiente,
            portada,
            enlace: primero.enlace.clone(),
            universo: primero.universo.clone(),
            saga: Some(serie),
            publicacion: Some(EstadoPublicacion::EnEmision),
            ..ElementoBiblioteca::default()
        };
        let mut d = DatosObra::de(&base);
        d.nota = primero.ficha.note.as_deref().map(sin_edicion).unwrap_or_default();
        d.autor = primero.ficha.author.clone().unwrap_or_default();
        d.anio_salida = primero.ficha.anio_salida.map(|a| a.to_string()).unwrap_or_default();
        d.creador = "Manga".into();
        d.genero = primero.ficha.genre.clone().unwrap_or_default();
        e.crear_obra(&d);
    }

    /// `_ponerEstadoTomo`: marca el tomo y ajusta la serie (pendiente sin nada
    /// leído, completada con todo leído de una serie terminada y en curso en
    /// los demás casos); la portada pasa a ser la del tomo por el que se va.
    fn poner_estado_tomo(&self, e: &mut Espacio, obra: &ElementoBiblioteca, estado: EstadoBiblioteca, portadas: &dyn Portadas) {
        let (Some(item), Some(tomo)) = (obra_en_biblioteca(e, obra).cloned(), obra.numero_saga) else { return };
        let mut leidos: Vec<i64> = item.tomos_leidos.iter().copied().filter(|&t| t != tomo).collect();
        let mut actual = item.tomo_actual.filter(|&t| t != tomo);
        match estado {
            EstadoBiblioteca::Completado => leidos.push(tomo),
            EstadoBiblioteca::EnCurso => actual = Some(tomo),
            EstadoBiblioteca::Pendiente => {}
        }
        leidos.sort_unstable();
        leidos.dedup();
        let tomos = self.tomos_de(obra);
        let por_leer = actual.or_else(|| leidos.last().map(|&u| if tomos.iter().any(|t| t.numero_saga == Some(u + 1)) { u + 1 } else { u }));
        let portada = tomos.iter().find(|t| t.numero_saga == por_leer && por_leer.is_some()).and_then(|t| {
            let origen = t.portada.as_deref()?;
            if origen.starts_with("assets/") {
                portadas.copiar_con_nombre(origen, &nombre_portada_tomo(t))
            } else {
                Some(origen.to_owned())
            }
        });
        let terminada = item.publicacion == Some(EstadoPublicacion::Terminada);
        let nuevo = if leidos.is_empty() && actual.is_none() {
            EstadoBiblioteca::Pendiente
        } else if leidos.len() >= tomos.len() && actual.is_none() && terminada {
            EstadoBiblioteca::Completado
        } else {
            EstadoBiblioteca::EnCurso
        };
        let mut vigente = obra_en_biblioteca(e, obra).cloned().unwrap_or(item);
        vigente.estado = nuevo;
        vigente.portada = portada.or(vigente.portada);
        vigente.tomos_leidos = leidos;
        vigente.tomo_actual = actual;
        e.actualizar_obra(vigente);
    }
}

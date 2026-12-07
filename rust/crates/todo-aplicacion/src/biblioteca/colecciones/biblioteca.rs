//! Las obras del catálogo frente a la Biblioteca: su ficha, su estado,
//! añadirlas, los tomos de manga y las colecciones que desaparecen.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde_json::Value;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};

use super::{clave_borrada, clave_obra, clave_orden, clave_orden_apartados, clave_portada, es_tomo, segun_orden, Catalogo, Coleccion, Grupo};
use crate::biblioteca::editor::DatosObra;
use crate::busqueda::normalizar;
use crate::Espacio;

/// Copia de portadas a la carpeta de Biblioteca (la hace la interfaz).
pub trait Portadas {
    /// `_copyLibraryCoverBytes`: copia con un nombre nuevo y da la ruta.
    fn copiar(&self, origen: &str) -> Option<String>;
}

/// Busca la ficha individual de la obra en Biblioteca.
pub fn obra_en_biblioteca<'a>(e: &'a Espacio, obra: &ElementoBiblioteca) -> Option<&'a ElementoBiblioteca> {
    let lista = &e.estado.biblioteca;
    if obra.temporada.is_some() {
        if let Some(guardada) = e.obra(&obra.id).filter(|o| o.temporada == obra.temporada) {
            return Some(guardada);
        }
    }
    if let Some(clave) = obra.claves_catalogo.first() {
        if let Some(i) = lista.iter().find(|i| i.claves_catalogo.contains(clave)) {
            return Some(i);
        }
    }
    if es_tomo(obra) {
        return lista.iter().find(|i| es_tomo(i) && i.numero_saga == obra.numero_saga && clave_manga(i) == clave_manga(obra));
    }
    let titulo = normalizar(&obra.titulo);
    lista.iter().find(|i| i.claves_catalogo.is_empty() && i.tipo == obra.tipo && normalizar(&i.titulo) == titulo)
}

pub fn estado_obra(e: &Espacio, obra: &ElementoBiblioteca) -> Option<EstadoBiblioteca> {
    obra_en_biblioteca(e, obra).map(|i| i.estado)
}

fn clave_manga(obra: &ElementoBiblioteca) -> String {
    normalizar(obra.saga.as_deref().unwrap_or(&obra.titulo))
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
    pub fn coleccion_de_tomos(&self, espacio: &Espacio, manga: &ElementoBiblioteca) -> Option<&Coleccion> {
        if manga.tipo != TipoBiblioteca::Libro || manga.ficha.creador.as_deref() != Some("Manga") {
            return None;
        }
        [manga.saga.as_deref(), Some(manga.titulo.as_str())].into_iter().flatten().find_map(|nombre| {
            let coleccion = self.por_nombre(nombre)?;
            let enlazada = coleccion.obras().into_iter().any(|i| {
                let tomo = &self.obras[i];
                es_tomo(tomo) && obra_en_biblioteca(espacio, tomo).is_some_and(|ficha| ficha.id == manga.id)
            });
            (enlazada && self.vigente(espacio, coleccion)).then_some(coleccion)
        })
    }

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
        if let Some(numero) = obra.temporada {
            if super::super::temporadas::es_serie(&editada) {
                super::super::temporadas::fijar(&mut editada, numero);
            }
        }
        if let Some(p) = portadas.get(&clave) {
            editada.portada = Some(p.clone());
        }
        editada
    }

    /// `_portadaColeccion`: la elegida a mano para la tarjeta, si la hay.
    pub fn portada_coleccion(&self, e: &Espacio, c: &Coleccion) -> Option<String> {
        let Some(seleccion) = e.edicion_coleccion(&clave_portada(c)) else {
            return c.portada.clone();
        };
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
                let enlazada = obra_en_biblioteca(e, obra).and_then(|i| i.portada.clone());
                return enlazada.or(editada.map(str::to_owned)).or_else(|| obra.portada.clone());
            }
        }
        ruta.map(str::to_owned)
    }

    /// `_ponerEstadoObra`: la añade con ese estado o cambia el que tenía.
    pub fn poner_estado(&self, e: &mut Espacio, obra: &ElementoBiblioteca, estado: EstadoBiblioteca, portadas: &dyn Portadas) {
        match obra_en_biblioteca(e, obra).map(|i| i.id.clone()) {
            Some(id) => {
                e.poner_estado_obra(&id, estado, None);
            }
            None => self.anadir_obra(e, obra, estado, portadas),
        }
    }

    /// `_anadirObraABiblioteca`: copia la portada y la crea enlazada.
    fn anadir_obra(&self, e: &mut Espacio, obra: &ElementoBiblioteca, estado: EstadoBiblioteca, portadas: &dyn Portadas) {
        let portada = obra.portada.as_deref().and_then(|p| portadas.copiar(p).or_else(|| Some(p.to_owned())));
        if obra_en_biblioteca(e, obra).is_some() {
            return;
        }
        let mut d = DatosObra::de(obra);
        if es_tomo(obra) {
            d.ver_numero_saga = true;
        }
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

    /// Conserva la ficha anterior como el tomo identificado y separa los tomos leídos explícitamente.
    pub fn desglosar_mangas(&self, espacio: &mut Espacio) -> bool {
        let antiguas: Vec<_> = espacio
            .estado
            .biblioteca
            .iter()
            .filter(|o| o.tipo == TipoBiblioteca::Libro && o.ficha.creador.as_deref() == Some("Manga") && o.numero_saga.is_none())
            .cloned()
            .collect();
        let mut cambiado = false;
        for antigua in antiguas {
            let nombre = clave_manga(&antigua);
            let plantillas: Vec<_> = self.obras.iter().filter(|o| es_tomo(o) && clave_manga(o) == nombre).collect();
            let elegido = antigua.tomo_actual.or_else(|| antigua.tomos_leidos.iter().copied().max()).unwrap_or(1);
            let Some(plantilla) = plantillas.iter().copied().find(|o| o.numero_saga == Some(elegido)) else { continue };
            let principal = tomo_principal(&antigua, plantilla, elegido);
            if let Some(guardada) = espacio.estado.biblioteca.iter_mut().find(|o| o.id == antigua.id) {
                *guardada = principal;
            }
            cambiado = true;
            for tomo in plantillas.into_iter().filter(|o| o.numero_saga.is_some_and(|n| n != elegido && antigua.tomos_leidos.contains(&n))) {
                if obra_en_biblioteca(espacio, tomo).is_some() {
                    continue;
                }
                let mut nuevo = tomo.clone();
                nuevo.id = format!("{}-tomo-{}", antigua.id, tomo.numero_saga.unwrap_or_default());
                nuevo.estado = EstadoBiblioteca::Completado;
                nuevo.creado.clone_from(&antigua.creado);
                nuevo.ver_numero_saga = true;
                espacio.estado.biblioteca.push(nuevo);
            }
        }
        cambiado
    }
}

/// La ficha antigua de un manga convertida en el tomo `elegido` del catálogo.
fn tomo_principal(antigua: &ElementoBiblioteca, plantilla: &ElementoBiblioteca, elegido: i64) -> ElementoBiblioteca {
    let mut principal = antigua.clone();
    principal.titulo = plantilla.titulo.clone();
    principal.saga = plantilla.saga.clone();
    principal.numero_saga = Some(elegido);
    principal.ver_numero_saga = true;
    principal.claves_catalogo.clone_from(&plantilla.claves_catalogo);
    principal.portada = principal.portada.or_else(|| plantilla.portada.clone());
    principal.publicacion = principal.publicacion.or(plantilla.publicacion);
    principal.ficha.pages = plantilla.ficha.pages.clone().or(principal.ficha.pages);
    principal.progreso_total = plantilla.progreso_total.or(principal.progreso_total);
    if antigua.tomos_leidos.contains(&elegido) {
        principal.estado = EstadoBiblioteca::Completado;
    }
    principal.tomo_actual = None;
    principal.tomos_leidos.clear();
    principal
}

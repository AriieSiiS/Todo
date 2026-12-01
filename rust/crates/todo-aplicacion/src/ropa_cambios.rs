//! Comandos de Ropa (`todo_workspace_ropa.dart`). Las imágenes se copian
//! aparte (`todo_almacen::imagenes_ropa`); aquí solo cambian las rutas.

use chrono::{Duration, NaiveDate, NaiveDateTime};
use serde_json::{json, Value};
use todo_dominio::fecha::FechaHora;
use todo_dominio::ropa::{Clima, Conjunto, DiaPlanificado, EnMaleta, EstadoLavado, Maleta, Prenda};
use todo_dominio::Extra;

use crate::ropa_taxonomia::{normalizar_categoria, normalizar_colores, normalizar_ocasiones, normalizar_temporadas};
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Lo que guarda el editor de prendas (`saveWardrobeItem`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosPrenda {
    pub nombre: String,
    pub categoria: String,
    pub material: String,
    pub colores: Vec<String>,
    pub temporadas: Vec<String>,
    pub ocasiones: Vec<String>,
    pub etiquetas: Vec<String>,
    pub lavado: EstadoLavado,
    pub favorita: bool,
    pub precio: Option<f64>,
    /// Rutas relativas nuevas (imagen, miniatura, sha) o `None` si no cambia.
    pub imagen: Option<(String, String, String)>,
    pub quitar_imagen: bool,
}

/// Etiquetas sin vacías ni repetidas.
fn limpiar_etiquetas(etiquetas: &[String]) -> Vec<String> {
    let mut lista: Vec<String> = Vec::new();
    for e in etiquetas.iter().map(|e| e.trim()).filter(|e| !e.is_empty()) {
        if !lista.iter().any(|x| x == e) {
            lista.push(e.to_owned());
        }
    }
    lista
}

/// «a, b, c» → etiquetas (`_splitTags`).
/// Id para una prenda nueva.
pub fn nuevo_id_prenda() -> String {
    nuevo_id("wardrobe-item")
}

pub fn separar_etiquetas(texto: &str) -> Vec<String> {
    texto.split(',').map(str::trim).filter(|e| !e.is_empty()).map(str::to_owned).collect()
}

/// Imagen, miniatura y huella que se guardan: la nueva, ninguna o la de antes.
fn imagen_elegida(d: &DatosPrenda, extra: &Extra, (imagen, miniatura): (&str, &str)) -> (String, String, String) {
    match (&d.imagen, d.quitar_imagen) {
        (Some(nueva), _) => nueva.clone(),
        (None, true) => Default::default(),
        (None, false) => {
            let sha = extra.get("imageSha256").and_then(Value::as_str).unwrap_or_default();
            (imagen.to_owned(), miniatura.to_owned(), sha.to_owned())
        }
    }
}

/// Lo que se edita de un conjunto (`updateWardrobeOutfit`).
pub struct DatosConjunto {
    pub nombre: String,
    pub prendas: Vec<String>,
    pub ocasion: String,
    pub etiquetas: Vec<String>,
}

impl Espacio {
    fn ahora_iso(&self) -> Value {
        FechaHora::local(self.ahora()).texto().into()
    }

    fn con_prenda(&mut self, id: &str, cambio: impl FnOnce(&mut Prenda)) {
        let ahora = self.ahora_iso();
        if let Some(p) = self.estado.prendas.iter_mut().find(|p| p.id == id) {
            cambio(p);
            p.extra.insert("updatedAt".into(), ahora);
            self.marcar_cambio();
        }
    }

    fn con_maleta(&mut self, id: &str, cambio: impl FnOnce(&mut Maleta) -> bool) {
        if let Some(m) = self.estado.maletas.iter_mut().find(|m| m.id == id) {
            if cambio(m) {
                self.marcar_cambio();
            }
        }
    }

    pub fn alternar_favorita(&mut self, id: &str) {
        self.con_prenda(id, |p| p.favorita = !p.favorita);
    }

    pub fn poner_lavado(&mut self, id: &str, estado: EstadoLavado) {
        self.con_prenda(id, |p| p.lavado = estado);
    }

    /// Crea o actualiza una prenda (una nueva puede traer ya su id, el de
    /// `nuevo_id_prenda`, para nombrar su imagen); devuelve su id. Las rutas de imagen que
    /// deja de usar quedan en el segundo valor para borrarlas.
    pub fn guardar_prenda(&mut self, existente: Option<&str>, d: &DatosPrenda) -> (String, Vec<String>) {
        let ahora = self.ahora_iso();
        let previa = existente.and_then(|id| self.prenda(id)).cloned();
        let id = previa.as_ref().map(|p| p.id.clone()).or_else(|| existente.map(str::to_owned)).unwrap_or_else(nuevo_id_prenda);
        let mut extra = previa.as_ref().map(|p| p.extra.clone()).unwrap_or_default();
        extra.entry("createdAt").or_insert_with(|| ahora.clone());
        extra.insert("updatedAt".into(), ahora);
        let (antes_imagen, antes_miniatura) = previa.as_ref().map(|p| (p.imagen.clone(), p.miniatura.clone())).unwrap_or_default();
        let (imagen, miniatura, sha) = imagen_elegida(d, &extra, (&antes_imagen, &antes_miniatura));
        extra.insert("imageSha256".into(), sha.into());
        let prenda = Prenda {
            id: id.clone(),
            nombre: d.nombre.trim().to_owned(),
            categoria: normalizar_categoria(&d.categoria),
            imagen: imagen.clone(),
            miniatura: miniatura.clone(),
            colores: normalizar_colores(d.colores.iter().map(String::as_str)),
            material: d.material.trim().to_owned(),
            temporadas: normalizar_temporadas(d.temporadas.iter().map(String::as_str)),
            ocasiones: normalizar_ocasiones(d.ocasiones.iter().map(String::as_str)),
            etiquetas: limpiar_etiquetas(&d.etiquetas),
            favorita: d.favorita,
            archivada: previa.as_ref().is_some_and(|p| p.archivada),
            lavado: d.lavado,
            usos: previa.as_ref().map_or(0, |p| p.usos),
            ultimo_uso: previa.as_ref().and_then(|p| p.ultimo_uso.clone()),
            precio: d.precio,
            extra,
        };
        match self.estado.prendas.iter().position(|p| p.id == id) {
            Some(i) => self.estado.prendas[i] = prenda,
            None => self.estado.prendas.push(prenda),
        }
        self.marcar_cambio();
        let sobrantes = [antes_imagen, antes_miniatura].into_iter().filter(|r| !r.is_empty() && *r != imagen && *r != miniatura).collect();
        (id, sobrantes)
    }

    /// `deleteWardrobeItem`: también la quita de conjuntos, planes y maletas.
    pub fn borrar_prenda(&mut self, id: &str) {
        self.estado.prendas.retain(|p| p.id != id);
        for c in &mut self.estado.conjuntos {
            c.prendas.retain(|p| p != id);
        }
        self.estado.planificacion.retain(|d| !(d.prendas.len() == 1 && d.prendas[0] == id));
        for m in &mut self.estado.maletas {
            m.prendas.retain(|e| e.prenda != id);
            m.descartadas.retain(|p| p != id);
        }
        self.marcar_cambio();
    }

    fn ids_existentes(&self, ids: &[String]) -> Vec<String> {
        let mut lista: Vec<String> = Vec::new();
        for id in ids {
            if self.prenda(id).is_some() && !lista.contains(id) {
                lista.push(id.clone());
            }
        }
        lista
    }

    pub fn crear_conjunto(&mut self, nombre: &str, ids: &[String]) -> String {
        let id = nuevo_id("wardrobe-outfit");
        let mut extra = Extra::new();
        extra.insert("createdAt".into(), self.ahora_iso());
        let nombre = nombre.trim();
        self.estado.conjuntos.push(Conjunto {
            id: id.clone(),
            nombre: if nombre.is_empty() { "Conjunto sin nombre".into() } else { nombre.into() },
            prendas: self.ids_existentes(ids),
            ocasion: String::new(),
            etiquetas: Vec::new(),
            render: String::new(),
            extra,
        });
        self.marcar_cambio();
        id
    }

    /// `updateWardrobeOutfit`. Si cambian las prendas se quita el render y
    /// se devuelve su ruta para borrarla.
    pub fn editar_conjunto(&mut self, id: &str, d: &DatosConjunto) -> Option<String> {
        let ids = &d.prendas;
        let prendas = self.ids_existentes(ids);
        let c = self.estado.conjuntos.iter_mut().find(|c| c.id == id)?;
        let cambian = {
            let (mut a, mut b) = (c.prendas.clone(), ids.to_vec());
            a.sort();
            a.dedup();
            b.sort();
            b.dedup();
            a != b
        };
        let nombre = d.nombre.trim();
        c.nombre = if nombre.is_empty() { "Conjunto sin nombre".into() } else { nombre.into() };
        c.prendas = prendas;
        c.ocasion = d.ocasion.trim().to_owned();
        c.etiquetas = limpiar_etiquetas(&d.etiquetas);
        let render = (cambian && !c.render.is_empty()).then(|| std::mem::take(&mut c.render));
        self.marcar_cambio();
        render
    }

    /// Borra el conjunto y sus días planificados; devuelve la ruta del render.
    pub fn borrar_conjunto(&mut self, id: &str) -> Option<String> {
        let i = self.estado.conjuntos.iter().position(|c| c.id == id)?;
        let c = self.estado.conjuntos.remove(i);
        self.estado.planificacion.retain(|d| d.conjunto.as_deref() != Some(id));
        self.marcar_cambio();
        (!c.render.is_empty()).then_some(c.render)
    }

    /// Pone (o quita, con una ruta vacía) el render; devuelve el anterior.
    pub fn poner_render(&mut self, id: &str, ruta: &str) -> Option<String> {
        let c = self.estado.conjuntos.iter_mut().find(|c| c.id == id)?;
        let anterior = std::mem::replace(&mut c.render, ruta.to_owned());
        self.marcar_cambio();
        (!anterior.is_empty() && anterior != ruta).then_some(anterior)
    }

    /// `recordWardrobeWear`: suma un uso a cada prenda y lo anota.
    pub fn registrar_uso(&mut self, conjunto: &str) {
        let Some(c) = self.estado.conjuntos.iter().find(|c| c.id == conjunto).cloned() else { return };
        let ahora = self.ahora();
        let ids = self.ids_existentes(&c.prendas);
        let registro = json!({
            "id": nuevo_id("wardrobe-wear"),
            "date": FechaHora::local(ahora).texto(),
            "itemIds": ids,
            "outfitId": c.id,
            "label": c.nombre.trim(),
        });
        let lista = self.estado.extra.entry("wardrobeWearLogs").or_insert_with(|| Value::Array(Vec::new()));
        if let Some(lista) = lista.as_array_mut() {
            lista.push(registro);
        }
        for id in &ids {
            self.con_prenda(id, |p| {
                p.usos += 1;
                p.ultimo_uso = Some(FechaHora::local(ahora));
            });
        }
        self.marcar_cambio();
    }

    /// `setWardrobePlan` con un conjunto: sustituye lo de ese día.
    pub fn planificar(&mut self, dia: NaiveDate, conjunto: &str, clima: Clima) {
        let Some(c) = self.estado.conjuntos.iter().find(|c| c.id == conjunto).cloned() else { return };
        self.estado.planificacion.retain(|d| d.fecha.componentes().date() != dia);
        self.estado.planificacion.push(DiaPlanificado {
            id: nuevo_id("wardrobe-plan"),
            fecha: FechaHora::local(dia.and_time(chrono::NaiveTime::MIN)),
            prendas: c.prendas,
            conjunto: Some(c.id),
            clima,
            ocasion: c.ocasion.trim().to_owned(),
            extra: Extra::new(),
        });
        self.marcar_cambio();
    }

    /// `createWardrobePackingList`: de hoy a dentro de tres días.
    pub fn crear_maleta(&mut self, nombre: &str) -> String {
        let ahora = self.ahora();
        self.crear_maleta_entre(nombre, ahora, ahora + Duration::days(3))
    }

    /// `createWardrobePackingList` con fechas (la de un viaje).
    pub fn crear_maleta_entre(&mut self, nombre: &str, inicio: NaiveDateTime, fin: NaiveDateTime) -> String {
        let id = nuevo_id("wardrobe-packing");
        let nombre = nombre.trim();
        self.estado.maletas.push(Maleta {
            id: id.clone(),
            nombre: if nombre.is_empty() { "Nuevo viaje".into() } else { nombre.into() },
            inicio: FechaHora::local(inicio),
            fin: FechaHora::local(fin),
            prendas: Vec::new(),
            descartadas: Vec::new(),
            extra: Extra::new(),
        });
        self.marcar_cambio();
        id
    }

    /// `duplicateWardrobePackingList`: las marcas de preparada se reinician.
    pub fn duplicar_maleta(&mut self, id: &str, nombre: &str, (inicio, fin): (NaiveDateTime, NaiveDateTime), con_descartadas: bool) -> Option<String> {
        let original = self.maleta(id)?.clone();
        if fin < inicio {
            return None;
        }
        let nuevo = nuevo_id("wardrobe-packing");
        let nombre = nombre.trim();
        self.estado.maletas.push(Maleta {
            id: nuevo.clone(),
            nombre: if nombre.is_empty() { format!("{} · otro viaje", original.nombre) } else { nombre.into() },
            inicio: FechaHora::local(inicio),
            fin: FechaHora::local(fin),
            prendas: original.prendas.into_iter().map(|e| EnMaleta { preparada: false, ..e }).collect(),
            descartadas: if con_descartadas { original.descartadas } else { Vec::new() },
            extra: Extra::new(),
        });
        self.marcar_cambio();
        Some(nuevo)
    }

    pub fn anadir_a_maleta(&mut self, maleta: &str, prenda: &str) {
        if self.prenda(prenda).is_none() {
            return;
        }
        self.con_maleta(maleta, |m| {
            if m.incluye(prenda) {
                return false;
            }
            m.prendas.push(EnMaleta { prenda: prenda.to_owned(), cantidad: 1, preparada: false, extra: Extra::new() });
            m.descartadas.retain(|p| p != prenda);
            true
        });
    }

    pub fn quitar_de_maleta(&mut self, maleta: &str, prenda: &str) {
        self.con_maleta(maleta, |m| {
            let antes = m.prendas.len();
            m.prendas.retain(|e| e.prenda != prenda);
            m.prendas.len() != antes
        });
    }

    pub fn descartar_de_maleta(&mut self, maleta: &str, prenda: &str) {
        if self.prenda(prenda).is_none() {
            return;
        }
        self.con_maleta(maleta, |m| {
            if m.descartadas.iter().any(|p| p == prenda) {
                return false;
            }
            m.prendas.retain(|e| e.prenda != prenda);
            m.descartadas.push(prenda.to_owned());
            true
        });
    }

    pub fn recuperar_en_maleta(&mut self, maleta: &str, prenda: &str) {
        self.con_maleta(maleta, |m| {
            let antes = m.descartadas.len();
            m.descartadas.retain(|p| p != prenda);
            m.descartadas.len() != antes
        });
    }

    pub fn alternar_preparada(&mut self, maleta: &str, prenda: &str) {
        self.con_maleta(maleta, |m| {
            for e in m.prendas.iter_mut().filter(|e| e.prenda == prenda) {
                e.preparada = !e.preparada;
            }
            true
        });
    }

    /// `addWardrobeOutfitToPackingList`: cuántas prendas nuevas entraron.
    pub fn anadir_conjunto_a_maleta(&mut self, maleta: &str, conjunto: &str) -> usize {
        let Some(c) = self.estado.conjuntos.iter().find(|c| c.id == conjunto) else { return 0 };
        let Some(m) = self.maleta(maleta) else { return 0 };
        let mut nuevas: Vec<String> = Vec::new();
        for id in &c.prendas {
            let activa = self.prenda(id).is_some_and(|p| !p.archivada);
            if activa && !m.incluye(id) && !nuevas.contains(id) {
                nuevas.push(id.clone());
            }
        }
        if nuevas.is_empty() {
            return 0;
        }
        let total = nuevas.len();
        self.con_maleta(maleta, |m| {
            m.descartadas.retain(|p| !nuevas.contains(p));
            m.prendas.extend(nuevas.into_iter().map(|prenda| EnMaleta { prenda, cantidad: 1, preparada: false, extra: Extra::new() }));
            true
        });
        total
    }
}

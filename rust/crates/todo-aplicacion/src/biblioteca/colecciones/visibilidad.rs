//! Lo que se guarda de Colecciones en `visibilitySettings`: obras quitadas,
//! apartados plegados y órdenes propios (`hiddenCollectionWorks`) y los
//! cambios hechos a las obras del catálogo (`collectionWorkEdits`).

use serde_json::{Map, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;

use super::{clave_portada, Coleccion};
use crate::Espacio;

const OCULTAS: &str = "hiddenCollectionWorks";
const EDICIONES: &str = "collectionWorkEdits";

/// Portada elegida para la tarjeta de una saga.
pub enum PortadaElegida {
    /// La de una de sus obras, por su clave.
    Obra(String),
    /// Una imagen ya copiada a las portadas.
    Imagen(String),
    /// Ninguna: el mosaico de las primeras obras.
    Primeras,
}

impl Espacio {
    /// Entradas de `hiddenCollectionWorks`.
    pub fn colecciones_ocultas(&self) -> Vec<&str> {
        self.estado.visibilidad.get(OCULTAS).and_then(Value::as_array).map_or(Vec::new(), |l| l.iter().filter_map(Value::as_str).collect())
    }

    pub fn coleccion_oculta(&self, clave: &str) -> bool {
        self.colecciones_ocultas().contains(&clave)
    }

    fn poner_ocultas(&mut self, lista: Vec<String>) {
        let v = self.visibilidad_mut();
        v.insert(OCULTAS.into(), Value::Array(lista.into_iter().map(Value::String).collect()));
        self.marcar_cambio();
    }

    /// `setCollectionWorkHidden`: quita una obra (o pliega un apartado) o la
    /// recupera.
    pub fn poner_coleccion_oculta(&mut self, clave: &str, oculta: bool) {
        let mut lista: Vec<String> = Vec::new();
        for entrada in self.colecciones_ocultas() {
            if !lista.iter().any(|e| e == entrada) {
                lista.push(entrada.to_owned());
            }
        }
        let esta = lista.iter().position(|e| e == clave);
        match (oculta, esta) {
            (true, None) => lista.push(clave.to_owned()),
            (false, Some(i)) => {
                lista.remove(i);
            }
            _ => {}
        }
        self.poner_ocultas(lista);
    }

    /// Lista guardada como «clave=a|b|c» (`_ordenGuardadoEn`).
    pub fn orden_coleccion(&self, clave: &str) -> Option<Vec<String>> {
        let prefijo = format!("{clave}=");
        self.colecciones_ocultas().into_iter().find_map(|e| e.strip_prefix(&prefijo).map(|resto| resto.split('|').map(str::to_owned).collect()))
    }

    /// `setCollectionGroupOrder`: una lista vacía vuelve al orden original.
    pub fn poner_orden_coleccion(&mut self, clave: &str, ids: &[String]) {
        let prefijo = format!("{clave}=");
        let mut lista: Vec<String> = self.colecciones_ocultas().into_iter().filter(|e| !e.starts_with(&prefijo)).map(str::to_owned).collect();
        if !ids.is_empty() {
            lista.push(format!("{prefijo}{}", ids.join("|")));
        }
        self.poner_ocultas(lista);
    }

    /// Cambios propios de una obra del catálogo (o la portada elegida para
    /// una colección).
    pub fn edicion_coleccion(&self, clave: &str) -> Option<&Map<String, Value>> {
        self.estado.visibilidad.get(EDICIONES)?.get(clave)?.as_object()
    }

    /// `setCollectionWorkEdit`: con `None` vuelve a los datos originales.
    pub fn poner_edicion_coleccion(&mut self, clave: &str, campos: Option<Map<String, Value>>) {
        let v = self.visibilidad_mut();
        let ediciones = v.entry(EDICIONES).or_insert_with(|| Value::Object(Map::new()));
        if !ediciones.is_object() {
            *ediciones = Value::Object(Map::new());
        }
        if let Some(mapa) = ediciones.as_object_mut() {
            match campos {
                Some(c) => {
                    mapa.insert(clave.to_owned(), Value::Object(c));
                }
                None => {
                    mapa.remove(clave);
                }
            }
        }
        self.marcar_cambio();
    }

    /// `onCatalogSave`: guarda la obra editada sin id, estado ni fechas.
    pub fn guardar_edicion_coleccion(&mut self, clave: &str, obra: &ElementoBiblioteca) {
        let mut campos = match serde_json::to_value(obra) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        };
        for quitar in ["id", "status", "completedDate", "yearGroup", "createdAt", "updatedAt"] {
            campos.remove(quitar);
        }
        self.poner_edicion_coleccion(clave, Some(campos));
    }

    /// Portada elegida a mano: `None` si no hay; si la hay, la clave de su
    /// obra (o `None` si es una imagen propia).
    pub fn portada_elegida(&self, c: &Coleccion) -> Option<Option<String>> {
        let seleccion = self.edicion_coleccion(&clave_portada(c))?;
        if seleccion.get("firstWorks").and_then(Value::as_bool) == Some(true) {
            return None;
        }
        Some(seleccion.get("workKey").and_then(Value::as_str).map(str::to_owned))
    }

    pub fn poner_portada_coleccion(&mut self, c: &Coleccion, elegida: PortadaElegida) {
        let valor = |clave: &str, v: String| Some(Map::from_iter([(clave.to_owned(), Value::String(v))]));
        let campos = match elegida {
            PortadaElegida::Obra(k) => valor("workKey", k),
            PortadaElegida::Imagen(r) => valor("coverUrl", r),
            PortadaElegida::Primeras if c.portada.is_some() => Some(Map::from_iter([("firstWorks".into(), Value::Bool(true))])),
            PortadaElegida::Primeras => None,
        };
        self.poner_edicion_coleccion(&clave_portada(c), campos);
    }
}

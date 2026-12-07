use std::{cmp::Reverse, collections::BTreeMap};

use chrono::{DateTime, Utc};
use serde_json::{json, Map, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;

use super::{de_todos, Cita};
use crate::biblioteca::colecciones::{mover_a, segun_orden};
use crate::{busqueda, Espacio};

const ORDEN: &str = "libraryQuoteBookOrder";

pub struct OrdenLibros<'a> {
    pub destacado: Option<&'a ElementoBiblioteca>,
    pub abiertos: Vec<&'a ElementoBiblioteca>,
    pub grupos: Vec<GrupoLibros<'a>>,
}

pub struct GrupoLibros<'a> {
    pub clave: String,
    pub titulo: String,
    pub libros: Vec<&'a ElementoBiblioteca>,
}

fn grupo(libro: &ElementoBiblioteca) -> (String, String) {
    let saga = libro.saga.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let autor = libro.ficha.author.as_deref().map(str::trim).filter(|a| !a.is_empty());
    if let Some(saga) = saga {
        return (format!("saga:{}", busqueda::normalizar(saga)), saga.to_owned());
    }
    if let Some(autor) = autor {
        return (format!("autor:{}", busqueda::normalizar(autor)), autor.to_owned());
    }
    ("otros".into(), "Sin saga ni autor".into())
}

pub fn orden_libros<'a>(espacio: &Espacio, citas: &[(&'a ElementoBiblioteca, Cita)]) -> OrdenLibros<'a> {
    let mut libros: Vec<_> = citas.chunk_by(|a, b| a.0.id == b.0.id).map(|citas| (citas[0].0, citas.iter().filter_map(|(_, cita)| cita.fecha).max())).collect();
    libros.sort_by_key(|(_, fecha)| Reverse(*fecha));
    let destacado = libros.first().and_then(|(e, fecha)| fecha.map(|_| *e));
    let mut abiertos = Vec::new();
    let mut agrupados: BTreeMap<String, (GrupoLibros<'a>, Option<DateTime<Utc>>)> = BTreeMap::new();
    for (libro, cita) in libros {
        let destacado = destacado.is_some_and(|e| e.id == libro.id);
        if libro.estado != EstadoBiblioteca::Completado {
            if !destacado {
                abiertos.push(libro);
            }
            continue;
        }
        let (clave, titulo) = grupo(libro);
        let (grupo, reciente) = agrupados.entry(clave.clone()).or_insert_with(|| (GrupoLibros { clave, titulo, libros: Vec::new() }, None));
        grupo.libros.push(libro);
        if !destacado {
            let finalizacion = libro.completado.as_ref().map(|f| f.instante());
            *reciente = (*reciente).max(cita.max(finalizacion));
        }
    }
    let mut agrupados: Vec<_> = agrupados.into_values().collect();
    agrupados.sort_by_key(|(_, reciente)| Reverse(*reciente));
    let grupos = agrupados
        .into_iter()
        .map(|(mut grupo, _)| {
            let guardado = espacio
                .estado
                .visibilidad
                .get(ORDEN)
                .and_then(|v| v.get(&grupo.clave))
                .and_then(Value::as_array)
                .map(|ids| ids.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>());
            grupo.libros = segun_orden(grupo.libros, guardado.as_deref(), |libro| libro.id.clone());
            grupo
        })
        .collect();
    OrdenLibros { destacado, abiertos, grupos }
}

impl Espacio {
    pub fn mover_libro_citas(&mut self, clave: &str, origen: &str, destino: &str) -> bool {
        let citas = de_todos(&self.estado.biblioteca);
        let orden = orden_libros(self, &citas);
        let destacado = orden.destacado.map(|e| &e.id);
        let Some(grupo) = orden.grupos.into_iter().find(|g| g.clave == clave) else { return false };
        let sitio_destacado = grupo.libros.iter().position(|libro| destacado == Some(&libro.id));
        let mut ids: Vec<_> = grupo.libros.into_iter().filter(|libro| destacado != Some(&libro.id)).map(|libro| libro.id.clone()).collect();
        let Some(posicion) = ids.iter().position(|id| id == destino) else { return false };
        if origen == destino || !ids.iter().any(|id| id == origen) {
            return false;
        }
        mover_a(&mut ids, &origen.to_owned(), posicion);
        if let Some((sitio, id)) = sitio_destacado.zip(destacado) {
            ids.insert(sitio, id.clone());
        }
        let guardado = self.visibilidad_mut().entry(ORDEN).or_insert_with(|| Value::Object(Map::new()));
        if !guardado.is_object() {
            *guardado = Value::Object(Map::new());
        }
        if let Some(grupos) = guardado.as_object_mut() {
            grupos.insert(clave.to_owned(), json!(ids));
        }
        self.marcar_cambio();
        true
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn espacio() -> Espacio {
        let libro = |id, titulo, estado, saga: Option<&str>, autor, cita, completado| {
            json!({
                "id": id, "title": titulo, "type": "book", "status": estado,
                "collectionName": saga, "author": autor, "completedDate": completado,
                "reading": {"quotes": [{"id": id, "text": "Cita", "created_at": cita}]}
            })
        };
        Espacio::new(
            serde_json::from_value(json!({"libraryItems": [
                libro("c1", "Carl 1", "completed", Some("Carl"), "Matt", "2026-10-04", Some("2026-10-12")),
                libro("c2", "Carl 2", "completed", Some("Carl"), "Matt", "2026-10-07", Some("2026-10-09")),
                libro("c3", "Carl 3", "completed", Some("Carl"), "Matt", "2026-12-03", Some("2026-12-03")),
                libro("h", "Horus", "inProgress", Some("Herejía"), "Dan", "2026-12-02", None),
                libro("a1", "Otro libro", "completed", None, "Mary", "2026-08-03", Some("2026-11-25")),
            ]}))
            .unwrap(),
        )
    }

    #[test]
    fn la_ultima_cita_destaca_un_libro_y_los_grupos_se_ordenan_por_sus_otros_miembros() {
        let espacio = espacio();
        let citas = super::super::de_todos(&espacio.estado.biblioteca);
        let orden = orden_libros(&espacio, &citas);
        assert_eq!(orden.destacado.map(|e| e.id.as_str()), Some("c3"));
        assert_eq!(orden.abiertos[0].id, "h");
        assert_eq!(orden.grupos.iter().map(|g| g.titulo.as_str()).collect::<Vec<_>>(), ["Mary", "Carl"]);
    }

    #[test]
    fn el_arrastre_se_guarda_en_su_grupo_y_el_destacado_no_se_mueve() {
        let mut espacio = espacio();
        let orden_carl = |espacio: &Espacio| {
            let citas = super::super::de_todos(&espacio.estado.biblioteca);
            let orden = orden_libros(espacio, &citas);
            let carl = orden.grupos.iter().find(|g| g.titulo == "Carl").unwrap();
            carl.libros.iter().map(|e| e.id.clone()).collect::<Vec<_>>()
        };
        assert_eq!(orden_carl(&espacio), ["c3", "c2", "c1"]);
        assert!(!espacio.mover_libro_citas("saga:carl", "c3", "c1"));
        assert!(!espacio.mover_libro_citas("saga:carl", "c1", "a1"));
        assert!(espacio.mover_libro_citas("saga:carl", "c2", "c1"));
        let guardado = serde_json::to_value(&espacio.estado).unwrap();
        let espacio = Espacio::new(serde_json::from_value(guardado).unwrap());
        assert_eq!(orden_carl(&espacio), ["c3", "c1", "c2"]);
    }
}

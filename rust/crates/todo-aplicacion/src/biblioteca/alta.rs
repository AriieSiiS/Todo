//! Añadir y editar obras y propósitos (`createLibraryItem`,
//! `updateBookReadingPage`, `createLibraryGoal`, `_syncLibraryItemFromGoal`).

use serde_json::{json, Value};
use todo_dominio::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoProposito, TipoBiblioteca};
use todo_dominio::fecha::FechaHora;

use super::cambios::{clave_titulo, obra_de_proposito};
use super::editor::DatosObra;
use super::progreso::{momento_reciente, paginas_libro};
use super::temporadas::desglosar;
use crate::Espacio;

/// Lo que puede salir mal al guardar el editor.
pub const PAGINA_NO_VALIDA: &str = "Indica una página válida y el total de páginas.";

/// `_isSameLibraryEntry` con una obra nueva (que aún no tiene propósito).
fn misma_obra(existente: &ElementoBiblioteca, nueva: &ElementoBiblioteca) -> bool {
    if existente.tipo != nueva.tipo || clave_titulo(&existente.titulo) != clave_titulo(&nueva.titulo) {
        return false;
    }
    let completada = |e: &ElementoBiblioteca| e.estado == EstadoBiblioteca::Completado;
    if completada(existente) || completada(nueva) {
        return completada(existente) && completada(nueva) && existente.anio() == nueva.anio();
    }
    true
}

/// `_mergeLibraryItems(existente, nueva)`: como la nueva no tiene propósito,
/// manda la existente y la nueva rellena lo que falte.
fn mezclar(e: &ElementoBiblioteca, mut n: ElementoBiblioteca, ahora: &FechaHora) -> ElementoBiblioteca {
    let estado = if n.estado == EstadoBiblioteca::Completado {
        EstadoBiblioteca::Completado
    } else if e.estado == EstadoBiblioteca::EnCurso || n.estado == EstadoBiblioteca::EnCurso {
        EstadoBiblioteca::EnCurso
    } else {
        e.estado
    };
    let fecha = match (e.completado.clone(), n.completado.clone()) {
        (Some(a), Some(b)) => Some(if a.dia() <= b.dia() { a } else { b }),
        (a, b) => a.or(b),
    };
    let f = &e.ficha;
    let nf = std::mem::take(&mut n.ficha);
    let mut m = e.clone();
    m.titulo = if e.titulo.trim().is_empty() { n.titulo.clone() } else { e.titulo.clone() };
    m.estado = estado;
    m.poner_completado(fecha.filter(|_| estado == EstadoBiblioteca::Completado));
    if m.estado == EstadoBiblioteca::Completado && m.completado.is_none() {
        m.anio_grupo = e.anio_grupo.or(n.anio_grupo);
    }
    m.portada = e.portada.clone().or(n.portada.take());
    m.enlace = e.enlace.clone().or(n.enlace.take());
    m.valoracion = e.valoracion.or(n.valoracion);
    m.ficha.note = f.note.clone().or(nf.note);
    m.ficha.platform = f.platform.clone().or(nf.platform);
    m.ficha.developer = f.developer.clone().or(nf.developer);
    m.ficha.author = f.author.clone().or(nf.author);
    m.ficha.medio = f.medio.or(nf.medio);
    m.ficha.anio_salida = f.anio_salida.or(nf.anio_salida);
    m.ficha.creador = f.creador.clone().or(nf.creador);
    m.ficha.genre = f.genre.clone().or(nf.genre);
    m.ficha.format = f.format.clone().or(nf.format);
    m.ficha.duration = f.duration.clone().or(nf.duration);
    m.ficha.pages = f.pages.clone().or(nf.pages);
    m.ficha.country = f.country.clone().or(nf.country);
    mezclar_resto(&mut m, e, n, ahora);
    m
}

fn mezclar_resto(m: &mut ElementoBiblioteca, e: &ElementoBiblioteca, n: ElementoBiblioteca, ahora: &FechaHora) {
    m.universo = e.universo.clone().or(n.universo);
    m.saga = e.saga.clone().or(n.saga);
    m.numero_saga = e.numero_saga.or(n.numero_saga);
    m.ver_numero_saga = e.ver_numero_saga || n.ver_numero_saga;
    m.veces = Some(e.veces.unwrap_or(1).max(n.veces.unwrap_or(1)));
    m.temporadas = e.temporadas.or(n.temporadas);
    m.temporada = e.temporada.or(n.temporada);
    m.nueva_temporada = e.nueva_temporada || n.nueva_temporada;
    m.progreso_actual = e.progreso_actual.or(n.progreso_actual);
    m.progreso_total = e.progreso_total.or(n.progreso_total);
    m.progreso_temporada = e.progreso_temporada.or(n.progreso_temporada);
    m.publicacion = e.publicacion.or(n.publicacion);
    m.actividad = if m.estado == e.estado { momento_reciente(e) } else { n.actividad };
    m.actualizado = Some(ahora.clone());
}

impl Espacio {
    /// `createLibraryItem`: si ya hay una ficha de la misma obra (o una
    /// pendiente de un propósito de ese año), se mezclan. Devuelve su id.
    pub fn crear_obra(&mut self, d: &DatosObra) -> String {
        let ahora = FechaHora::local(self.ahora());
        let mut nueva = ElementoBiblioteca { id: crate::tareas::nuevo_id("library"), tipo: d.tipo, veces: Some(1), ..ElementoBiblioteca::default() };
        d.aplicar(&mut nueva);
        if nueva.estado == EstadoBiblioteca::Completado && nueva.completado.is_none() {
            nueva.poner_completado(Some(self.hoy_logico()));
        }
        nueva.actividad = Some(ahora.clone());
        nueva.creado = Some(ahora.clone());
        nueva.actualizado = Some(ahora.clone());
        let principal = nueva.id.clone();
        let mut id = principal.clone();
        for temporada in desglosar(nueva) {
            let es_principal = temporada.id == principal;
            let guardada = self.guardar_alta(temporada, &ahora);
            self.sincronizar_proposito(&guardada);
            if es_principal {
                id = guardada;
            }
        }
        self.marcar_cambio();
        id
    }

    fn guardar_alta(&mut self, nueva: ElementoBiblioteca, ahora: &FechaHora) -> String {
        match self.obra_igual(&nueva) {
            Some(i) => {
                let mezclada = mezclar(&self.estado.biblioteca[i], nueva, ahora);
                let id = mezclada.id.clone();
                self.estado.biblioteca[i] = mezclada;
                id
            }
            None => {
                let id = nueva.id.clone();
                self.estado.biblioteca.push(nueva);
                id
            }
        }
    }

    fn obra_igual(&self, nueva: &ElementoBiblioteca) -> Option<usize> {
        let lista = &self.estado.biblioteca;
        let igual = lista.iter().position(|e| misma_obra(e, nueva));
        if igual.is_some() || nueva.estado != EstadoBiblioteca::Completado {
            return igual;
        }
        let clave = clave_titulo(&nueva.titulo);
        lista.iter().position(|e| {
            let candidata = e.estado != EstadoBiblioteca::Completado && e.tipo == nueva.tipo && clave_titulo(&e.titulo) == clave;
            candidata && self.estado.propositos.iter().any(|g| e.proposito.as_deref() == Some(g.id.as_str()) && g.anio == nueva.anio().map(i64::from))
        })
    }

    /// `_save` al editar: comprueba la página manual, guarda la ficha y,
    /// si la página cambió, la lectura. Devuelve si se acaba de completar.
    pub fn editar_obra(&mut self, id: &str, d: &DatosObra) -> Result<bool, &'static str> {
        let Some(anterior) = self.obra(id).cloned() else { return Ok(false) };
        let antes = DatosObra::de(&anterior);
        let pagina = d.pagina.trim();
        let cambia = d.tipo == TipoBiblioteca::Libro && (pagina != antes.pagina || d.paginas.trim() != antes.paginas);
        let nueva_pagina = if cambia && !pagina.is_empty() {
            let total = paginas_libro(Some(d.paginas.trim()).filter(|p| !p.is_empty()), anterior.lectura(), true);
            let valida = pagina.parse::<i64>().ok().filter(|p| total.is_some_and(|t| (0..=t).contains(p)));
            Some(valida.ok_or(PAGINA_NO_VALIDA)?)
        } else {
            None
        };
        let mut obra = anterior.clone();
        d.aplicar(&mut obra);
        let series = super::temporadas::es_serie(&obra) && obra.temporada.is_none();
        if series {
            for temporada in desglosar(obra) {
                if temporada.id == id {
                    self.actualizar_obra(temporada);
                } else {
                    self.guardar_alta(temporada, &FechaHora::local(self.ahora()));
                }
            }
            return Ok(anterior.estado != EstadoBiblioteca::Completado);
        }
        self.actualizar_obra(obra);
        if let Some(p) = nueva_pagina {
            self.poner_pagina_libro(id, p);
        }
        Ok(anterior.estado != EstadoBiblioteca::Completado)
    }

    /// `updateBookReadingPage`: lectura manual en esa página de la edición.
    pub fn poner_pagina_libro(&mut self, id: &str, pagina: i64) -> bool {
        let Some(mut obra) = self.obra(id).filter(|e| e.tipo == TipoBiblioteca::Libro).cloned() else { return false };
        let Some(total) = paginas_libro(obra.ficha.pages.as_deref(), obra.lectura(), true).filter(|t| (0..=*t).contains(&pagina)) else { return false };
        let antigua = obra.reading.take().unwrap_or(Value::Null);
        let conservar = |clave: &str, vacio: Value| antigua.get(clave).cloned().unwrap_or(vacio);
        obra.reading = Some(json!({
            "progress": pagina as f64 / total as f64,
            "observedAt": chrono::Utc::now().timestamp(),
            "page": pagina.to_string(),
            "totalPages": total,
            "pageUnit": "page",
            "position": "",
            "chapter": "",
            "statistics": conservar("statistics", json!({})),
            "documents": conservar("documents", json!([])),
            "cursors": conservar("cursors", json!({})),
            "quotes": conservar("quotes", json!([])),
            "deletedQuoteIds": conservar("deletedQuoteIds", json!([])),
        }));
        self.actualizar_obra(obra);
        true
    }

    /// `createLibraryGoal`: el propósito y su ficha en Biblioteca.
    pub fn crear_proposito(&mut self, d: &DatosObra, anio: i32) -> String {
        let ahora = FechaHora::local(self.ahora());
        let mut base = ElementoBiblioteca { tipo: d.tipo, ..ElementoBiblioteca::default() };
        d.aplicar(&mut base);
        base.estado = EstadoBiblioteca::Pendiente;
        let mut id = None;
        for temporada in desglosar(base) {
            let g = PropositoBiblioteca {
                id: crate::tareas::nuevo_id("library_goal"),
                tipo: temporada.tipo,
                titulo: temporada.titulo,
                anio: Some(i64::from(anio)),
                portada: temporada.portada,
                ficha: temporada.ficha,
                temporada: temporada.temporada,
                creado: Some(ahora.clone()),
                actualizado: Some(ahora.clone()),
                ..PropositoBiblioteca::default()
            };
            let nueva = g.id.clone();
            id.get_or_insert_with(|| nueva.clone());
            self.estado.propositos.push(g);
            self.sincronizar_obra_de_proposito(&nueva);
            let enlace = self.estado.propositos.iter().find(|g| g.id == nueva).and_then(|g| g.elemento.clone());
            if let Some(item) = enlace.and_then(|id| self.obra_mut(&id)) {
                item.temporadas = temporada.temporadas;
                item.nueva_temporada = temporada.nueva_temporada;
            }
        }
        self.marcar_cambio();
        // `desglosar` siempre da al menos una ficha.
        id.unwrap_or_default()
    }

    /// `_syncLibraryItemFromGoal`: enlaza el propósito con su obra (la ya
    /// enlazada, una igual sin propósito o una nueva) y le copia la ficha.
    fn sincronizar_obra_de_proposito(&mut self, id: &str) {
        let Some(gi) = self.estado.propositos.iter().position(|g| g.id == id) else { return };
        let g = self.estado.propositos[gi].clone();
        let ahora = FechaHora::local(self.ahora());
        let completado = g.estado == EstadoProposito::Completado;
        let mut enlazada = g.elemento.as_deref().and_then(|e| self.estado.biblioteca.iter().position(|o| o.id == e));
        if let Some(i) = enlazada.filter(|i| !completado && self.estado.biblioteca[*i].estado == EstadoBiblioteca::Completado) {
            let historica = &mut self.estado.biblioteca[i];
            historica.proposito = None;
            historica.actualizado = Some(ahora.clone());
            enlazada = None;
        }
        let indice = enlazada.or_else(|| self.obra_para_proposito(&g));
        let obra = match indice {
            Some(i) => self.obra_desde_proposito(&g, &self.estado.biblioteca[i], &ahora),
            None => {
                let mut nueva = obra_de_proposito(&g, None, &ahora);
                if completado {
                    nueva.estado = EstadoBiblioteca::Completado;
                    nueva.poner_completado(Some(self.hoy_logico()));
                }
                nueva
            }
        };
        let g = &mut self.estado.propositos[gi];
        g.estado = if obra.estado == EstadoBiblioteca::Completado { EstadoProposito::Completado } else { EstadoProposito::Pendiente };
        g.elemento = Some(obra.id.clone());
        g.actualizado = Some(ahora);
        match indice {
            Some(i) => self.estado.biblioteca[i] = obra,
            None => self.estado.biblioteca.push(obra),
        }
    }

    /// Obra igual sin propósito: completada ese año, o sin completar.
    fn obra_para_proposito(&self, g: &PropositoBiblioteca) -> Option<usize> {
        let clave = clave_titulo(&g.titulo);
        let completado = g.estado == EstadoProposito::Completado;
        self.estado.biblioteca.iter().position(|e| {
            let igual = e.tipo == g.tipo && clave_titulo(&e.titulo) == clave && e.proposito.is_none();
            igual
                && if completado {
                    e.estado == EstadoBiblioteca::Completado && e.anio().map(i64::from) == g.anio
                } else {
                    e.estado != EstadoBiblioteca::Completado
                }
        })
    }

    /// La obra rehecha con la ficha del propósito (`_libraryItemFromGoal`):
    /// conserva id, nota, fecha y creación.
    fn obra_desde_proposito(&self, g: &PropositoBiblioteca, obra: &ElementoBiblioteca, ahora: &FechaHora) -> ElementoBiblioteca {
        let estado = if g.estado == EstadoProposito::Completado {
            EstadoBiblioteca::Completado
        } else if obra.estado == EstadoBiblioteca::EnCurso {
            EstadoBiblioteca::EnCurso
        } else {
            EstadoBiblioteca::Pendiente
        };
        let mut nueva = obra_de_proposito(g, obra.valoracion, ahora);
        nueva.id.clone_from(&obra.id);
        nueva.estado = estado;
        nueva.poner_completado((estado == EstadoBiblioteca::Completado).then(|| obra.completado.clone().unwrap_or_else(|| self.hoy_logico())));
        nueva.creado.clone_from(&obra.creado);
        nueva.temporadas = obra.temporadas;
        nueva.nueva_temporada = obra.nueva_temporada;
        nueva.progreso_actual = obra.progreso_actual;
        nueva.progreso_total = obra.progreso_total;
        nueva.actividad = if estado == obra.estado { momento_reciente(obra) } else { Some(ahora.clone()) };
        nueva.extra = obra.extra.clone();
        nueva
    }
}

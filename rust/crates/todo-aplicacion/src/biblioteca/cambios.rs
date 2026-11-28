//! Cambios de Biblioteca (`todo_workspace_biblioteca.dart`).

use chrono::NaiveTime;
use todo_dominio::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoProposito};
use todo_dominio::fecha::FechaHora;

use crate::Espacio;

/// Título para emparejar obras y propósitos (`_libraryTitleKey`).
pub fn clave_titulo(titulo: &str) -> String {
    titulo.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "áéíóúüñ".contains(*c)).collect()
}

impl Espacio {
    pub fn obra(&self, id: &str) -> Option<&ElementoBiblioteca> {
        self.estado.biblioteca.iter().find(|e| e.id == id)
    }

    fn obra_mut(&mut self, id: &str) -> Option<&mut ElementoBiblioteca> {
        self.estado.biblioteca.iter_mut().find(|e| e.id == id)
    }

    /// Medianoche del día lógico (`logicalDate()`).
    fn hoy_logico(&self) -> FechaHora {
        FechaHora::local(self.dia_logico().and_time(NaiveTime::MIN))
    }

    /// `updateLibraryItemStatus`: al completar pone la fecha (hoy si no se
    /// da); si no, la quita. Devuelve el estado anterior si cambió.
    pub fn poner_estado_obra(&mut self, id: &str, estado: EstadoBiblioteca, fecha: Option<FechaHora>) -> Option<EstadoBiblioteca> {
        let ahora = FechaHora::local(self.ahora());
        let fecha = (estado == EstadoBiblioteca::Completado).then(|| fecha.unwrap_or_else(|| self.hoy_logico()));
        let obra = self.obra_mut(id).filter(|e| e.estado != estado)?;
        let anterior = obra.estado;
        obra.estado = estado;
        obra.poner_completado(fecha);
        obra.actividad = Some(ahora.clone());
        obra.actualizado = Some(ahora);
        self.sincronizar_proposito(id);
        self.marcar_cambio();
        Some(anterior)
    }

    /// `updateLibraryItem`: guarda la obra tal cual, salvo la fecha de
    /// finalización (hoy si se completó sin fecha) y la actividad, que solo
    /// cambia con el estado o con el progreso de algo en curso.
    pub fn actualizar_obra(&mut self, mut nueva: ElementoBiblioteca) {
        let ahora = FechaHora::local(self.ahora());
        let hoy = self.hoy_logico();
        let Some(anterior) = self.obra(&nueva.id).cloned() else { return };
        let en_curso = nueva.estado == EstadoBiblioteca::EnCurso;
        let actividad = anterior.estado != nueva.estado
            || (en_curso && (anterior.progreso_actual != nueva.progreso_actual || anterior.progreso_temporada != nueva.progreso_temporada));
        let fecha = (nueva.estado == EstadoBiblioteca::Completado).then(|| nueva.completado.clone().unwrap_or(hoy));
        nueva.poner_completado(fecha);
        nueva.actividad = if actividad { Some(ahora.clone()) } else { super::progreso::momento_reciente(&anterior) };
        nueva.actualizado = Some(ahora);
        let id = nueva.id.clone();
        if let Some(obra) = self.obra_mut(&id) {
            *obra = nueva;
        }
        self.sincronizar_proposito(&id);
        self.marcar_cambio();
    }

    /// `marcarUnidadDeProgreso`: un episodio o capítulo más (sin pasar del
    /// total). Devuelve la obra de antes para deshacer, o `None` si no aplica
    /// o ya estaba en el total.
    pub fn marcar_unidad(&mut self, id: &str) -> Option<ElementoBiblioteca> {
        let anterior = self.obra(id).filter(|e| super::progreso::admite_manual(e))?.clone();
        let siguiente = super::progreso::actual_efectivo(&anterior) + 1;
        let limite = anterior.progreso_total.filter(|t| *t > 0).map_or(siguiente, |t| siguiente.min(t));
        if anterior.progreso_actual == Some(limite) {
            return None;
        }
        let mut nueva = anterior.clone();
        nueva.progreso_actual = Some(limite);
        self.actualizar_obra(nueva);
        Some(anterior)
    }

    /// Pone o quita la valoración.
    pub fn poner_valoracion(&mut self, id: &str, valoracion: Option<f64>) {
        if let Some(mut obra) = self.obra(id).cloned() {
            obra.valoracion = valoracion;
            self.actualizar_obra(obra);
        }
    }

    /// `deleteLibraryItem`: si tenía propósito, este vuelve a pendiente con
    /// una obra nueva pendiente hecha de su ficha.
    pub fn borrar_obra(&mut self, id: &str) {
        let Some(pos) = self.estado.biblioteca.iter().position(|e| e.id == id) else { return };
        let borrada = self.estado.biblioteca.remove(pos);
        let ahora = FechaHora::local(self.ahora());
        let proposito = self.estado.propositos.iter_mut().find(|g| borrada.proposito.as_deref() == Some(g.id.as_str()) || g.elemento.as_deref() == Some(id));
        if let Some(g) = proposito {
            let nueva = obra_de_proposito(g, borrada.valoracion, &ahora);
            g.estado = EstadoProposito::Pendiente;
            g.elemento = Some(nueva.id.clone());
            g.actualizado = Some(ahora);
            self.estado.biblioteca.push(nueva);
        }
        self.marcar_cambio();
    }

    /// `deleteLibraryGoal`: la obra se queda, sin propósito.
    pub fn borrar_proposito(&mut self, id: &str) {
        let Some(pos) = self.estado.propositos.iter().position(|g| g.id == id) else { return };
        let borrado = self.estado.propositos.remove(pos);
        let ahora = FechaHora::local(self.ahora());
        let obra = self.estado.biblioteca.iter_mut().find(|e| borrado.elemento.as_deref() == Some(e.id.as_str()) || e.proposito.as_deref() == Some(id));
        if let Some(e) = obra {
            e.proposito = None;
            e.actualizado = Some(ahora);
        }
        self.marcar_cambio();
    }

    /// Propósito de una obra (para borrarlo desde la pestaña Propósitos).
    pub fn proposito_de(&self, obra: &str) -> Option<&PropositoBiblioteca> {
        self.estado.propositos.iter().find(|g| g.elemento.as_deref() == Some(obra))
    }

    /// `_syncLibraryGoalFromItem`: el propósito de la obra copia su ficha.
    fn sincronizar_proposito(&mut self, id: &str) {
        let Some(obra) = self.obra(id).cloned() else { return };
        let completada = obra.estado == EstadoBiblioteca::Completado;
        let clave = clave_titulo(&obra.titulo);
        let ahora = FechaHora::local(self.ahora());
        let encontrado = self.estado.propositos.iter_mut().find(|g| {
            obra.proposito.as_deref() == Some(g.id.as_str())
                || (g.elemento.is_none() && g.tipo == obra.tipo && clave_titulo(&g.titulo) == clave && (!completada || g.anio == obra.anio().map(i64::from)))
        });
        let Some(g) = encontrado else { return };
        g.tipo = obra.tipo;
        g.titulo.clone_from(&obra.titulo);
        g.estado = if completada { EstadoProposito::Completado } else { EstadoProposito::Pendiente };
        g.elemento = Some(obra.id.clone());
        g.portada.clone_from(&obra.portada);
        g.ficha = obra.ficha.clone();
        g.actualizado = Some(ahora.clone());
        let proposito = g.id.clone();
        if let Some(o) = self.obra_mut(id).filter(|o| o.proposito.as_deref() != Some(proposito.as_str())) {
            o.proposito = Some(proposito);
            o.actualizado = Some(ahora);
        }
    }
}

/// `_libraryItemFromGoal`: obra pendiente con la ficha del propósito.
fn obra_de_proposito(g: &PropositoBiblioteca, valoracion: Option<f64>, ahora: &FechaHora) -> ElementoBiblioteca {
    let mut ficha = g.ficha.clone();
    ficha.note = ficha.note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
    ElementoBiblioteca {
        id: crate::tareas::nuevo_id("library"),
        tipo: g.tipo,
        titulo: g.titulo.trim().to_owned(),
        estado: EstadoBiblioteca::Pendiente,
        completado: None,
        anio_grupo: None,
        portada: g.portada.clone(),
        enlace: None,
        valoracion,
        ficha,
        universo: None,
        saga: None,
        numero_saga: None,
        ver_numero_saga: false,
        veces: None,
        temporadas: None,
        nueva_temporada: false,
        progreso_actual: None,
        progreso_total: None,
        progreso_temporada: None,
        publicacion: None,
        proposito: Some(g.id.clone()),
        reading: None,
        tomos_leidos: Vec::new(),
        tomo_actual: None,
        claves_catalogo: Vec::new(),
        actividad: Some(ahora.clone()),
        creado: Some(ahora.clone()),
        actualizado: Some(ahora.clone()),
        extra: Default::default(),
    }
}

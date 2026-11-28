//! Cambios de Biblioteca (`todo_workspace_biblioteca.dart`).

use chrono::NaiveTime;
use todo_dominio::biblioteca::ElementoBiblioteca;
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

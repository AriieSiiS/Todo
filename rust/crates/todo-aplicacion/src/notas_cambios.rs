//! Cambios de notas rápidas (`todo_workspace_tareas.dart`).

use chrono::{NaiveDate, NaiveTime};
use todo_dominio::enumerados::EstadoNota;
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Nota;

use crate::calendario_cambios::DatosEvento;
use crate::notas::partes;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Lo que se edita de una nota en el diálogo o el panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DatosNota {
    pub contenido: String,
    pub emoji: String,
    pub fijada: bool,
    pub categorias: Vec<String>,
}

impl DatosNota {
    /// Une título y cuerpo como `_save`: sin título queda «Sin título»;
    /// `None` si los dos están vacíos (no se guarda).
    pub fn contenido_de(titulo: &str, cuerpo: &str) -> Option<String> {
        let (titulo, cuerpo) = (titulo.trim(), cuerpo.trim());
        if titulo.is_empty() && cuerpo.is_empty() {
            return None;
        }
        let titulo = if titulo.is_empty() { "Sin título" } else { titulo };
        Some(if cuerpo.is_empty() { titulo.to_owned() } else { format!("{titulo}\n{cuerpo}") })
    }
}

impl Espacio {
    fn nota_mut(&mut self, id: &str) -> Option<&mut Nota> {
        self.estado.notas.iter_mut().find(|n| n.id == id)
    }

    fn ahora_fecha(&self) -> FechaHora {
        FechaHora::local(self.ahora())
    }

    /// `createNote`: la nota nueva va la primera.
    pub fn crear_nota(&mut self, datos: &DatosNota) -> String {
        let ahora = self.ahora_fecha();
        let nota = Nota {
            id: nuevo_id("note"),
            contenido: datos.contenido.trim().to_owned(),
            creada: ahora.clone(),
            estado: EstadoNota::Bandeja,
            programada: None,
            emoji: Some(datos.emoji.clone()),
            color: None,
            fijada: datos.fijada,
            actualizada: Some(ahora),
            categorias: datos.categorias.clone(),
            extra: Default::default(),
        };
        let id = nota.id.clone();
        self.estado.notas.insert(0, nota);
        self.marcar_cambio();
        id
    }

    /// `updateNote` con emoji, fijada y categorías (el color se conserva).
    pub fn editar_nota(&mut self, id: &str, datos: &DatosNota) {
        let ahora = self.ahora_fecha();
        if let Some(nota) = self.nota_mut(id) {
            nota.contenido = datos.contenido.trim().to_owned();
            nota.emoji = Some(datos.emoji.clone());
            nota.fijada = datos.fijada;
            nota.categorias = datos.categorias.clone();
            nota.actualizada = Some(ahora);
            self.marcar_cambio();
        }
    }

    /// `_updateNoteBody`: cambia el cuerpo y deja el título.
    pub fn cambiar_cuerpo_nota(&mut self, id: &str, cuerpo: &str) {
        let ahora = self.ahora_fecha();
        let Some(nota) = self.nota_mut(id) else { return };
        let (titulo, _) = partes(&nota.contenido);
        let cuerpo = cuerpo.trim();
        let contenido = if cuerpo.is_empty() { titulo } else { format!("{titulo}\n{cuerpo}") };
        if contenido == nota.contenido {
            return;
        }
        nota.contenido = contenido;
        nota.actualizada = Some(ahora);
        self.marcar_cambio();
    }

    /// `_editNoteCategories`.
    pub fn cambiar_categorias_nota(&mut self, id: &str, categorias: Vec<String>) {
        let ahora = self.ahora_fecha();
        if let Some(nota) = self.nota_mut(id) {
            nota.categorias = categorias;
            nota.actualizada = Some(ahora);
            self.marcar_cambio();
        }
    }

    /// `toggleNotePinned`.
    pub fn alternar_nota_fijada(&mut self, id: &str) {
        let ahora = self.ahora_fecha();
        if let Some(nota) = self.nota_mut(id) {
            nota.fijada = !nota.fijada;
            nota.actualizada = Some(ahora);
            self.marcar_cambio();
        }
    }

    /// `reorderNotes`: las notas de `ids` ocupan sus mismos huecos en el
    /// orden nuevo; las demás no se mueven.
    pub fn reordenar_notas(&mut self, ids: &[String]) {
        let mut vistos = std::collections::HashSet::new();
        let ids: Vec<&String> = ids.iter().filter(|id| self.estado.notas.iter().any(|n| &n.id == *id) && vistos.insert(*id)).collect();
        let mut siguiente = ids.iter();
        let ordenadas: Vec<Nota> = self
            .estado
            .notas
            .iter()
            .map(|n| match vistos.contains(&n.id) {
                true => siguiente.next().and_then(|id| self.estado.notas.iter().find(|m| &m.id == *id)).cloned().unwrap_or_else(|| n.clone()),
                false => n.clone(),
            })
            .collect();
        if ordenadas.iter().map(|n| &n.id).eq(self.estado.notas.iter().map(|n| &n.id)) {
            return;
        }
        self.estado.notas = ordenadas;
        self.marcar_cambio();
    }

    /// `archiveNote`.
    pub fn archivar_nota(&mut self, id: &str) {
        self.poner_estado_nota(id, EstadoNota::Archivada);
    }

    /// `restoreNote`.
    pub fn restaurar_nota(&mut self, id: &str) {
        self.poner_estado_nota(id, EstadoNota::Bandeja);
    }

    fn poner_estado_nota(&mut self, id: &str, estado: EstadoNota) {
        if let Some(nota) = self.nota_mut(id) {
            nota.estado = estado;
            self.marcar_cambio();
        }
    }

    /// `deleteNote`.
    pub fn borrar_nota(&mut self, id: &str) {
        let antes = self.estado.notas.len();
        self.estado.notas.retain(|n| n.id != id);
        if self.estado.notas.len() != antes {
            self.marcar_cambio();
        }
    }

    /// `convertNoteToCalendarEvent` el día elegido a las 10:00, una hora.
    pub fn evento_de_nota(&mut self, id: &str, dia: NaiveDate) -> Option<String> {
        let (titulo, cuerpo) = titulo_y_descripcion(&self.nota(id)?.contenido);
        let inicio = dia.and_time(NaiveTime::from_hms_opt(10, 0, 0).unwrap_or(NaiveTime::MIN));
        let datos = DatosEvento { titulo, inicio, fin: inicio + chrono::Duration::hours(1), descripcion: cuerpo };
        Some(self.crear_evento(&datos))
    }
}

/// `_noteTitle` y `_noteDescription`: primera línea y el resto (sin cortar
/// el título, al revés que `partes`).
fn titulo_y_descripcion(contenido: &str) -> (String, String) {
    let lineas: Vec<&str> = contenido.split('\n').map(str::trim).filter(|l| !l.is_empty()).collect();
    match lineas.split_first() {
        Some((primera, resto)) => ((*primera).to_owned(), resto.join("\n")),
        None => ("Nota".to_owned(), String::new()),
    }
}

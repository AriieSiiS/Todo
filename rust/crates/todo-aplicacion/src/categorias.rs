//! Categorías (`categories_page.dart` y los comandos de categoría de
//! `todo_workspace_tareas.dart`).

use todo_dominio::enumerados::{EstadoTarea, TipoRecurrencia};
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Categoria;
use todo_dominio::tarea::Tarea;
use todo_dominio::Extra;

use crate::formato;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Cifras de la tarjeta de una categoría.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cifras {
    pub activas: usize,
    pub rutinas: usize,
    pub completadas: usize,
}

/// Lo que se edita de una categoría.
#[derive(Clone, Debug, PartialEq)]
pub struct DatosCategoria {
    pub nombre: String,
    pub descripcion: String,
    pub color: u32,
    pub icono: u32,
}

/// Rutina viva: activa o en pausa (no las archivadas sin más).
pub fn es_rutina(tarea: &Tarea) -> bool {
    (tarea.estado == EstadoTarea::Activa || tarea.rutina_pausada) && tarea.recurrencia.es_recurrente()
}

impl Espacio {
    /// `tasksByCategory`: sin archivadas (salvo rutinas en pausa), en orden manual.
    pub fn tareas_de_categoria(&self, id: &str) -> Vec<&Tarea> {
        let mut lista: Vec<&Tarea> = self
            .estado
            .tareas
            .iter()
            .filter(|t| t.categorias.iter().any(|c| c == id))
            .filter(|t| t.estado != EstadoTarea::Archivada || t.rutina_pausada)
            .collect();
        lista.sort_by(|a, b| a.orden_manual.total_cmp(&b.orden_manual));
        lista
    }

    pub fn cifras_de_categoria(&self, id: &str) -> Cifras {
        let raiz: Vec<&Tarea> = self.tareas_de_categoria(id).into_iter().filter(|t| !t.es_subtarea()).collect();
        Cifras {
            activas: raiz.iter().filter(|t| t.estado == EstadoTarea::Activa).count(),
            rutinas: raiz.iter().filter(|t| es_rutina(t)).count(),
            completadas: raiz.iter().filter(|t| t.estado == EstadoTarea::Completada).count(),
        }
    }

    pub fn crear_categoria(&mut self, datos: DatosCategoria) -> String {
        let id = nuevo_id("category");
        self.estado.categorias.push(Categoria {
            id: id.clone(),
            nombre: datos.nombre.trim().to_owned(),
            descripcion: datos.descripcion.trim().to_owned(),
            color: datos.color,
            icono: datos.icono,
            activa: true,
            extra: Extra::new(),
        });
        self.marcar_cambio();
        id
    }

    pub fn actualizar_categoria(&mut self, id: &str, datos: DatosCategoria) {
        let Some(c) = self.estado.categorias.iter_mut().find(|c| c.id == id) else {
            return;
        };
        c.nombre = datos.nombre;
        c.descripcion = datos.descripcion;
        c.color = datos.color;
        c.icono = datos.icono;
        self.marcar_cambio();
    }

    /// `reorderCategories`: las categorías dadas ocupan sus huecos en el orden nuevo.
    pub fn ordenar_categorias(&mut self, ids: &[String]) {
        let mut vistos = std::collections::HashSet::new();
        let ids: Vec<&String> = ids.iter().filter(|id| self.estado.categoria(id).is_some() && vistos.insert(*id)).collect();
        let mut siguiente = ids.iter();
        let ordenadas: Vec<Categoria> = self
            .estado
            .categorias
            .iter()
            .map(|c| match vistos.contains(&c.id) {
                true => siguiente.next().and_then(|id| self.estado.categoria(id)).cloned().unwrap_or_else(|| c.clone()),
                false => c.clone(),
            })
            .collect();
        if ordenadas.iter().map(|c| &c.id).eq(self.estado.categorias.iter().map(|c| &c.id)) {
            return;
        }
        self.estado.categorias = ordenadas;
        self.marcar_cambio();
    }

    /// «Pausar categoría» / «Activar categoría».
    pub fn alternar_categoria(&mut self, id: &str) {
        let Some(c) = self.estado.categorias.iter_mut().find(|c| c.id == id) else {
            return;
        };
        c.activa = !c.activa;
        self.marcar_cambio();
    }

    /// Borra la categoría y la quita de tareas, proyectos y notas.
    pub fn borrar_categoria(&mut self, id: &str) {
        let Some(i) = self.estado.categorias.iter().position(|c| c.id == id) else {
            return;
        };
        self.estado.categorias.remove(i);
        for tarea in &mut self.estado.tareas {
            tarea.categorias.retain(|c| c != id);
        }
        for proyecto in &mut self.estado.proyectos {
            proyecto.categorias.retain(|c| c != id);
        }
        let ahora = FechaHora::local(self.ahora());
        for nota in &mut self.estado.notas {
            if nota.categorias.iter().any(|c| c == id) {
                nota.categorias.retain(|c| c != id);
                nota.actualizada = Some(ahora.clone());
            }
        }
        self.marcar_cambio();
    }
}

/// Descripción de reserva por nombre (`_categoryDescription`).
pub fn descripcion_por_nombre(nombre: &str) -> &'static str {
    match nombre.to_lowercase().as_str() {
        "baño" => "Limpieza, orden y cuidado del baño.",
        "cocina" => "Preparación de alimentos, limpieza y organización.",
        "salón" => "Limpieza, orden y mantenimiento general.",
        "comedor" => "Orden, limpieza y decoración del comedor.",
        "patio" => "Jardín, exteriores y mantenimiento.",
        "recibidor" => "Entrada de la casa, orden y primeras impresiones.",
        "gimnasio" => "Entrenamiento, equipo y recuperación.",
        "autocuidado" => "Rutinas personales, bienestar y descanso.",
        "compras" => "Lista de compras, seguimiento y planificación.",
        "calendario" => "Citas, eventos y compromisos.",
        "otros" => "Tareas varias que no encajan en otras categorías.",
        _ => "Área estable para organizar tareas y rutinas.",
    }
}

/// `_categoryRecurrenceLabel`.
pub fn etiqueta_recurrencia(tarea: &Tarea) -> String {
    let n = tarea.recurrencia.intervalo;
    match tarea.recurrencia.tipo {
        TipoRecurrencia::Diaria => "Diaria".into(),
        TipoRecurrencia::CadaXDias => format!("Cada {n} días"),
        TipoRecurrencia::Semanal => "Semanal".into(),
        TipoRecurrencia::Mensual if n == 1 => "Mensual".into(),
        TipoRecurrencia::Mensual => format!("Cada {n} meses"),
        TipoRecurrencia::Anual => "Anual".into(),
        TipoRecurrencia::Ninguna => "Tarea única".into(),
    }
}

/// Segunda línea de una rutina en el detalle: «En pausa · Semanal · Jue 26».
pub fn linea_rutina(tarea: &Tarea) -> String {
    let pausa = if tarea.rutina_pausada { "En pausa · " } else { "" };
    let regla = etiqueta_recurrencia(tarea);
    match &tarea.programada {
        Some(f) => format!("{pausa}{regla} · {}", formato::etiqueta_dia(f.en_local().date())),
        None => format!("{pausa}{regla}"),
    }
}

//! Lo que pinta la pantalla, copiado del espacio para no tenerlo prestado
//! mientras se construyen los elementos.

use todo_aplicacion::completadas::{etiqueta_hora, fecha_de_hoy, rango_semana, OBJETIVO_SEMANAL};
use todo_aplicacion::hoy::Completada;
use todo_aplicacion::Espacio;

/// Una tarea completada tal como se lista (`_CompletedTaskRow`).
pub struct Fila {
    pub id: String,
    pub titulo: String,
    /// Nombre y color de la primera categoría, si existe.
    pub categoria: Option<(String, u32)>,
    pub proyecto: Option<String>,
    pub hora: String,
}

pub struct Vista {
    /// Todas, de la más reciente a la más antigua (diálogo de recuperar).
    pub todas: Vec<Fila>,
    /// Índices en `todas` de Hoy, Esta semana y Más antiguas.
    pub secciones: [Vec<usize>; 3],
    pub subtitulos: [String; 3],
    pub en_semana: usize,
    pub en_objetivo: usize,
    pub progreso: f32,
    pub racha: usize,
    pub actividad: [usize; 7],
    pub dia_productivo: &'static str,
    /// Nombre, color y cuántas («Sin categoría» si no hay).
    pub destacada: Option<(String, u32, usize)>,
}

fn fila(espacio: &Espacio, c: &Completada<'_>, hoy: chrono::NaiveDate) -> Fila {
    let categoria = c.tarea.categorias.first().and_then(|id| espacio.estado.categoria(id)).map(|cat| (cat.nombre.clone(), cat.color));
    let proyecto = c.tarea.proyectos.first().and_then(|id| espacio.estado.proyectos.iter().find(|p| &p.id == id)).map(|p| p.nombre.clone());
    Fila { id: c.id.clone(), titulo: c.tarea.titulo.clone(), categoria, proyecto, hora: etiqueta_hora(c, hoy) }
}

pub fn vista(espacio: &Espacio) -> Vista {
    let r = espacio.resumen_completadas();
    Vista {
        todas: r.todas.iter().map(|c| fila(espacio, c, r.hoy)).collect(),
        secciones: r.secciones.clone(),
        subtitulos: [fecha_de_hoy(r.hoy), rango_semana(r.inicio_semana, r.hoy), String::new()],
        en_semana: r.en_semana,
        en_objetivo: r.en_semana.min(OBJETIVO_SEMANAL),
        progreso: r.progreso(),
        racha: r.racha,
        actividad: r.actividad,
        dia_productivo: r.dia_productivo(),
        destacada: r.destacada.map(|(c, n)| (c.nombre.clone(), c.color, n)),
    }
}

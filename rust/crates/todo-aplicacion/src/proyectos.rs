//! Proyectos (`projects_page.dart` y los comandos de proyecto de
//! `todo_workspace_tareas.dart`).

use chrono::{Duration, NaiveDate};
use todo_dominio::enumerados::{EstadoProyecto, EstadoTarea, PrioridadTarea};
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Proyecto;
use todo_dominio::tarea::Tarea;
use todo_dominio::Extra;

use crate::edicion_tarea::aviso_json;
use crate::formato;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Cifras de un proyecto (fila del tablero y vista completa).
#[derive(Clone, Debug, PartialEq)]
pub struct CifrasProyecto {
    pub total: usize,
    pub abiertas: usize,
    pub hechas: usize,
    /// La tarea activa con fecha más cercana.
    pub limite: Option<FechaHora>,
}

impl CifrasProyecto {
    pub fn progreso(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.hechas as f32 / self.total as f32
        }
    }

    /// «40%».
    pub fn porcentaje(&self) -> String {
        format!("{}%", (self.progreso() * 100.0).round() as i64)
    }
}

/// Recuento del panel «Resumen de proyectos».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Resumen {
    pub activos: usize,
    pub en_pausa: usize,
    pub finalizados: usize,
    pub proximos: usize,
}

/// Lo que se edita de un proyecto.
#[derive(Clone, Debug, PartialEq)]
pub struct DatosProyecto {
    pub nombre: String,
    pub descripcion: String,
    pub color: u32,
    pub icono: u32,
    pub categorias: Vec<String>,
    pub estado: EstadoProyecto,
}

/// Una «tarea inicial» del editor: título y día límite.
#[derive(Clone, Debug, PartialEq)]
pub struct TareaInicial {
    pub titulo: String,
    pub dia: NaiveDate,
}

/// Lo que el editor pone a cada tarea inicial.
#[derive(Clone, Debug, PartialEq)]
pub struct AjustesIniciales {
    pub notas: String,
    pub prioridad: PrioridadTarea,
    pub minutos_aviso: i64,
}

pub const ESTADOS: [EstadoProyecto; 4] =
    [EstadoProyecto::Activo, EstadoProyecto::Pausado, EstadoProyecto::Completado, EstadoProyecto::Cancelado];

/// `_projectStatusLabel`.
pub fn etiqueta_estado(estado: EstadoProyecto) -> &'static str {
    match estado {
        EstadoProyecto::Activo => "Activo",
        EstadoProyecto::Pausado => "En pausa",
        EstadoProyecto::Completado => "Finalizado",
        EstadoProyecto::Cancelado => "Cancelado",
    }
}

/// `_projectStatusColor`.
pub fn color_estado(estado: EstadoProyecto) -> u32 {
    match estado {
        EstadoProyecto::Activo => 0xFF70_835D,
        EstadoProyecto::Pausado => 0xFFF0_AA2B,
        EstadoProyecto::Completado => 0xFF7D_7A73,
        EstadoProyecto::Cancelado => 0xFFE0_6B58,
    }
}

/// Orden por fecha con las que no tienen al final (`DateTime(9999)`).
fn por_fecha(tareas: &mut [&Tarea]) {
    tareas.sort_by_key(|t| t.programada.as_ref().map_or(i64::MAX, |f| f.instante().timestamp_micros()));
}

/// `_friendlyTaskDay`: «Hoy», «Mañana» o «Jue 3 dic» respecto a `hoy`.
/// (Flutter repetía el día, «Jue 3 3 dic»: aquí sale una vez.)
pub fn dia_amable(fecha: &FechaHora, hoy: NaiveDate) -> String {
    let dia = fecha.dia();
    match (dia - hoy).num_days() {
        0 => "Hoy".to_owned(),
        1 => "Mañana".to_owned(),
        _ => formato::fecha_corta(dia),
    }
}

/// `_completedActivityTime` con la fecha de hoy de referencia.
pub fn actividad_completada(tarea: &Tarea, hoy: NaiveDate) -> String {
    let Some(referencia) = tarea.completada_en.as_ref().or(tarea.programada.as_ref()) else {
        return "Completada · Sin hora registrada".to_owned();
    };
    let dia = referencia.dia();
    let cuando = if dia == hoy {
        "hoy"
    } else if dia == hoy - Duration::days(1) {
        "ayer"
    } else {
        "esta semana"
    };
    match &tarea.completada_en {
        None => format!("Completada {cuando} · Sin hora registrada"),
        Some(c) => format!("Completada {cuando} a las {}", formato::hora(c.componentes())),
    }
}

impl Espacio {
    pub fn proyecto(&self, id: &str) -> Option<&Proyecto> {
        self.estado.proyectos.iter().find(|p| p.id == id)
    }

    /// `_projectTasks`: las tareas principales del proyecto, por fecha.
    pub fn tareas_de_proyecto(&self, id: &str) -> Vec<&Tarea> {
        let mut lista: Vec<&Tarea> =
            self.estado.tareas.iter().filter(|t| t.proyectos.iter().any(|p| p == id) && !t.es_subtarea()).collect();
        por_fecha(&mut lista);
        lista
    }

    pub fn cifras_de_proyecto(&self, id: &str) -> CifrasProyecto {
        let tareas = self.tareas_de_proyecto(id);
        let limite = tareas
            .iter()
            .filter(|t| t.estado == EstadoTarea::Activa)
            .filter_map(|t| t.programada.as_ref())
            .min_by_key(|f| f.instante())
            .cloned();
        CifrasProyecto {
            total: tareas.len(),
            abiertas: tareas.iter().filter(|t| t.estado == EstadoTarea::Activa).count(),
            hechas: tareas.iter().filter(|t| t.estado == EstadoTarea::Completada).count(),
            limite,
        }
    }

    pub fn resumen_proyectos(&self) -> Resumen {
        let proyectos = &self.estado.proyectos;
        let cuenta = |e: EstadoProyecto| proyectos.iter().filter(|p| p.estado == e).count();
        let tope = FechaHora::local((self.dia_logico() + Duration::days(7)).and_hms_opt(0, 0, 0).unwrap_or_default()).instante();
        let proximos = proyectos
            .iter()
            .filter(|p| {
                self.estado
                    .tareas
                    .iter()
                    .filter(|t| t.proyectos.contains(&p.id) && t.estado == EstadoTarea::Activa)
                    .filter_map(|t| t.programada.as_ref())
                    .map(FechaHora::instante)
                    .min()
                    .is_some_and(|primera| primera < tope)
            })
            .count();
        Resumen {
            activos: cuenta(EstadoProyecto::Activo),
            en_pausa: cuenta(EstadoProyecto::Pausado),
            finalizados: cuenta(EstadoProyecto::Completado),
            proximos,
        }
    }

    /// `_ReferenceProjectMilestonesPanel`: tareas activas con proyecto, por fecha.
    pub fn hitos(&self) -> Vec<&Tarea> {
        let mut lista: Vec<&Tarea> =
            self.estado.tareas.iter().filter(|t| !t.proyectos.is_empty() && t.estado == EstadoTarea::Activa).collect();
        por_fecha(&mut lista);
        lista
    }

    pub fn crear_proyecto(&mut self, datos: DatosProyecto) -> String {
        let id = nuevo_id("project");
        self.estado.proyectos.push(Proyecto {
            id: id.clone(),
            nombre: datos.nombre.trim().to_owned(),
            descripcion: datos.descripcion.trim().to_owned(),
            color: datos.color,
            icono: datos.icono,
            estado: datos.estado,
            categorias: datos.categorias,
            extra: Extra::new(),
        });
        self.marcar_cambio();
        id
    }

    pub fn actualizar_proyecto(&mut self, id: &str, datos: DatosProyecto) {
        let Some(p) = self.estado.proyectos.iter_mut().find(|p| p.id == id) else { return };
        p.nombre = datos.nombre.trim().to_owned();
        p.descripcion = datos.descripcion.trim().to_owned();
        p.estado = datos.estado;
        p.color = datos.color;
        p.icono = datos.icono;
        p.categorias = datos.categorias;
        self.marcar_cambio();
    }

    /// Las tareas iniciales de un proyecto nuevo (`_saveProject`): a las
    /// 10:00 de su día, con las categorías, la prioridad, las notas y el
    /// aviso del editor. Las de título vacío no se crean.
    pub fn crear_tareas_iniciales(&mut self, proyecto: &str, tareas: &[TareaInicial], categorias: &[String], ajustes: &AjustesIniciales) {
        let notas = ajustes.notas.trim();
        for inicial in tareas.iter().filter(|t| !t.titulo.trim().is_empty()) {
            let orden = self.siguiente_orden(None);
            let mut tarea = Tarea::nueva(nuevo_id("task"), &inicial.titulo, orden);
            tarea.descripcion = (!notas.is_empty()).then(|| notas.to_owned());
            tarea.categorias = categorias.to_vec();
            tarea.proyectos = vec![proyecto.to_owned()];
            tarea.programada = inicial.dia.and_hms_opt(10, 0, 0).map(FechaHora::local);
            tarea.prioridad = ajustes.prioridad;
            tarea.avisos = vec![aviso_json(ajustes.minutos_aviso, false)];
            self.estado.tareas.push(tarea);
        }
        self.marcar_cambio();
    }

    pub fn poner_estado_proyecto(&mut self, id: &str, estado: EstadoProyecto) {
        let Some(p) = self.estado.proyectos.iter_mut().find(|p| p.id == id) else { return };
        p.estado = estado;
        self.marcar_cambio();
    }

    /// `completeProject`: lo finaliza y da por hechas sus tareas activas
    /// (también las subtareas), sin más lógica de completar.
    pub fn completar_proyecto(&mut self, id: &str) {
        let ahora = FechaHora::local(self.ahora());
        let Some(p) = self.estado.proyectos.iter_mut().find(|p| p.id == id) else { return };
        p.estado = EstadoProyecto::Completado;
        for t in self.estado.tareas.iter_mut().filter(|t| t.proyectos.iter().any(|p| p == id) && t.estado == EstadoTarea::Activa) {
            t.estado = EstadoTarea::Completada;
            t.completada_en = Some(ahora.clone());
        }
        self.marcar_cambio();
    }
}

#[cfg(test)]
mod pruebas {
    use chrono::NaiveDate;
    use todo_dominio::enumerados::{EstadoProyecto, PrioridadTarea};
    use todo_dominio::Estado;

    use super::*;

    fn espacio() -> Espacio {
        let estado: Estado = serde_json::from_str("{}").unwrap();
        let ahora = NaiveDate::from_ymd_opt(2026, 11, 26).and_then(|d| d.and_hms_opt(12, 0, 0)).unwrap();
        Espacio::con_reloj(estado, ahora)
    }

    fn datos(estado: EstadoProyecto) -> DatosProyecto {
        DatosProyecto { nombre: " Viaje ".into(), descripcion: "".into(), color: 1, icono: 2, categorias: vec!["c".into()], estado }
    }

    #[test]
    fn crea_el_proyecto_con_sus_tareas_iniciales() {
        let mut e = espacio();
        let id = e.crear_proyecto(datos(EstadoProyecto::Pausado));
        let dia = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let tareas = [TareaInicial { titulo: "Billetes".into(), dia }, TareaInicial { titulo: "  ".into(), dia }];
        let ajustes = AjustesIniciales { notas: " ojo ".into(), prioridad: PrioridadTarea::Alta, minutos_aviso: 60 };
        e.crear_tareas_iniciales(&id, &tareas, &["c".to_owned()], &ajustes);
        let p = e.proyecto(&id).unwrap();
        assert_eq!((p.nombre.as_str(), p.estado), ("Viaje", EstadoProyecto::Pausado));
        assert_eq!(e.estado.tareas.len(), 1);
        let t = &e.estado.tareas[0];
        assert_eq!(t.programada.as_ref().unwrap().texto(), "2026-12-03T10:00:00.000");
        assert_eq!((t.descripcion.as_deref(), t.prioridad), (Some("ojo"), PrioridadTarea::Alta));
        assert_eq!(t.proyectos, vec![id.clone()]);
        assert_eq!(t.avisos[0]["minutesBefore"], 60);
        assert_eq!(e.cifras_de_proyecto(&id).porcentaje(), "0%");
    }

    #[test]
    fn completar_cierra_tambien_las_subtareas() {
        let mut e = espacio();
        let id = e.crear_proyecto(datos(EstadoProyecto::Activo));
        let dia = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let ajustes = AjustesIniciales { notas: String::new(), prioridad: PrioridadTarea::Media, minutos_aviso: 1440 };
        e.crear_tareas_iniciales(&id, &[TareaInicial { titulo: "Una".into(), dia }], &[], &ajustes);
        assert_eq!(e.resumen_proyectos().proximos, 1);
        e.completar_proyecto(&id);
        assert_eq!(e.proyecto(&id).unwrap().estado, EstadoProyecto::Completado);
        assert_eq!(e.cifras_de_proyecto(&id).porcentaje(), "100%");
        assert_eq!(e.resumen_proyectos().finalizados, 1);
    }

    #[test]
    fn dias_amables() {
        let hoy = NaiveDate::from_ymd_opt(2026, 11, 26).unwrap();
        let fecha = |d: u32| FechaHora::local(NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(10, 0, 0).unwrap());
        assert_eq!(dia_amable(&fecha(3), hoy), "Jue 3 dic");
        let manana = FechaHora::local(hoy.succ_opt().unwrap().and_hms_opt(0, 0, 0).unwrap());
        assert_eq!(dia_amable(&manana, hoy), "Mañana");
    }
}

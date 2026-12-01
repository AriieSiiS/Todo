//! Tareas de cuidado de las plantas (`_syncPlantCareTasks`): cada rutina
//! mantiene una tarea en la categoría «Plantas», archivada si la rutina
//! está parada o la planta archivada. Y los textos de las rutinas.

use todo_dominio::enumerados::{EstadoTarea, OrigenTarea, SeguridadGatos, TipoCuidado, TipoRecurrencia};
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Categoria;
use todo_dominio::plantas::{Planta, RutinaPlanta};
use todo_dominio::tarea::{ReglaRecurrencia, Tarea};
use todo_dominio::Extra;

use crate::tareas::nuevo_id;
use crate::Espacio;

/// `Icons.local_florist_rounded`.
const ICONO_PLANTAS: u32 = 0xF86C;

impl Espacio {
    /// `_ensurePlantsCategory`: la categoría «Plantas» (la crea si falta).
    fn categoria_plantas(&mut self) -> String {
        if let Some(c) = self.estado.categorias.iter().find(|c| c.nombre.trim().to_lowercase() == "plantas") {
            return c.id.clone();
        }
        self.estado.categorias.push(Categoria {
            id: "category-plants".into(),
            nombre: "Plantas".into(),
            descripcion: "Cuidados y mantenimiento de las plantas.".into(),
            color: 0xFF4F_7A4A,
            icono: ICONO_PLANTAS,
            activa: true,
            extra: Extra::new(),
        });
        "category-plants".into()
    }

    pub(crate) fn sincronizar_cuidados(&mut self, id: &str) {
        let Some(planta) = self.planta(id).cloned() else { return };
        let categoria = self.categoria_plantas();
        for rutina in &planta.rutinas {
            let existente =
                self.estado.tareas.iter().position(|t| t.planta_origen.as_deref() == Some(id) && t.rutina_planta_origen.as_deref() == Some(&rutina.id));
            match existente {
                Some(n) => actualizar(&mut self.estado.tareas[n], &planta, rutina, &categoria),
                None => {
                    let mut tarea = Tarea::nueva(nuevo_id("task"), "", self.siguiente_orden(None));
                    tarea.origen = OrigenTarea::Planta;
                    tarea.planta_origen = Some(planta.id.clone());
                    tarea.rutina_planta_origen = Some(rutina.id.clone());
                    tarea.programada = Some(FechaHora::local(rutina.primera.dia().and_time(chrono::NaiveTime::MIN)));
                    actualizar(&mut tarea, &planta, rutina, &categoria);
                    self.estado.tareas.push(tarea);
                }
            }
        }
        for t in self.estado.tareas.iter_mut() {
            let sigue = t.rutina_planta_origen.as_ref().is_some_and(|r| planta.rutinas.iter().any(|x| &x.id == r));
            if t.planta_origen.as_deref() == Some(id) && !sigue {
                (t.estado, t.rutina_pausada) = (EstadoTarea::Archivada, false);
            }
        }
    }
}

/// Título, descripción, categoría, fecha (conservando la hora), estado y
/// recurrencia de la tarea de una rutina.
fn actualizar(t: &mut Tarea, planta: &Planta, rutina: &RutinaPlanta, categoria: &str) {
    let titulo = rutina.titulo.trim();
    t.titulo = if rutina.titulo.to_lowercase().contains(&planta.nombre.to_lowercase()) { titulo.into() } else { format!("{titulo} · {}", planta.nombre) };
    let instrucciones = rutina.instrucciones.trim();
    t.descripcion = (!instrucciones.is_empty()).then(|| instrucciones.to_owned());
    t.categorias = vec![categoria.to_owned()];
    let hora = t.programada.as_ref().map_or(chrono::NaiveTime::MIN, |f| f.componentes().time());
    t.programada = Some(FechaHora::local(rutina.primera.dia().and_time(hora)));
    let activa = rutina.activa && !planta.archivada;
    let sigue_pausada = activa && t.rutina_pausada && rutina.recurrencia.es_recurrente();
    t.estado = if activa && !sigue_pausada { EstadoTarea::Activa } else { EstadoTarea::Archivada };
    t.rutina_pausada = sigue_pausada;
    t.recurrencia = rutina.recurrencia.clone();
    t.origen = OrigenTarea::Planta;
}

/// `_plantSafetyLabel`.
pub fn etiqueta_seguridad(s: SeguridadGatos) -> &'static str {
    match s {
        SeguridadGatos::NoToxica => "No tóxica",
        SeguridadGatos::Precaucion => "Precaución",
        SeguridadGatos::Toxica => "Tóxica",
        SeguridadGatos::SinVerificar => "Sin verificar",
    }
}

/// `_plantCareTypeLabel`.
pub fn etiqueta_cuidado(t: TipoCuidado) -> &'static str {
    match t {
        TipoCuidado::Riego => "Riego",
        TipoCuidado::Abonado => "Abonado",
        TipoCuidado::Revision => "Revisión",
        TipoCuidado::Trasplante => "Trasplante",
        TipoCuidado::Poda => "Poda",
        TipoCuidado::Limpieza => "Limpieza",
        TipoCuidado::Pulverizacion => "Pulverización",
        TipoCuidado::Personalizada => "Personalizada",
    }
}

/// `_plantRecurrenceLabel`: «Cada 7 días · meses 4, 5, 6».
pub fn texto_frecuencia(r: &ReglaRecurrencia) -> String {
    let n = r.intervalo;
    let cada = |uno: &str, varios: &str| if n == 1 { format!("Cada {uno}") } else { format!("Cada {n} {varios}") };
    let base = match r.tipo {
        TipoRecurrencia::Ninguna => "Una vez".to_owned(),
        TipoRecurrencia::Diaria => "Cada día".to_owned(),
        TipoRecurrencia::CadaXDias => format!("Cada {n} días"),
        TipoRecurrencia::Semanal => cada("semana", "semanas"),
        TipoRecurrencia::Mensual => cada("mes", "meses"),
        TipoRecurrencia::Anual => cada("año", "años"),
    };
    if r.meses_activos.is_empty() {
        base
    } else {
        let meses: Vec<String> = r.meses_activos.iter().map(i64::to_string).collect();
        format!("{base} · meses {}", meses.join(", "))
    }
}

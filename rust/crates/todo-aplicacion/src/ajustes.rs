//! Ajustes: regla del día, visibilidad de secciones y pestañas, avisos y
//! cifras de «Estado del sistema» (`settings_page.dart` y `TodoWorkspace`).

use chrono::{Duration, NaiveDate, Timelike};
use serde_json::{json, Map, Value};
use todo_dominio::enumerados::{EstadoBiblioteca, Seccion};
use todo_dominio::fecha::FechaHora;

use crate::Espacio;

const MARCOS_BIBLIOTECA: &str = "libraryFrameColors";

fn clave_marco(estado: EstadoBiblioteca) -> &'static str {
    match estado {
        EstadoBiblioteca::Pendiente => "pending",
        EstadoBiblioteca::EnCurso => "inProgress",
        EstadoBiblioteca::Completado => "completed",
    }
}

/// Secciones que se pueden ocultar (`_seccionesOcultables`).
pub const OCULTABLES: [Seccion; 11] = [
    Seccion::Calendario,
    Seccion::Biblioteca,
    Seccion::Miniaturas,
    Seccion::Ropa,
    Seccion::Hogar,
    Seccion::Recetas,
    Seccion::Plantas,
    Seccion::Gastos,
    Seccion::Diario,
    Seccion::Viajes,
    Seccion::Enfoque,
];

/// Pestañas de cada sección (`AppVisibilitySettings.tabs`), en su orden.
pub const PESTANAS: [(Seccion, &[(&str, &str)]); 6] = [
    (
        Seccion::Ropa,
        &[
            ("wardrobe", "Armario"),
            ("outfits", "Conjuntos"),
            ("planner", "Planificador"),
            ("laundry", "Lavandería"),
            ("packing", "Maletas"),
            ("stats", "Estadísticas"),
        ],
    ),
    (Seccion::Hogar, &[("inventory", "Inventario"), ("shopping", "Compras"), ("twin", "Gemelo 3D"), ("qr", "Códigos QR")]),
    (Seccion::Biblioteca, &[("library", "Biblioteca"), ("goals", "Propósitos"), ("collections", "Colecciones")]),
    (Seccion::Recetas, &[("recipes", "Recetas"), ("menus", "Menús semanales")]),
    (
        Seccion::Gastos,
        &[("monthly", "Vista mensual"), ("annual", "Resumen anual"), ("fixed", "Suscripciones"), ("categories", "Categorías"), ("methods", "Métodos de pago")],
    ),
    (Seccion::Calendario, &[("month", "Mes"), ("week", "Semana"), ("agenda", "Agenda")]),
];

/// Avisos de los ajustes de notificaciones (`DeviceNotificationSettings`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aviso {
    Activados,
    ComienzoDelDia,
    CierreDelDia,
}

impl Aviso {
    fn clave(self) -> &'static str {
        match self {
            Aviso::Activados => "notificationsEnabled",
            Aviso::ComienzoDelDia => "dayStartReminderEnabled",
            Aviso::CierreDelDia => "dayEndReminderEnabled",
        }
    }
}

/// Opciones de «Recordatorio predeterminado» (minutos y texto).
pub const RECORDATORIOS: [(i64, &str); 6] =
    [(0, "A la hora exacta"), (5, "5 minutos"), (15, "15 minutos"), (30, "30 minutos"), (60, "1 hora"), (1440, "1 día")];

/// El valor como objeto JSON; si no lo era, lo convierte en uno vacío.
fn objeto(valor: &mut Value) -> &mut Map<String, Value> {
    if !valor.is_object() {
        *valor = Value::Object(Map::new());
    }
    match valor {
        Value::Object(mapa) => mapa,
        _ => unreachable!("se acaba de convertir en objeto"),
    }
}

impl Espacio {
    pub fn color_marco_biblioteca(&self, estado: EstadoBiblioteca) -> u32 {
        let defecto = match estado {
            EstadoBiblioteca::Pendiente => 0xFF76_8DB0,
            EstadoBiblioteca::EnCurso => 0xFFE8_A23B,
            EstadoBiblioteca::Completado => 0xFF5F_7F49,
        };
        let guardado = self.estado.visibilidad.get(MARCOS_BIBLIOTECA).and_then(|v| v.get(clave_marco(estado)));
        guardado.and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok()).unwrap_or(defecto) | 0xFF00_0000
    }

    pub fn poner_color_marco_biblioteca(&mut self, estado: EstadoBiblioteca, color: u32) {
        let marcos = self.visibilidad_mut().entry(MARCOS_BIBLIOTECA).or_insert_with(|| json!({}));
        objeto(marcos).insert(clave_marco(estado).into(), json!(color | 0xFF00_0000));
    }

    // --- Visibilidad --------------------------------------------------

    pub(crate) fn visibilidad_mut(&mut self) -> &mut Map<String, Value> {
        if !self.estado.visibilidad.is_object() {
            self.estado.visibilidad = json!({"hiddenSections": [], "hiddenTabs": {}, "hiddenCollectionWorks": []});
        }
        objeto(&mut self.estado.visibilidad)
    }

    /// `sectionVisible`: Ajustes siempre está visible.
    pub fn seccion_visible(&self, seccion: Seccion) -> bool {
        seccion == Seccion::Ajustes || !self.estado.secciones_ocultas().contains(&seccion)
    }

    /// `setSectionVisible`.
    pub fn poner_seccion_visible(&mut self, seccion: Seccion, visible: bool) {
        if seccion == Seccion::Ajustes {
            return;
        }
        let mut ocultas: Vec<String> = self.estado.secciones_ocultas().iter().map(|s| s.texto().to_owned()).collect();
        ocultas.retain(|s| s != seccion.texto());
        if !visible {
            ocultas.push(seccion.texto().to_owned());
        }
        self.visibilidad_mut().insert("hiddenSections".into(), json!(ocultas));
        if !self.seccion_visible(self.estado.seccion) {
            self.estado.seccion = self.estado.menu_visible().first().copied().unwrap_or(Seccion::Hoy);
        }
        self.marcar_cambio();
    }

    /// Secciones ocultables en el orden del menú (las de la tarjeta «Categorías»).
    pub fn secciones_ocultables(&self) -> Vec<Seccion> {
        self.estado.orden_menu_completo().into_iter().filter(|s| OCULTABLES.contains(s)).collect()
    }

    /// `visibleTabs`: nunca vacía si la sección tiene pestañas.
    pub fn pestanas_visibles(&self, seccion: Seccion) -> Vec<&'static str> {
        let Some((_, todas)) = PESTANAS.iter().find(|(s, _)| *s == seccion) else {
            return Vec::new();
        };
        let ocultas = self.estado.visibilidad.get("hiddenTabs").and_then(|t| t.get(seccion.texto())).and_then(Value::as_array);
        let oculta = |id: &str| ocultas.is_some_and(|l| l.iter().any(|v| v.as_str() == Some(id)));
        let visibles: Vec<&'static str> = todas.iter().map(|(id, _)| *id).filter(|id| !oculta(id)).collect();
        if visibles.is_empty() {
            vec![todas[0].0]
        } else {
            visibles
        }
    }

    /// `setTabVisible`: la última pestaña visible no se puede quitar.
    pub fn poner_pestana_visible(&mut self, seccion: Seccion, pestana: &str, visible: bool) {
        let existe = PESTANAS.iter().any(|(s, l)| *s == seccion && l.iter().any(|(id, _)| *id == pestana));
        let actuales = self.pestanas_visibles(seccion);
        if !existe || (!visible && actuales.len() == 1 && actuales.contains(&pestana)) {
            return;
        }
        let clave = seccion.texto();
        let mapa = objeto(self.visibilidad_mut().entry("hiddenTabs").or_insert_with(|| json!({})));
        let mut ocultas: Vec<String> =
            mapa.get(clave).and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
        ocultas.retain(|id| id != pestana);
        if !visible {
            ocultas.push(pestana.to_owned());
        }
        mapa.insert(clave.into(), json!(ocultas));
        self.marcar_cambio();
    }

    /// `readingClubVisible` (solo se guarda cuando es `false`).
    pub fn club_lectura_visible(&self) -> bool {
        self.estado.visibilidad.get("readingClubVisible").and_then(Value::as_bool) != Some(false)
    }

    pub fn poner_club_lectura_visible(&mut self, visible: bool) {
        if self.club_lectura_visible() == visible {
            return;
        }
        let v = self.visibilidad_mut();
        if visible {
            v.remove("readingClubVisible");
        } else {
            v.insert("readingClubVisible".into(), Value::Bool(false));
        }
        self.marcar_cambio();
    }

    // --- Regla del día ------------------------------------------------

    pub fn poner_fin_del_dia(&mut self, hora: u32) {
        self.estado.ajustes_dia.fin_del_dia = hora;
        self.marcar_cambio();
    }

    pub fn poner_siguiente_dia_visible(&mut self, hora: u32) {
        self.estado.ajustes_dia.siguiente_dia_visible = hora;
        self.marcar_cambio();
    }

    /// `hasManualLogicalDate`: hay un día manual que sigue vigente.
    pub fn tiene_dia_manual(&self) -> bool {
        self.agenda().dia_manual_activo(self.ahora()).is_some()
    }

    fn fijar_dia(&mut self, dia: NaiveDate) {
        let ahora = self.ahora();
        self.estado.dia_manual = Some(FechaHora::local(dia.and_time(chrono::NaiveTime::MIN)));
        self.estado.dia_manual_desde = Some(FechaHora::local(ahora));
        self.marcar_cambio();
    }

    /// `advanceToNextLogicalDay`.
    pub fn dia_siguiente(&mut self) {
        let ahora = self.ahora();
        let agenda = self.agenda();
        let dia = match agenda.dia_manual_activo(ahora) {
            Some(manual) => manual + Duration::days(1),
            None if ahora.hour() < self.estado.ajustes_dia.siguiente_dia_visible => ahora.date(),
            None => agenda.dia_por_regla(ahora) + Duration::days(1),
        };
        self.fijar_dia(dia);
    }

    /// `moveToPreviousLogicalDay`.
    pub fn dia_anterior(&mut self) {
        let dia = self.agenda().dia_logico() - Duration::days(1);
        self.fijar_dia(dia);
    }

    /// `clearManualLogicalDate`.
    pub fn dia_automatico(&mut self) {
        self.estado.dia_manual = None;
        self.estado.dia_manual_desde = None;
        self.marcar_cambio();
    }

    // --- Ropa ---------------------------------------------------------

    pub fn poner_mostrar_usos(&mut self, mostrar: bool) {
        let ajustes = self.estado.extra.entry("wardrobeDisplaySettings".to_owned()).or_insert_with(|| json!({}));
        objeto(ajustes).insert("showUsageCount".into(), Value::Bool(mostrar));
        self.marcar_cambio();
    }

    // --- Notificaciones -----------------------------------------------

    fn avisos(&self) -> Option<&Value> {
        self.estado.extra.get("notificationSettings")
    }

    pub fn aviso_activo(&self, aviso: Aviso) -> bool {
        self.avisos().and_then(|a| a.get(aviso.clave())).and_then(Value::as_bool).unwrap_or(false)
    }

    fn avisos_mut(&mut self) -> &mut Map<String, Value> {
        let avisos = self.estado.extra.entry("notificationSettings".to_owned()).or_insert_with(|| json!({}));
        objeto(avisos)
    }

    pub fn poner_aviso(&mut self, aviso: Aviso, activo: bool) {
        self.avisos_mut().insert(aviso.clave().into(), Value::Bool(activo));
        self.marcar_cambio();
    }

    /// `defaultMinutesBeforeTask`.
    pub fn minutos_recordatorio(&self) -> i64 {
        self.avisos().and_then(|a| a.get("defaultMinutesBeforeTask")).and_then(Value::as_i64).unwrap_or(30)
    }

    pub fn poner_minutos_recordatorio(&mut self, minutos: i64) {
        self.avisos_mut().insert("defaultMinutesBeforeTask".into(), json!(minutos));
        self.marcar_cambio();
    }

    /// `_notificationScheduleLabel`: avisos de tareas y diarios activos.
    pub fn texto_avisos(&self) -> String {
        if !self.aviso_activo(Aviso::Activados) {
            return "Desactivados".into();
        }
        let mut partes = Vec::new();
        match self.avisos_de_tareas_programados() {
            0 => {}
            1 => partes.push("1 aviso de tarea".to_owned()),
            n => partes.push(format!("{n} avisos de tareas")),
        }
        match usize::from(self.aviso_activo(Aviso::ComienzoDelDia)) + usize::from(self.aviso_activo(Aviso::CierreDelDia)) {
            0 => {}
            1 => partes.push("1 aviso diario activo".to_owned()),
            n => partes.push(format!("{n} avisos diarios activos")),
        }
        if partes.is_empty() {
            return "No hay avisos programados".into();
        }
        partes.join(" · ")
    }

    // --- Estado del sistema -------------------------------------------

    /// «Contenido cargado»: los mismos tipos que suma Dart.
    pub fn contenido_cargado(&self) -> usize {
        let e = &self.estado;
        e.tareas.len()
            + e.proyectos.len()
            + e.categorias.len()
            + e.notas.len()
            + e.gastos.len()
            + e.biblioteca.len()
            + e.propositos.len()
            + e.prendas.len()
            + e.hogar.len()
            + e.recetas.len()
            + e.menus.len()
    }

    /// Correo de Google Calendar si la app Flutter está conectada.
    pub fn google_conectado(&self) -> Option<(String, Option<FechaHora>)> {
        let ajustes = self.estado.extra.get("calendarSettings")?;
        if ajustes.get("connected").and_then(Value::as_bool) != Some(true) {
            return None;
        }
        let correo = ajustes.get("connectedEmail").and_then(Value::as_str).unwrap_or_default().to_owned();
        let ultima = ajustes.get("lastSyncAt").and_then(Value::as_str).and_then(FechaHora::leer);
        Some((correo, ultima))
    }
}

#[cfg(test)]
mod pruebas {
    use chrono::NaiveDate;

    use super::*;
    use todo_dominio::Estado;

    fn espacio(json: &str, ahora: &str) -> Espacio {
        let ahora = chrono::NaiveDateTime::parse_from_str(ahora, "%Y-%m-%d %H:%M").unwrap();
        Espacio::con_reloj(serde_json::from_str::<Estado>(json).unwrap(), ahora)
    }

    fn dia(e: &Espacio) -> NaiveDate {
        e.agenda().dia_logico()
    }

    #[test]
    fn dia_siguiente_y_anterior_como_dart() {
        let mut e = espacio(r#"{"daySettings":{"dayEndsAtHour":3,"nextDayVisibleAtHour":10}}"#, "2026-11-27 08:00");
        // Antes de la hora de adelantar, el siguiente es el día del calendario.
        e.dia_siguiente();
        assert_eq!(dia(&e), NaiveDate::from_ymd_opt(2026, 11, 27).unwrap());
        assert!(e.tiene_dia_manual());
        e.dia_siguiente();
        assert_eq!(dia(&e), NaiveDate::from_ymd_opt(2026, 11, 28).unwrap());
        e.dia_anterior();
        e.dia_anterior();
        assert_eq!(dia(&e), NaiveDate::from_ymd_opt(2026, 11, 26).unwrap());
        e.dia_automatico();
        assert!(!e.tiene_dia_manual());
        assert_eq!(e.estado.dia_manual, None);
    }

    #[test]
    fn pestanas_y_secciones() {
        let mut e = espacio("{}", "2026-11-27 12:00");
        e.poner_pestana_visible(Seccion::Calendario, "month", false);
        e.poner_pestana_visible(Seccion::Calendario, "week", false);
        // La última no se quita.
        e.poner_pestana_visible(Seccion::Calendario, "agenda", false);
        assert_eq!(e.pestanas_visibles(Seccion::Calendario), vec!["agenda"]);
        e.poner_pestana_visible(Seccion::Calendario, "week", true);
        assert_eq!(e.pestanas_visibles(Seccion::Calendario), vec!["week", "agenda"]);
        e.poner_seccion_visible(Seccion::Ropa, false);
        assert!(!e.seccion_visible(Seccion::Ropa));
        assert!(!e.menu().contains(&Seccion::Ropa));
        e.poner_seccion_visible(Seccion::Ajustes, false);
        assert!(e.seccion_visible(Seccion::Ajustes));
        e.poner_club_lectura_visible(false);
        assert_eq!(e.estado.visibilidad["readingClubVisible"], Value::Bool(false));
        e.poner_club_lectura_visible(true);
        assert!(e.estado.visibilidad.get("readingClubVisible").is_none());
    }

    #[test]
    fn avisos() {
        let mut e = espacio(r#"{"notificationSettings":{"notificationsEnabled":true,"dayStartReminderEnabled":true}}"#, "2026-11-27 12:00");
        assert_eq!(e.texto_avisos(), "1 aviso diario activo");
        e.poner_aviso(Aviso::CierreDelDia, true);
        assert_eq!(e.texto_avisos(), "2 avisos diarios activos");
        e.poner_minutos_recordatorio(60);
        assert_eq!(e.minutos_recordatorio(), 60);
        e.poner_aviso(Aviso::Activados, false);
        assert_eq!(e.texto_avisos(), "Desactivados");
    }
}

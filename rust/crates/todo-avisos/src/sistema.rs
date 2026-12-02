//! Avisos de Windows (WinRT `ToastNotifier`), con identidad propia de la
//! versión en Rust registrada en el registro del usuario.

use std::path::Path;

use chrono::{Local, NaiveDateTime, TimeZone};
use todo_dominio::avisos::PlanAviso;
use windows::core::{Error, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::DateTime;
use windows::UI::Notifications::{NotificationSetting, ScheduledToastNotification, ToastNotification, ToastNotificationManager, ToastNotifier};

use crate::xml;

const IDENTIDAD: &str = "AlejandroAfonso.Todo.Rust";
/// La de la app Flutter: con los datos reales, sus avisos se retiran para
/// que no lleguen repetidos.
const IDENTIDAD_FLUTTER: &str = "AlejandroAfonso.Todo.App";
const DESACTIVADAS: &str = "Las notificaciones están desactivadas en los ajustes de Windows.";
/// De 1601 (época de Windows) a 1970, en segundos.
const DESDE_1601: i64 = 11_644_473_600;

pub struct Sistema {
    notificador: Result<ToastNotifier, String>,
}

impl Sistema {
    pub fn iniciar(icono: &Path) -> Self {
        iniciar_winrt();
        if let Err(error) = registrar(icono) {
            eprintln!("No se pudo registrar Todo para los avisos: {error}");
        }
        Self { notificador: notificador(IDENTIDAD).map_err(texto) }
    }

    pub fn mostrar(&self, plan: &PlanAviso) -> Result<(), String> {
        let notificador = self.disponible()?;
        let aviso = documento(plan).and_then(|d| ToastNotification::CreateToastNotification(&d)).map_err(texto)?;
        notificador.Show(&aviso).map_err(texto)
    }

    /// Sustituye los avisos programados por los del plan.
    pub fn programar(&self, planes: &[PlanAviso]) -> Result<(), String> {
        let notificador = self.disponible()?;
        vaciar(notificador).map_err(texto)?;
        if let Ok(flutter) = notificador_flutter() {
            let _ = vaciar(&flutter);
        }
        let ahora = Local::now().naive_local();
        // Un aviso que Windows rechace no debe dejar sin programar los demás.
        let fallos: Vec<String> = planes
            .iter()
            .filter(|p| p.cuando > ahora)
            .filter_map(|p| programar_uno(notificador, p).err().map(|e| format!("{} ({}, id {}): {}", p.titulo, p.cuando, p.id, texto(e))))
            .collect();
        if fallos.is_empty() {
            Ok(())
        } else {
            Err(fallos.join("\n"))
        }
    }

    fn disponible(&self) -> Result<&ToastNotifier, String> {
        let notificador = self.notificador.as_ref().map_err(Clone::clone)?;
        // Sin acceso directo en el menú Inicio con esta identidad, Windows
        // no sabe dar el ajuste («No se ha encontrado el elemento») aunque
        // los avisos funcionen: solo se para si están desactivados de verdad.
        match notificador.Setting() {
            Ok(NotificationSetting::Enabled) | Err(_) => Ok(notificador),
            Ok(_) => Err(DESACTIVADAS.into()),
        }
    }
}

/// Da al proceso la misma identidad que los avisos y los accesos directos,
/// para que la ventana se agrupe en su icono anclado de la barra de tareas.
#[allow(unsafe_code)]
pub fn identificar_proceso() {
    // SAFETY: solo pasa una cadena válida que Windows copia.
    let _ = unsafe { windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(IDENTIDAD)) };
}

#[allow(unsafe_code)]
fn iniciar_winrt() {
    // SAFETY: se llama una sola vez, al empezar el hilo de avisos, antes de
    // crear ningún objeto WinRT; el hilo vive hasta que se cierra la app.
    let _ = unsafe { windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED) };
}

/// Nombre e icono con los que Windows enseña los avisos y, en la
/// compilación release (la que usa Ale), el enlace `todo-rust:` que abre la
/// app al pulsar un aviso.
fn registrar(icono: &Path) -> windows_registry::Result<()> {
    if !cfg!(debug_assertions) {
        registrar_enlace()?;
    }
    let clave = windows_registry::CURRENT_USER.create(format!(r"Software\Classes\AppUserModelId\{IDENTIDAD}"))?;
    clave.set_string("DisplayName", "Todo")?;
    let icono = std::fs::canonicalize(icono).unwrap_or_else(|_| icono.to_path_buf());
    let icono = icono.to_string_lossy();
    clave.set_string("IconUri", icono.trim_start_matches(r"\\?\"))
}

fn registrar_enlace() -> windows_registry::Result<()> {
    let Ok(programa) = std::env::current_exe() else { return Ok(()) };
    let clave = windows_registry::CURRENT_USER.create(r"Software\Classes\todo-rust")?;
    clave.set_string("", "URL:Todo")?;
    clave.set_string("URL Protocol", "")?;
    let orden = clave.create(r"shell\open\command")?;
    orden.set_string("", format!("\"{}\" \"%1\"", programa.display()))
}

fn notificador(identidad: &str) -> windows::core::Result<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(identidad))
}

fn notificador_flutter() -> windows::core::Result<ToastNotifier> {
    notificador(IDENTIDAD_FLUTTER)
}

fn documento(plan: &PlanAviso) -> windows::core::Result<XmlDocument> {
    let documento = XmlDocument::new()?;
    documento.LoadXml(&HSTRING::from(xml::toast(plan)))?;
    Ok(documento)
}

fn programar_uno(notificador: &ToastNotifier, plan: &PlanAviso) -> windows::core::Result<()> {
    let aviso = ScheduledToastNotification::CreateScheduledToastNotification(&documento(plan)?, fecha(plan.cuando))?;
    aviso.SetId(&HSTRING::from(plan.id.to_string()))?;
    notificador.AddToSchedule(&aviso)
}

fn vaciar(notificador: &ToastNotifier) -> windows::core::Result<()> {
    for aviso in notificador.GetScheduledToastNotifications()? {
        notificador.RemoveFromSchedule(&aviso)?;
    }
    Ok(())
}

/// Hora local a `DateTime` de WinRT (décimas de microsegundo desde 1601).
fn fecha(cuando: NaiveDateTime) -> DateTime {
    let segundos = Local.from_local_datetime(&cuando).earliest().map_or_else(|| cuando.and_utc().timestamp(), |l| l.timestamp());
    DateTime { UniversalTime: (segundos + DESDE_1601) * 10_000_000 }
}

fn texto(error: Error) -> String {
    error.message()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Programa dos avisos de aquí a un año con la identidad de Rust, los
    /// cuenta y los retira. No enseña nada en pantalla.
    #[test]
    #[ignore = "toca los avisos de Windows del usuario"]
    fn programa_y_retira_en_windows() {
        iniciar_winrt();
        registrar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/branding/todo_logo.png")).unwrap();
        let notificador = notificador(IDENTIDAD).unwrap();
        vaciar(&notificador).unwrap();
        let dentro_de_un_ano = Local::now().naive_local() + chrono::Duration::days(365);
        for (id, importante) in [(1, false), (2, true)] {
            let plan = PlanAviso { id, titulo: "Prueba".into(), cuerpo: "Prueba".into(), cuando: dentro_de_un_ano, tarea: None, importante };
            programar_uno(&notificador, &plan).unwrap();
        }
        assert_eq!(notificador.GetScheduledToastNotifications().unwrap().Size().unwrap(), 2);
        vaciar(&notificador).unwrap();
        assert_eq!(notificador.GetScheduledToastNotifications().unwrap().Size().unwrap(), 0);
        let flutter = notificador_flutter().unwrap().GetScheduledToastNotifications().unwrap().Size().unwrap();
        eprintln!("Avisos programados por la app Flutter: {flutter}");
    }
}

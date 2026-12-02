//! Google Calendar por red (`calendar_service_io.dart` y
//! `calendar_service_rest.dart`): la sesión OAuth guardada en
//! `runtime\calendar_session.json` (la misma que dejaba Flutter), la
//! conexión con el navegador y las llamadas a la API del calendario.
//!
//! Todo bloquea: se llama desde segundo plano, nunca desde la interfaz.

mod api;
mod oauth;
mod sesion;

pub use api::{borrar_evento, subir_evento, subir_tarea, traer, ErrorTraer, TareaGoogle};
pub use oauth::{esperar_conexion, preparar_conexion, Conexion, Escucha};
pub use sesion::{borrar as borrar_sesion, hay_sesion, token};

/// `_calendarErrorText`: la sesión caducada o el cliente no válido piden
/// volver a conectar.
pub fn texto_error(texto: &str) -> String {
    if texto.contains("invalid_grant") || texto.contains("invalid_client") {
        "Google rechazó la sesión. Desconecta y vuelve a conectar Google Calendar.".to_owned()
    } else {
        texto.to_owned()
    }
}

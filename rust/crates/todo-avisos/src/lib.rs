//! Avisos del sistema: programa en Windows los recordatorios que calcula
//! `Espacio::planes_de_aviso` y muestra las pruebas de Ajustes.
//!
//! Todo pasa en un hilo propio («avisos»), porque WinRT necesita iniciarse
//! en el hilo que lo usa y programar decenas de avisos no debe frenar la
//! interfaz. Los cambios seguidos se agrupan: solo se reprograma cuando
//! llevan un rato quietos y el plan ha cambiado.

#[cfg(windows)]
mod sistema;
#[cfg(not(windows))]
#[path = "sin_sistema.rs"]
mod sistema;
mod xml;

pub use sistema::identificar_proceso;

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use todo_dominio::avisos::PlanAviso;

/// Tiempo sin cambios antes de reprogramar.
const ESPERA: Duration = Duration::from_millis(800);

/// Resultado de una prueba: `Err` lleva el texto que se enseña.
pub type Respuesta = Receiver<Result<(), String>>;

enum Orden {
    Programar(Vec<PlanAviso>),
    Mostrar(PlanAviso, Sender<Result<(), String>>),
}

/// Conexión con el hilo de avisos.
pub struct Avisos {
    envio: Sender<Orden>,
}

impl Avisos {
    /// Con `programar` falso (datos de prueba) no toca los avisos
    /// programados en Windows, pero las pruebas sí se muestran.
    pub fn iniciar(programar: bool, icono: PathBuf) -> Self {
        let (envio, recepcion) = channel();
        let hilo = std::thread::Builder::new().name("avisos".into()).spawn(move || {
            let sistema = sistema::Sistema::iniciar(&icono);
            bucle(&sistema, &recepcion, programar);
        });
        if let Err(error) = hilo {
            eprintln!("No se pudo iniciar el hilo de avisos: {error}");
        }
        Self { envio }
    }

    /// Sustituye todos los avisos programados por estos.
    pub fn programar(&self, planes: Vec<PlanAviso>) {
        let _ = self.envio.send(Orden::Programar(planes));
    }

    /// «Enviar prueba».
    pub fn probar(&self) -> Respuesta {
        self.mostrar(xml::prueba())
    }

    /// «Probar alarma importante».
    pub fn probar_alarma(&self) -> Respuesta {
        self.mostrar(xml::prueba_alarma())
    }

    /// Un aviso suelto ahora mismo (p. ej. «Tu Wrapped ya está listo»).
    pub fn avisar(&self, id: u32, titulo: &str, cuerpo: &str) -> Respuesta {
        let cuando = chrono::Local::now().naive_local();
        self.mostrar(PlanAviso { id, titulo: titulo.into(), cuerpo: cuerpo.into(), cuando, tarea: None, importante: false })
    }

    fn mostrar(&self, plan: PlanAviso) -> Respuesta {
        let (respuesta, recepcion) = channel();
        if let Err(error) = self.envio.send(Orden::Mostrar(plan, respuesta)) {
            if let Orden::Mostrar(_, respuesta) = error.0 {
                let _ = respuesta.send(Err("Las notificaciones no están disponibles en este dispositivo.".into()));
            }
        }
        recepcion
    }
}

fn bucle(sistema: &sistema::Sistema, recepcion: &Receiver<Orden>, programar: bool) {
    let mut pendiente: Option<Vec<PlanAviso>> = None;
    let mut programado: Option<Vec<PlanAviso>> = None;
    loop {
        let orden = if pendiente.is_some() { recepcion.recv_timeout(ESPERA) } else { recepcion.recv().map_err(|_| RecvTimeoutError::Disconnected) };
        match orden {
            Ok(Orden::Programar(planes)) => pendiente = Some(planes),
            Ok(Orden::Mostrar(plan, respuesta)) => {
                let _ = respuesta.send(sistema.mostrar(&plan));
            }
            Err(motivo) => {
                if let Some(planes) = pendiente.take().filter(|p| programar && programado.as_ref() != Some(p)) {
                    match sistema.programar(&planes) {
                        Ok(()) => programado = Some(planes),
                        Err(error) => eprintln!("No se pudieron programar los avisos: {error}"),
                    }
                }
                if motivo == RecvTimeoutError::Disconnected {
                    return;
                }
            }
        }
    }
}

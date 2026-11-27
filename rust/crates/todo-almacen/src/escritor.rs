//! Escritor único: un hilo que recibe estados y los guarda en orden.
//!
//! Si llegan varios mientras guarda, solo escribe el último (los anteriores ya
//! están contenidos en él). Cada guardado informa de su resultado para que la
//! interfaz muestre siempre los errores.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;

use todo_dominio::Estado;

/// Resultado visible de un guardado.
#[derive(Clone, Debug, PartialEq)]
pub enum ResultadoGuardado {
    Guardado,
    Error(String),
}

enum Orden {
    Guardar(Box<Estado>),
    Terminar,
}

pub struct Escritor {
    envio: Sender<Orden>,
    hilo: Option<JoinHandle<()>>,
}

impl Escritor {
    /// Arranca el hilo. `avisar` se llama tras cada guardado (desde ese hilo).
    pub fn iniciar(ruta: PathBuf, avisar: impl Fn(ResultadoGuardado) + Send + 'static) -> Self {
        let (envio, recepcion) = channel();
        let hilo = std::thread::Builder::new()
            .name("escritor-todo".into())
            .spawn(move || bucle(ruta, recepcion, avisar))
            .ok();
        Self { envio, hilo }
    }

    /// Pide guardar este estado. No bloquea la interfaz.
    pub fn guardar(&self, estado: Estado) {
        let _ = self.envio.send(Orden::Guardar(Box::new(estado)));
    }
}

impl Drop for Escritor {
    /// Al cerrar se guarda todo lo pendiente antes de salir.
    fn drop(&mut self) {
        let _ = self.envio.send(Orden::Terminar);
        if let Some(hilo) = self.hilo.take() {
            let _ = hilo.join();
        }
    }
}

fn bucle(ruta: PathBuf, recepcion: Receiver<Orden>, avisar: impl Fn(ResultadoGuardado)) {
    while let Ok(orden) = recepcion.recv() {
        let Orden::Guardar(mut estado) = orden else { return };
        let mut terminar = false;
        while let Ok(siguiente) = recepcion.try_recv() {
            match siguiente {
                Orden::Guardar(nuevo) => estado = nuevo,
                Orden::Terminar => terminar = true,
            }
        }
        let resultado = match crate::archivo::escribir(&ruta, &estado) {
            Ok(()) => ResultadoGuardado::Guardado,
            Err(error) => ResultadoGuardado::Error(error.to_string()),
        };
        avisar(resultado);
        if terminar {
            return;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn guarda_el_ultimo_estado_y_avisa() {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join("todo_state.json");
        let avisos = Arc::new(Mutex::new(Vec::new()));
        let copia = avisos.clone();
        {
            let escritor = Escritor::iniciar(ruta.clone(), move |r| copia.lock().unwrap().push(r));
            for oscuro in [false, true, false, true] {
                let mut estado: Estado = serde_json::from_str("{}").unwrap();
                estado.modo_oscuro = oscuro;
                escritor.guardar(estado);
            }
        }
        assert!(crate::archivo::leer(&ruta).unwrap().modo_oscuro);
        assert!(avisos.lock().unwrap().iter().all(|a| *a == ResultadoGuardado::Guardado));
    }
}

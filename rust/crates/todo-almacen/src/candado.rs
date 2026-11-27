//! Candado de escritor compatible con `RuntimeWriterLock` de Dart
//! (`todo_state.json.lock`, bloqueo exclusivo del archivo).

use std::fs::{File, OpenOptions};
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::ErrorAlmacen;

/// Mientras exista, ningún otro proceso de Todo puede escribir el snapshot.
#[derive(Debug)]
pub struct Candado {
    _archivo: File,
}

impl Candado {
    /// Intenta tomar el candado durante `espera` como máximo.
    pub fn tomar(carpeta_runtime: &Path, espera: Duration) -> Result<Self, ErrorAlmacen> {
        std::fs::create_dir_all(carpeta_runtime).map_err(|e| ErrorAlmacen::archivo(carpeta_runtime, e))?;
        let ruta = carpeta_runtime.join("todo_state.json.lock");
        let limite = Instant::now() + espera;
        loop {
            let archivo = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(&ruta)
                .map_err(|e| ErrorAlmacen::archivo(&ruta, e))?;
            if archivo.try_lock().is_ok() {
                return Ok(Self { _archivo: archivo });
            }
            if Instant::now() >= limite {
                return Err(ErrorAlmacen::Ocupado);
            }
            sleep(Duration::from_millis(50));
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_segundo_escritor_no_entra() {
        let carpeta = tempfile::tempdir().unwrap();
        let primero = Candado::tomar(carpeta.path(), Duration::from_millis(10)).unwrap();
        let segundo = Candado::tomar(carpeta.path(), Duration::from_millis(100));
        assert!(matches!(segundo, Err(ErrorAlmacen::Ocupado)));
        drop(primero);
        assert!(Candado::tomar(carpeta.path(), Duration::from_millis(100)).is_ok());
    }
}

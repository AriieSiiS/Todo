//! `TODO_RUST_TIEMPOS=<archivo>` apunta en ese archivo cuánto tarda cada
//! paso del arranque, para medirlo. Sin la variable no hace nada.

use std::io::Write;
use std::sync::OnceLock;
use std::time::Instant;

static INICIO: OnceLock<Instant> = OnceLock::new();

pub fn empezar() {
    INICIO.get_or_init(Instant::now);
}

pub fn marcar(paso: &str) {
    let Some(archivo) = std::env::var_os("TODO_RUST_TIEMPOS") else {
        return;
    };
    let ms = INICIO.get().map_or(0, |inicio| inicio.elapsed().as_millis());
    if let Ok(mut salida) = std::fs::OpenOptions::new().create(true).append(true).open(archivo) {
        let _ = writeln!(salida, "{ms:>6} ms  {paso}");
    }
}

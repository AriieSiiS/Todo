//! Si la app se cierra por un fallo, deja el motivo en
//! `%TEMP%\todo-rust-fallo.txt` (sin consola no se vería en ningún sitio).

use std::backtrace::Backtrace;
use std::io::Write;

pub fn registrar() {
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let ruta = std::env::temp_dir().join("todo-rust-fallo.txt");
        if let Ok(mut archivo) = std::fs::File::create(ruta) {
            let _ = writeln!(archivo, "{info}\n\n{}", Backtrace::force_capture());
        }
        anterior(info);
    }));
}

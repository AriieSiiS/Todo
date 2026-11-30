//! Arranque de Todo en Rust.
//!
//! Trabaja con una copia de los datos (`Documents\Todo-rust`). Si la copia no
//! existe, la crea a partir de los datos de la app Flutter, que nunca toca.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arranque;
mod fallos;

use gpui_kit::{prelude::*, px, size, App, Bounds, TitlebarOptions, WindowBounds, WindowOptions};
use todo_almacen::rutas;
use todo_ui::datos::Datos;
use todo_ui::Raiz;

fn main() {
    fallos::registrar();
    let preparado = arranque::preparar();
    gpui_kit::application().run(move |cx: &mut App| {
        gpui_kit::init(cx);
        todo_ui_kit::campo::registrar_teclas(cx);
        if let Err(error) = todo_ui_kit::fuentes::cargar(cx) {
            eprintln!("No se pudieron cargar las fuentes: {error}");
        }
        let (espacio, ruta) = match preparado {
            Ok(listo) => listo,
            Err(error) => {
                eprintln!("{error}");
                cx.quit();
                return;
            }
        };
        let datos = Datos::crear(espacio, ruta, cx);
        let portadas = [rutas::carpeta_rust("library_covers"), rutas::carpeta_flutter("library_covers"), rutas::recurso("assets/colecciones/portadas")];
        todo_ui_kit::imagen::preparar_medianas(portadas.into());
        let limites = Bounds::centered(None, size(px(1600.0), px(960.0)), cx);
        let opciones = WindowOptions {
            window_bounds: Some(WindowBounds::Maximized(limites)),
            titlebar: Some(TitlebarOptions { title: Some("todo".into()), ..Default::default() }),
            ..Default::default()
        };
        let abierta = cx.open_window(opciones, |_, cx| cx.new(|cx| Raiz::new(datos, cx)));
        if let Err(error) = abierta {
            eprintln!("No se pudo abrir la ventana: {error}");
            cx.quit();
        }
        cx.activate(true);
    });
}

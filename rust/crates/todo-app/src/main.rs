//! Arranque de Todo en Rust.
//!
//! Trabaja con una copia de los datos (`Documents\Todo-rust`). Si la copia no
//! existe, la crea a partir de los datos de la app Flutter, que nunca toca.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arranque;
mod fallos;
mod instancia;

use std::sync::mpsc::Receiver;

use gpui_kit::{prelude::*, px, size, App, Bounds, Entity, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions};
use todo_almacen::rutas;
use todo_ui::datos::Datos;
use todo_ui::Raiz;

fn main() {
    fallos::registrar();
    // Enlace de un aviso pulsado (`todo-rust:tarea/<id>`).
    let enlace = std::env::args().nth(1).filter(|a| a.starts_with("todo-rust:")).unwrap_or_default();
    let Some(enlaces) = instancia::reclamar(&enlace) else {
        return;
    };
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
        let avisos = todo_avisos::Avisos::iniciar(rutas::usa_datos_reales(), rutas::recurso("assets/branding/todo_logo.png"));
        let datos = Datos::crear(espacio, ruta, avisos, cx);
        let portadas = [rutas::carpeta_rust("library_covers"), rutas::carpeta_flutter("library_covers"), rutas::recurso("assets/colecciones/portadas")];
        todo_ui_kit::imagen::preparar_medianas(portadas.into());
        let raiz = datos.clone();
        match cx.open_window(opciones_ventana(cx), |_, cx| cx.new(|cx| Raiz::new(raiz, cx))) {
            Ok(ventana) => escuchar_enlaces(ventana, datos.clone(), enlaces, cx),
            Err(error) => {
                eprintln!("No se pudo abrir la ventana: {error}");
                cx.quit();
            }
        }
        if !enlace.is_empty() {
            datos.update(cx, |d, cx| d.abrir_enlace(&enlace, cx));
        }
        cx.activate(true);
    });
}

/// Maximizada; al restaurarla queda centrada a 1600×960.
fn opciones_ventana(cx: &App) -> WindowOptions {
    let limites = Bounds::centered(None, size(px(1600.0), px(960.0)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Maximized(limites)),
        titlebar: Some(TitlebarOptions { title: Some("todo".into()), ..Default::default() }),
        ..Default::default()
    }
}

/// Lo que piden las siguientes instancias: traer la ventana al frente y,
/// si vienen de un aviso, abrir su tarea.
fn escuchar_enlaces(ventana: WindowHandle<Raiz>, datos: Entity<Datos>, enlaces: Receiver<String>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut enlaces = enlaces;
        loop {
            let (recibido, devuelto) = cx.background_executor().spawn(async move { (enlaces.recv(), enlaces) }).await;
            enlaces = devuelto;
            let Ok(enlace) = recibido else { break };
            let _ = ventana.update(cx, |_, window, _| window.activate_window());
            if !enlace.is_empty() {
                datos.update(cx, |d, cx| d.abrir_enlace(&enlace, cx));
            }
        }
    })
    .detach();
}

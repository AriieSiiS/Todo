//! Arranque de Todo en Rust.
//!
//! Trabaja con los datos de `Documents\Todo` (o con la carpeta de
//! `TODO_RUST_DATOS`, para pruebas). Si una carpeta de pruebas no tiene datos,
//! los copia de los reales.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arranque;
mod fallos;
mod instancia;
mod tiempos;

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use gpui_kit::{prelude::*, px, size, App, Bounds, Entity, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions};
use todo_almacen::puente::Puente;
use todo_almacen::rutas;
use todo_aplicacion::Espacio;
use todo_ui::datos::Datos;
use todo_ui::Raiz;

fn main() {
    tiempos::empezar();
    fallos::registrar();
    let argumentos: Vec<String> = std::env::args().collect();
    match argumentos.get(1).map(String::as_str) {
        Some("--exportar-wrapped") => return exportar_wrapped(&argumentos[2..]),
        Some("--comprobar") => return comprobar(&argumentos[2..]),
        _ => {}
    }
    // Enlace de un aviso pulsado (`todo-rust:tarea/<id>`).
    let enlace = std::env::args().nth(1).filter(|a| a.starts_with("todo-rust:")).unwrap_or_default();
    let Some(enlaces) = instancia::reclamar(&enlace) else {
        return;
    };
    tiempos::marcar("instancia");
    todo_avisos::identificar_proceso();
    // Como Flutter: mientras Todo está abierto, el agente del Kindle no
    // escribe los datos por su cuenta (se los pasa por el puente).
    let _candado = todo_almacen::candado::Candado::tomar(&rutas::carpeta_runtime(), std::time::Duration::from_secs(1)).ok();
    let preparado = arranque::preparar();
    tiempos::marcar("datos leídos");
    gpui_kit::application().run(move |cx: &mut App| abrir(preparado, &enlace, enlaces, cx));
}

/// Carga fuentes, datos y avisos y abre la ventana principal.
fn abrir(preparado: Result<(Espacio, PathBuf), String>, enlace: &str, enlaces: Receiver<String>, cx: &mut App) {
    tiempos::marcar("gpui");
    gpui_kit::init(cx);
    todo_ui_kit::campo::registrar_teclas(cx);
    if let Err(error) = todo_ui_kit::fuentes::cargar(cx) {
        eprintln!("No se pudieron cargar las fuentes: {error}");
    }
    tiempos::marcar("fuentes");
    let (espacio, ruta) = match preparado {
        Ok(listo) => listo,
        Err(error) => {
            eprintln!("{error}");
            cx.quit();
            return;
        }
    };
    let avisos = todo_avisos::Avisos::iniciar(rutas::usa_datos_reales(), rutas::recurso("assets/branding/todo_logo.png"));
    tiempos::marcar("avisos");
    let datos = Datos::crear(espacio, ruta, avisos, cx);
    tiempos::marcar("espacio");
    en_segundo_plano(&datos, cx);
    let raiz = datos.clone();
    tiempos::marcar("abriendo ventana");
    match cx.open_window(opciones_ventana(cx), |_, cx| cx.new(|cx| Raiz::new(raiz, cx))) {
        Ok(ventana) => {
            tiempos::marcar("ventana creada");
            let _ = ventana.update(cx, |_, window, _| window.on_next_frame(|_, _| tiempos::marcar("primer fotograma")));
            escuchar_enlaces(ventana, datos.clone(), enlaces, cx);
        }
        Err(error) => {
            eprintln!("No se pudo abrir la ventana: {error}");
            cx.quit();
        }
    }
    if !enlace.is_empty() {
        datos.update(cx, |d, cx| d.abrir_enlace(enlace, cx));
    }
    cx.activate(true);
}

/// Lo que sigue funcionando con la ventana abierta: el puente local, Google
/// Calendar, los enlaces de Steam y las portadas medianas.
fn en_segundo_plano(datos: &Entity<Datos>, cx: &mut App) {
    escuchar_puente(datos.clone(), cx);
    todo_ui::google::iniciar(datos, cx);
    todo_ui::puente_steam::completar_enlaces(datos, cx);
    let portadas = [rutas::carpeta_rust("library_covers"), rutas::carpeta_flutter("library_covers"), rutas::recurso("assets/colecciones/portadas")];
    todo_ui_kit::imagen::preparar_medianas(portadas.into());
}

/// Maximizada; al restaurarla queda centrada a 1600×960.
fn opciones_ventana(cx: &App) -> WindowOptions {
    let limites = Bounds::centered(None, size(px(1600.0), px(960.0)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Maximized(limites)),
        titlebar: Some(TitlebarOptions { title: Some("Todo".into()), ..Default::default() }),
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

/// Órdenes del Kindle y del MCP mientras Todo está abierto (ver
/// `todo_almacen::puente`). Sin puente, el agente Kindle espera a que se
/// cierre Todo: nunca escribe a la vez que la app.
fn escuchar_puente(datos: Entity<Datos>, cx: &mut App) {
    let (puente, peticiones) = match Puente::iniciar(&rutas::carpeta_runtime()) {
        Ok(abierto) => abierto,
        Err(error) => {
            eprintln!("No se pudo abrir el puente local: {error}");
            return;
        }
    };
    cx.spawn(async move |cx| {
        let _puente = puente;
        let mut peticiones = peticiones;
        loop {
            let (recibida, devuelto) = cx.background_executor().spawn(async move { (peticiones.recv(), peticiones) }).await;
            peticiones = devuelto;
            let Ok(peticion) = recibida else { break };
            datos.update(cx, |d, cx| d.atender_puente(peticion, cx));
        }
    })
    .detach();
}

/// `--comprobar <carpeta> <pasos…>`: la app en una ventana oculta, con
/// clics simulados y capturas (ver `todo_ui::comprobar`).
fn comprobar(argumentos: &[String]) {
    let Some(carpeta) = argumentos.first().map(std::path::PathBuf::from) else {
        eprintln!("Uso: --comprobar <carpeta> <pasos…>");
        return;
    };
    // Los clics pueden cambiar datos: solo con una carpeta de pruebas.
    if std::env::var_os("TODO_RUST_DATOS").is_none() {
        eprintln!("--comprobar necesita TODO_RUST_DATOS con una carpeta de datos de prueba.");
        return;
    }
    let pasos = argumentos[1..].to_vec();
    sin_ventana(move |datos, cx| todo_ui::comprobar::comprobar(datos, carpeta, pasos, cx));
}

/// Arranca GPUI con los datos, sin la ventana principal ni avisos.
fn sin_ventana(seguir: impl FnOnce(Entity<Datos>, &mut App) + 'static) {
    let preparado = arranque::preparar();
    gpui_kit::application().run(move |cx: &mut App| {
        gpui_kit::init(cx);
        todo_ui_kit::campo::registrar_teclas(cx);
        if let Err(error) = todo_ui_kit::fuentes::cargar(cx) {
            eprintln!("No se pudieron cargar las fuentes: {error}");
        }
        let Ok((espacio, ruta)) = preparado else {
            cx.quit();
            return;
        };
        let avisos = todo_avisos::Avisos::iniciar(false, rutas::recurso("assets/branding/todo_logo.png"));
        let datos = Datos::crear(espacio, ruta, avisos, cx);
        let portadas = [rutas::carpeta_rust("library_covers"), rutas::carpeta_flutter("library_covers"), rutas::recurso("assets/colecciones/portadas")];
        todo_ui_kit::imagen::preparar_medianas(portadas.into());
        seguir(datos, cx);
    });
}

/// `--exportar-wrapped <tipo> <año> <carpeta> [video]`: guarda las imágenes
/// (y el vídeo) sin abrir ninguna ventana visible, para comprobarlo.
fn exportar_wrapped(argumentos: &[String]) {
    let tipo = argumentos.first().and_then(|t| todo_aplicacion::wrapped::Tipo::desde_clave(t));
    let anio = argumentos.get(1).and_then(|a| a.parse::<i32>().ok());
    let (Some(tipo), Some(anio), Some(destino)) = (tipo, anio, argumentos.get(2).map(std::path::PathBuf::from)) else {
        eprintln!("Uso: --exportar-wrapped <libros|pantalla|juegos|general> <año> <carpeta> [video]");
        return;
    };
    let video = argumentos.get(3).is_some_and(|v| v == "video");
    sin_ventana(move |datos, cx| todo_ui::wrapped::exportar_sin_ventana((tipo, anio), datos, destino, video, cx));
}

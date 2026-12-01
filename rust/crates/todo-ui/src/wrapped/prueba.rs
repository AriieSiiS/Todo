//! Exportación sin ventanas visibles, para comprobarla desde la línea de
//! órdenes (`todo-rust --exportar-wrapped libros 2025 <carpeta> [video]`).

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::{App, AsyncApp, Entity};
use todo_aplicacion::wrapped::juegos::DatosSteam;
use todo_aplicacion::wrapped::modelo::musica;
use todo_aplicacion::wrapped::Tipo;

use super::calculado::{Calculado, Fuente};
use super::descargas::{crear_video, todas, Video};
use super::diapositiva::duraciones;
use super::diapositivas::{diapositivas_de, portadas_de};
use super::exportar::buscar_ffmpeg;
use super::musica::ruta_de;
use super::pantalla::leer_ajustes;
use super::piezas::precargar_colores;
use crate::datos::Datos;

/// Guarda todas las imágenes (y el vídeo si se pide) y devuelve qué hizo.
pub fn exportar_sin_ventana((tipo, anio): (Tipo, i32), datos: Entity<Datos>, destino: PathBuf, video: bool, cx: &mut App) {
    let estado = &datos.read(cx).espacio.estado;
    let (biblioteca, propositos) = (estado.biblioteca.clone(), estado.propositos.clone());
    let ajustes = leer_ajustes();
    let propios = ajustes.para(tipo, anio);
    cx.spawn(async move |cx: &mut AsyncApp| {
        let steam = if matches!(tipo, Tipo::Juegos | Tipo::General) {
            let (logros, minutos) = todo_almacen::wrapped::datos_steam();
            DatosSteam { logros, minutos }
        } else {
            DatosSteam::default()
        };
        let catalogo = crate::pantallas::catalogo_colecciones();
        let calc = Rc::new(Calculado::calcular(Fuente { tipo, anio, biblioteca, propositos, catalogo, steam, ajustes }));
        precargar_colores(portadas_de(calc.resumen()));
        let diapositivas = Rc::new(diapositivas_de(&calc));
        let progreso = |v: f32, _: &mut AsyncApp| eprintln!("{:.0} %", v * 100.0);
        let no = Cell::new(false);
        let (texto, _) = todas(&progreso, &diapositivas, &destino, &no, cx).await;
        eprintln!("{texto}");
        if video {
            let durs = duraciones(&diapositivas, propios.segundos());
            let pista = ruta_de(&musica(propios.musica.as_deref(), tipo));
            match buscar_ffmpeg() {
                Some(ffmpeg) => {
                    let datos = Video { diapositivas: &diapositivas, duraciones: &durs, musica: pista.as_deref(), ffmpeg: &ffmpeg };
                    let salida = destino.join(format!("wrapped-{}-{anio}.mp4", tipo.clave()));
                    let (texto, _) = crear_video(&progreso, datos, &salida, &no, cx).await;
                    eprintln!("{texto}");
                }
                None => eprintln!("Falta ffmpeg."),
            }
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

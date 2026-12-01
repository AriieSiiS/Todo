//! Descargas del reproductor (`_descargarActual`, `_descargarTodas` y
//! `_exportarVideo`) con su panel de progreso (`_panelTarea`).

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::{div, prelude::*, px, AsyncApp, Context, Div, MouseButton, WeakEntity};
use todo_aplicacion::wrapped::modelo::musica;
use todo_ui_kit::boton;
use todo_ui_kit::Tema;

use super::diapositiva::Diapositiva;
use super::exportar::{buscar_ffmpeg, guardar_png, nombre_imagen, Codificador, FueraDePantalla, FPS};
use super::lienzo::{blanco, color, Lienzo};
use super::musica::ruta_de;
use super::reproductor::Reproductor;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Descarga {
    Actual,
    Todas,
    Video,
}

/// Trabajo en marcha: texto, avance y si se pidió cancelar.
pub struct Tarea {
    pub texto: &'static str,
    pub avance: f32,
    pub cancelar: Rc<Cell<bool>>,
    pub estaba_pausado: bool,
    pub desde: Instant,
}

type Yo = WeakEntity<Reproductor>;
/// Avisa del avance (0 → 1).
pub type Progreso<'a> = &'a dyn Fn(f32, &mut AsyncApp);
/// Texto del aviso final y carpeta que se puede abrir.
type Final = (String, Option<PathBuf>);

/// Borra el vídeo a medias si no se llega a terminar.
struct Parcial(PathBuf);

impl Drop for Parcial {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn avance(yo: &Yo, valor: f32, cx: &mut AsyncApp) {
    let _ = yo.update(cx, |r, cx| {
        if let Some(t) = &mut r.tarea {
            t.avance = valor;
        }
        cx.notify();
    });
}

impl Reproductor {
    pub(super) fn descargar(&mut self, cual: Descarga, cx: &mut Context<Self>) {
        if self.tarea.is_some() {
            return;
        }
        let ffmpeg = if cual == Descarga::Video {
            match buscar_ffmpeg() {
                Some(f) => Some(f),
                None => return self.avisar("Para crear el vídeo hace falta ffmpeg instalado.", cx),
            }
        } else {
            None
        };
        let texto = match cual {
            Descarga::Actual => "Guardando la imagen…",
            Descarga::Todas => "Guardando las imágenes…",
            Descarga::Video => "Creando el vídeo…",
        };
        let estaba_pausado = self.detener();
        let cancelar = Rc::new(Cell::new(false));
        self.tarea = Some(Tarea { texto, avance: 0.0, cancelar: cancelar.clone(), estaba_pausado, desde: Instant::now() });
        let diapositivas = Rc::new(self.diapositivas.clone());
        let carpeta = todo_almacen::wrapped::carpeta_descargas(self.anio, self.tipo.nombre());
        let indice = self.indice;
        let video =
            (self.duraciones.clone(), ruta_de(&musica(self.valor_musica.as_deref(), self.tipo)), format!("wrapped-{}-{}.mp4", self.tipo.clave(), self.anio));
        self._trabajo = Some(cx.spawn(async move |yo, cx| {
            let progreso = |v: f32, cx: &mut AsyncApp| avance(&yo, v, cx);
            let fin = match (cual, ffmpeg) {
                (Descarga::Actual, _) => una(&progreso, &diapositivas, indice, &carpeta, cx).await,
                (Descarga::Todas, _) => todas(&progreso, &diapositivas, &carpeta, &cancelar, cx).await,
                (Descarga::Video, Some(ffmpeg)) => {
                    let (duraciones, musica, nombre) = video;
                    let destino = carpeta.join(nombre);
                    let datos = Video { diapositivas: &diapositivas, duraciones: &duraciones, musica: musica.as_deref(), ffmpeg: &ffmpeg };
                    crear_video(&progreso, datos, &destino, &cancelar, cx).await
                }
                (Descarga::Video, None) => ("No se pudo crear el vídeo.".into(), None),
            };
            let _ = yo.update(cx, |r, cx| r.acabar_tarea(fin, cx));
        }));
        cx.notify();
    }

    fn acabar_tarea(&mut self, (texto, carpeta): Final, cx: &mut Context<Self>) {
        if let Some(t) = self.tarea.take() {
            if !t.estaba_pausado {
                self.reanudar();
            }
        }
        self._trabajo = None;
        self.avisar(&texto, cx);
        self.carpeta_aviso = carpeta;
    }

    pub(super) fn cancelar_tarea(&mut self, cx: &mut Context<Self>) {
        if let Some(t) = &self.tarea {
            t.cancelar.set(true);
        }
        cx.notify();
    }
}

async fn una(progreso: Progreso<'_>, diapositivas: &Rc<Vec<Diapositiva>>, indice: usize, carpeta: &Path, cx: &mut AsyncApp) -> Final {
    let hecho = async {
        let fuera = cx.update(|cx| FueraDePantalla::abrir(diapositivas.clone(), cx))?;
        let imagen = fuera.capturar_estable(indice, 1.0, cx).await?;
        guardar_png(imagen, carpeta.join(nombre_imagen(indice, &diapositivas[indice])), cx).await
    };
    let resultado: Result<(), String> = hecho.await;
    progreso(1.0, cx);
    match resultado {
        Ok(()) => (format!("Imagen guardada en {}", carpeta.display()), Some(carpeta.to_path_buf())),
        Err(_) => ("No se pudo guardar la imagen.".into(), None),
    }
}

pub(super) async fn todas(progreso: Progreso<'_>, diapositivas: &Rc<Vec<Diapositiva>>, carpeta: &Path, cancelar: &Cell<bool>, cx: &mut AsyncApp) -> Final {
    let mut guardadas = 0;
    let hecho: Result<(), String> = async {
        let fuera = cx.update(|cx| FueraDePantalla::abrir(diapositivas.clone(), cx))?;
        for (i, d) in diapositivas.iter().enumerate() {
            if cancelar.get() {
                break;
            }
            let imagen = fuera.capturar_estable(i, 1.0, cx).await?;
            guardar_png(imagen, carpeta.join(nombre_imagen(i, d)), cx).await?;
            guardadas += 1;
            progreso(guardadas as f32 / diapositivas.len() as f32, cx);
        }
        Ok(())
    }
    .await;
    if let Err(error) = &hecho {
        eprintln!("Exportar imágenes del Wrapped: {error}");
    }
    match (hecho, guardadas) {
        (Err(_), 0) => ("No se pudieron guardar las imágenes.".into(), None),
        (_, n) => (format!("{n} imágenes guardadas en {}", carpeta.display()), Some(carpeta.to_path_buf())),
    }
}

pub(super) struct Video<'a> {
    pub diapositivas: &'a Rc<Vec<Diapositiva>>,
    pub duraciones: &'a [f32],
    pub musica: Option<&'a Path>,
    pub ffmpeg: &'a Path,
}

pub(super) async fn crear_video(progreso: Progreso<'_>, v: Video<'_>, destino: &Path, cancelar: &Cell<bool>, cx: &mut AsyncApp) -> Final {
    let hecho = fotogramas(progreso, &v, destino, cancelar, cx).await;
    if let Err(error) = &hecho {
        eprintln!("Exportar el vídeo del Wrapped: {error}");
    }
    match hecho {
        Ok(true) => (format!("Vídeo guardado en {}", destino.display()), destino.parent().map(Path::to_path_buf)),
        Ok(false) => ("Se canceló el vídeo.".into(), None),
        Err(_) => ("No se pudo crear el vídeo.".into(), None),
    }
}

/// Dibuja cada fotograma y se lo pasa a ffmpeg. `false` si se canceló.
async fn fotogramas(progreso: Progreso<'_>, v: &Video<'_>, destino: &Path, cancelar: &Cell<bool>, cx: &mut AsyncApp) -> Result<bool, String> {
    let totales: Vec<usize> = v.duraciones.iter().map(|d| (d * FPS).round().max(1.0) as usize).collect();
    let cuantos: usize = totales.iter().sum();
    if let Some(carpeta) = destino.parent() {
        std::fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
    }
    let parcial = Parcial(destino.with_extension("parcial.mp4"));
    let fuera = cx.update(|cx| FueraDePantalla::abrir(v.diapositivas.clone(), cx))?;
    let codificador = Codificador::nuevo(v.ffmpeg, &parcial.0, v.musica, cuantos as f32 / FPS)?;
    let mut escritos = 0;
    for (i, &total) in totales.iter().enumerate() {
        // Primero el final, para que las portadas ya estén cargadas.
        fuera.capturar_estable(i, 1.0, cx).await?;
        for f in 0..total {
            if cancelar.get() {
                return Ok(false);
            }
            let imagen = fuera.capturar(i, f as f32 / total as f32, cx).await?;
            codificador.escribir(imagen.into_raw(), cx).await?;
            escritos += 1;
            if escritos % 15 == 0 {
                progreso((escritos as f32 / cuantos as f32).min(0.99), cx);
            }
        }
    }
    codificador.terminar(cx).await?;
    let _ = std::fs::remove_file(destino);
    std::fs::rename(&parcial.0, destino).map_err(|e| e.to_string())?;
    // La ventana oculta se cierra al final: sin ventanas, la exportación por
    // órdenes saldría antes de que ffmpeg acabe.
    drop(fuera);
    Ok(true)
}

/// `_panelTarea`: velo, caja oscura, barra de avance y «Cancelar».
pub fn panel(t: &Tarea, cx: &mut Context<Reproductor>) -> gpui_kit::Stateful<Div> {
    let l = Lienzo { k: 1.0, t: 1.0 };
    let tema = Tema::actual(cx);
    let barra = div().w_full().h(px(6.0)).rounded(px(4.0)).overflow_hidden().relative().bg(blanco(0.12));
    let barra = if t.avance <= 0.0 {
        // Indeterminada: un tramo que recorre la barra.
        let x = (t.desde.elapsed().as_secs_f32() / 1.4).fract();
        barra.child(div().absolute().top_0().bottom_0().left(gpui_kit::relative(x * 1.3 - 0.3)).w(gpui_kit::relative(0.3)).bg(color(0xFFFF_FFFF)))
    } else {
        barra.child(div().h_full().w(gpui_kit::relative(t.avance.min(1.0))).bg(color(0xFFFF_FFFF)))
    };
    let caja = div()
        .w(px(320.0))
        .p(px(22.0))
        .rounded(px(20.0))
        .bg(color(0xFF16_161F))
        .border_1()
        .border_color(blanco(0.12))
        .flex()
        .flex_col()
        .items_center()
        .child(l.texto(t.texto, 15.0).peso(700))
        .child(l.alto(14.0))
        .child(barra)
        .child(l.alto(8.0))
        .child(l.texto(format!("{} %", (t.avance * 100.0).round()), 12.0).color(blanco(0.6)))
        .child(l.alto(10.0))
        .child(boton::texto("cancelar-tarea-wrapped", "Cancelar", &tema).on_click(cx.listener(|r, _, _, cx| r.cancelar_tarea(cx))));
    div()
        .id("tarea-wrapped")
        .absolute()
        .size_full()
        .bg(color(0x9900_0000))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .justify_center()
        .child(caja)
}

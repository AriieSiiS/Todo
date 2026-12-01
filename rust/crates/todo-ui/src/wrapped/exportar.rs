//! Exportación a imágenes y a vídeo (`LienzoFueraDePantalla` y
//! `VideosWrapped`): las diapositivas se dibujan en una ventana oculta de
//! 1080 × 1920 y cada fotograma se lee de la GPU sin llegar a la pantalla.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};
use std::time::{Duration, Instant};

use gpui_kit::{div, prelude::*, px, size, App, AppContext, AsyncApp, Context, Render, Window, WindowBounds, WindowHandle, WindowKind, WindowOptions};
use gpui_windows::captura;
use image::RgbaImage;

use super::diapositiva::Diapositiva;
use super::fondo::fondo;
use super::lienzo::{Lienzo, ANCHO};

pub const ANCHO_PX: u32 = 1080;
pub const ALTO_PX: u32 = 1920;
/// Fotogramas por segundo del vídeo.
pub const FPS: f32 = 30.0;
/// Sin crear una consola al lanzar ffmpeg.
const SIN_VENTANA: u32 = 0x0800_0000;

/// La diapositiva que se dibuja en la ventana oculta.
struct Lamina {
    diapositivas: Rc<Vec<Diapositiva>>,
    indice: usize,
    t: f32,
}

impl Render for Lamina {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ancho = f32::from(window.viewport_size().width);
        let l = Lienzo { k: ancho / ANCHO, t: self.t };
        let d = &self.diapositivas[self.indice.min(self.diapositivas.len().saturating_sub(1))];
        let contenido = (d.construir)(&l, window, cx);
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(div().absolute().size_full().child(fondo(d.paleta, self.t, self.indice as u32 + 3, 0.0)))
            .child(div().absolute().size_full().child(contenido))
    }
}

/// Ventana oculta de 1080 × 1920 píxeles reales.
pub struct FueraDePantalla {
    ventana: WindowHandle<Lamina>,
    hwnd: isize,
}

impl FueraDePantalla {
    pub fn abrir(diapositivas: Rc<Vec<Diapositiva>>, cx: &mut App) -> Result<Self, String> {
        let opciones = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::new(gpui_kit::point(px(0.0), px(0.0)), size(px(360.0), px(640.0))))),
            titlebar: None,
            focus: false,
            show: false,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            inactive_frame_interval: None,
            low_power_frame_interval: None,
            ..Default::default()
        };
        let ventana = cx.open_window(opciones, |_, cx| cx.new(|_| Lamina { diapositivas, indice: 0, t: 1.0 })).map_err(|e| e.to_string())?;
        let hwnd = ventana
            .update(cx, |_, window, _| {
                let hwnd = captura::hwnd_de(window)?;
                captura::registrar(hwnd);
                let k = window.scale_factor();
                window.resize(size(px(ANCHO_PX as f32 / k), px(ALTO_PX as f32 / k)));
                Some(hwnd)
            })
            .map_err(|e| e.to_string())?
            .ok_or("No se pudo preparar la ventana de exportación.")?;
        Ok(FueraDePantalla { ventana, hwnd })
    }

    /// Un fotograma de la diapositiva `indice` en el instante `t`.
    pub async fn capturar(&self, indice: usize, t: f32, cx: &mut AsyncApp) -> Result<RgbaImage, String> {
        self.ventana
            .update(cx, |l, window, cx| {
                l.indice = indice;
                l.t = t;
                cx.notify();
                window.refresh();
            })
            .map_err(|e| e.to_string())?;
        let inicio = Instant::now();
        loop {
            if !captura::pedir(self.hwnd) {
                return Err("La ventana de exportación se cerró.".into());
            }
            let pedido = Instant::now();
            while pedido.elapsed() < Duration::from_millis(500) {
                if let Some(r) = captura::tomar(self.hwnd) {
                    let imagen = r?;
                    // Mientras la ventana aún no tiene su tamaño se vuelve a pedir.
                    if imagen.dimensions() == (ANCHO_PX, ALTO_PX) {
                        return Ok(imagen);
                    }
                    break;
                }
                cx.background_executor().timer(Duration::from_millis(1)).await;
            }
            if inicio.elapsed() > Duration::from_secs(8) {
                return Err("No se pudo dibujar la diapositiva.".into());
            }
            cx.background_executor().timer(Duration::from_millis(20)).await;
        }
    }

    /// El fotograma ya estable: repite hasta que dos seguidos coinciden, para
    /// que las portadas que se cargan aparte ya estén.
    pub async fn capturar_estable(&self, indice: usize, t: f32, cx: &mut AsyncApp) -> Result<RgbaImage, String> {
        let mut anterior = self.capturar(indice, t, cx).await?;
        for _ in 0..12 {
            cx.background_executor().timer(Duration::from_millis(80)).await;
            let nueva = self.capturar(indice, t, cx).await?;
            if nueva.as_raw() == anterior.as_raw() {
                return Ok(nueva);
            }
            anterior = nueva;
        }
        Ok(anterior)
    }

}

/// Se cierra sola al acabar, al cancelar o si se cierra el Wrapped a medias.
impl Drop for FueraDePantalla {
    fn drop(&mut self) {
        captura::cerrar(self.hwnd);
    }
}

/// Nombre de la imagen de cada diapositiva (`01-inicio.png`).
pub fn nombre_imagen(indice: usize, d: &Diapositiva) -> String {
    format!("{:02}-{}.png", indice + 1, d.id)
}

/// Guarda un PNG en segundo plano.
pub async fn guardar_png(imagen: RgbaImage, ruta: PathBuf, cx: &AsyncApp) -> Result<(), String> {
    cx.background_executor()
        .spawn(async move {
            if let Some(carpeta) = ruta.parent() {
                std::fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
            }
            imagen.save_with_format(&ruta, image::ImageFormat::Png).map_err(|e| e.to_string())
        })
        .await
}

/// ffmpeg en el PATH o en la carpeta habitual de winget.
pub fn buscar_ffmpeg() -> Option<PathBuf> {
    let mut donde = Command::new("where.exe");
    donde.arg("ffmpeg").stdout(Stdio::piped()).stderr(Stdio::null());
    sin_consola(&mut donde);
    if let Ok(salida) = donde.output() {
        let texto = String::from_utf8_lossy(&salida.stdout);
        if let Some(linea) = texto.lines().map(str::trim).find(|l| !l.is_empty()).filter(|_| salida.status.success()) {
            return Some(PathBuf::from(linea));
        }
    }
    let paquetes = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Microsoft\WinGet\Packages");
    std::fs::read_dir(paquetes).ok()?.flatten().filter(|e| e.file_name().to_string_lossy().to_lowercase().contains("ffmpeg")).find_map(|e| buscar_en(&e.path(), 3))
}

fn buscar_en(carpeta: &Path, profundidad: u32) -> Option<PathBuf> {
    let directo = carpeta.join("bin").join("ffmpeg.exe");
    if directo.is_file() {
        return Some(directo);
    }
    if profundidad == 0 {
        return None;
    }
    std::fs::read_dir(carpeta).ok()?.flatten().filter(|e| e.path().is_dir()).find_map(|e| buscar_en(&e.path(), profundidad - 1))
}

fn sin_consola(orden: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        orden.creation_flags(SIN_VENTANA);
    }
}

/// ffmpeg recibiendo fotogramas RGBA por la entrada, con la música en bucle
/// y fundidos al principio y al final.
pub struct Codificador {
    proceso: Option<Child>,
    envio: Option<SyncSender<Vec<u8>>>,
    hilo: Option<std::thread::JoinHandle<bool>>,
}

impl Codificador {
    pub fn nuevo(ffmpeg: &Path, destino: &Path, musica: Option<&Path>, segundos: f32) -> Result<Self, String> {
        let mut orden = Command::new(ffmpeg);
        orden.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", "1080x1920", "-r", "30", "-i", "-"]);
        if let Some(m) = musica {
            orden.args(["-stream_loop", "-1", "-i"]).arg(m);
        }
        orden.args(["-c:v", "libx264", "-preset", "fast", "-crf", "19", "-pix_fmt", "yuv420p", "-movflags", "+faststart"]);
        if musica.is_some() {
            let fundido = format!("afade=t=in:d=1,afade=t=out:st={:.2}:d=2.5", (segundos - 2.5).max(0.0));
            orden.args(["-c:a", "aac", "-b:a", "192k", "-af", &fundido, "-t", &format!("{segundos:.2}")]);
        }
        orden.arg(destino).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        sin_consola(&mut orden);
        let mut proceso = orden.spawn().map_err(|e| e.to_string())?;
        let mut entrada = proceso.stdin.take().ok_or("ffmpeg no aceptó datos.")?;
        let (envio, recepcion) = sync_channel::<Vec<u8>>(6);
        let hilo = std::thread::Builder::new()
            .name("video-wrapped".into())
            .spawn(move || recepcion.iter().all(|datos| entrada.write_all(&datos).is_ok()))
            .map_err(|e| e.to_string())?;
        Ok(Codificador { proceso: Some(proceso), envio: Some(envio), hilo: Some(hilo) })
    }

    /// Pasa un fotograma; espera sin bloquear si ffmpeg va por detrás.
    pub async fn escribir(&self, mut datos: Vec<u8>, cx: &AsyncApp) -> Result<(), String> {
        let envio = self.envio.as_ref().ok_or("El vídeo ya está cerrado.")?;
        loop {
            match envio.try_send(datos) {
                Ok(()) => return Ok(()),
                Err(TrySendError::Full(d)) => {
                    datos = d;
                    cx.background_executor().timer(Duration::from_millis(2)).await;
                }
                Err(TrySendError::Disconnected(_)) => return Err("ffmpeg se cerró antes de tiempo.".into()),
            }
        }
    }

    /// Cierra la entrada y espera a que ffmpeg termine.
    pub async fn terminar(mut self, cx: &AsyncApp) -> Result<(), String> {
        self.envio = None;
        let hilo = self.hilo.take();
        let mut proceso = self.proceso.take().ok_or("ffmpeg no está en marcha.")?;
        cx.background_executor()
            .spawn(async move {
                let escrito = hilo.is_some_and(|h| h.join().unwrap_or(false));
                let estado = proceso.wait().map_err(|e| e.to_string())?;
                if escrito && estado.success() {
                    Ok(())
                } else {
                    Err("ffmpeg no pudo crear el vídeo.".into())
                }
            })
            .await
    }

}

/// Si se deja a medias (cancelado o con error), ffmpeg se para.
impl Drop for Codificador {
    fn drop(&mut self) {
        self.envio = None;
        if let Some(mut p) = self.proceso.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}

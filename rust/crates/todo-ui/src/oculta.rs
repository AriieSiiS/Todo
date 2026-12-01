//! Ventanas ocultas que se dibujan y se leen de la GPU sin pasar por la
//! pantalla: exportar el Wrapped y comprobar pantallas (`comprobar`).

use std::time::{Duration, Instant};

use gpui_kit::{px, size, App, AsyncApp, Entity, Render, Window, WindowBounds, WindowHandle, WindowKind, WindowOptions};
use gpui_windows::captura;
use image::RgbaImage;

pub struct Oculta<V: 'static> {
    pub ventana: WindowHandle<V>,
    pub hwnd: isize,
    /// Tamaño en píxeles reales.
    tam: (u32, u32),
}

impl<V: Render> Oculta<V> {
    pub fn abrir(tam: (u32, u32), construir: impl FnOnce(&mut Window, &mut App) -> Entity<V>, cx: &mut App) -> Result<Self, String> {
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
        let ventana = cx.open_window(opciones, construir).map_err(|e| e.to_string())?;
        let hwnd = ventana
            .update(cx, |_, window, _| {
                let hwnd = captura::hwnd_de(window)?;
                captura::registrar(hwnd);
                let k = window.scale_factor();
                window.resize(size(px(tam.0 as f32 / k), px(tam.1 as f32 / k)));
                Some(hwnd)
            })
            .map_err(|e| e.to_string())?
            .ok_or("No se pudo preparar la ventana oculta.")?;
        Ok(Oculta { ventana, hwnd, tam })
    }

    /// El siguiente fotograma, ya con el tamaño pedido.
    pub async fn capturar(&self, cx: &mut AsyncApp) -> Result<RgbaImage, String> {
        let _ = self.ventana.update(cx, |_, window, _| window.refresh());
        let inicio = Instant::now();
        loop {
            if !captura::pedir(self.hwnd) {
                return Err("La ventana oculta se cerró.".into());
            }
            let pedido = Instant::now();
            while pedido.elapsed() < Duration::from_millis(500) {
                if let Some(r) = captura::tomar(self.hwnd) {
                    let imagen = r?;
                    // Mientras la ventana aún no tiene su tamaño se vuelve a pedir.
                    if imagen.dimensions() == self.tam {
                        return Ok(imagen);
                    }
                    break;
                }
                cx.background_executor().timer(Duration::from_millis(1)).await;
            }
            if inicio.elapsed() > Duration::from_secs(8) {
                return Err("No se pudo dibujar la ventana oculta.".into());
            }
            cx.background_executor().timer(Duration::from_millis(20)).await;
        }
    }

    /// El fotograma ya estable: repite hasta que dos seguidos coinciden, para
    /// que las imágenes que se cargan aparte ya estén.
    pub async fn capturar_estable(&self, cx: &mut AsyncApp) -> Result<RgbaImage, String> {
        let mut anterior = self.capturar(cx).await?;
        for _ in 0..12 {
            cx.background_executor().timer(Duration::from_millis(80)).await;
            let nueva = self.capturar(cx).await?;
            if nueva.as_raw() == anterior.as_raw() {
                return Ok(nueva);
            }
            anterior = nueva;
        }
        Ok(anterior)
    }
}

impl<V: 'static> Drop for Oculta<V> {
    fn drop(&mut self) {
        captura::cerrar(self.hwnd);
    }
}

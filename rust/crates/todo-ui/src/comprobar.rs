//! `todo-rust --comprobar <carpeta> <pasos…>`: abre la app en una ventana
//! oculta, sigue los pasos y guarda capturas, sin tocar la pantalla real.
//!
//! Pasos (coordenadas en píxeles de la captura):
//! `tam:1920x1040` (reales, antes que nada), `seccion:journal`,
//! `clic:x,y`, `derecho:x,y`, `mover:x,y`, `rueda:x,y,n` (n < 0 baja),
//! `tecla:esc|enter|tab|arriba|abajo`, `texto:…`, `espera:ms` y
//! `foto:nombre` (guarda `<carpeta>/nombre.png`). Tras cada paso se dibuja
//! un fotograma para que el siguiente clic vea la pantalla al día.

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::{App, AppContext, AsyncApp, Entity};
use gpui_windows::captura::{self, Raton};
use todo_dominio::enumerados::Seccion;

use crate::datos::Datos;
use crate::oculta::Oculta;
use crate::wrapped::exportar::guardar_png;
use crate::Raiz;

const TAM: (u32, u32) = (1920, 1040);

fn numeros(texto: &str) -> Vec<f32> {
    texto.split(',').filter_map(|n| n.trim().parse().ok()).collect()
}

fn tamano(pasos: &[String]) -> (u32, u32) {
    pasos
        .iter()
        .find_map(|p| p.strip_prefix("tam:"))
        .and_then(|t| t.split_once('x'))
        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
        .unwrap_or(TAM)
}

fn virtual_de(nombre: &str) -> Option<u16> {
    Some(match nombre {
        "esc" => 0x1B,
        "enter" => 0x0D,
        "tab" => 0x09,
        "arriba" => 0x26,
        "abajo" => 0x28,
        _ => return None,
    })
}

pub fn comprobar(datos: Entity<Datos>, carpeta: PathBuf, pasos: Vec<String>, cx: &mut App) {
    let raiz = datos.clone();
    let oculta = match Oculta::abrir(tamano(&pasos), |_, cx| cx.new(|cx| Raiz::new(raiz, cx)), cx) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            cx.quit();
            return;
        }
    };
    cx.spawn(async move |cx: &mut AsyncApp| {
        for paso in &pasos {
            if let Err(e) = dar_paso(&oculta, &datos, &carpeta, paso, cx).await {
                eprintln!("{paso}: {e}");
            }
            cx.background_executor().timer(Duration::from_millis(120)).await;
            // La ventana oculta solo se dibuja cuando se pide: sin este
            // fotograma, el siguiente clic usaría las zonas de la anterior.
            let _ = oculta.capturar(cx).await;
        }
        drop(oculta);
        cx.update(|cx| cx.quit());
    })
    .detach();
}

async fn dar_paso(o: &Oculta<Raiz>, datos: &Entity<Datos>, carpeta: &std::path::Path, paso: &str, cx: &mut AsyncApp) -> Result<(), String> {
    let (orden, resto) = paso.split_once(':').unwrap_or((paso, ""));
    let punto = |n: &[f32]| (n.first().copied().unwrap_or(0.0) as i32, n.get(1).copied().unwrap_or(0.0) as i32);
    let n = numeros(resto);
    match orden {
        "tam" => {}
        "seccion" => {
            let seccion = Seccion::desde_texto(resto);
            datos.update(cx, |d, cx| d.cambiar(cx, |e| e.poner_seccion(seccion)));
        }
        "clic" | "derecho" | "mover" => {
            let accion = match orden {
                "clic" => Raton::Clic,
                "derecho" => Raton::ClicDerecho,
                _ => Raton::Mover,
            };
            let (x, y) = punto(&n);
            captura::raton(o.hwnd, accion, x, y);
        }
        "rueda" => {
            let (x, y) = punto(&n);
            captura::rueda(o.hwnd, x, y, (n.get(2).copied().unwrap_or(-1.0) * 120.0) as i16);
        }
        "tecla" => captura::tecla(o.hwnd, virtual_de(resto).ok_or("tecla desconocida")?),
        "texto" => resto.chars().for_each(|c| captura::caracter(o.hwnd, c)),
        "espera" => cx.background_executor().timer(Duration::from_millis(n.first().copied().unwrap_or(500.0) as u64)).await,
        "foto" => {
            let imagen = o.capturar_estable(cx).await?;
            guardar_png(imagen, carpeta.join(format!("{resto}.png")), cx).await?;
        }
        _ => return Err("paso desconocido".into()),
    }
    Ok(())
}

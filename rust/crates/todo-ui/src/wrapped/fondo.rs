//! Fondo vivo (`FondoVivo`): manchas de color que se desplazan despacio,
//! una viñeta y grano fino. GPUI no tiene degradados radiales: cada mancha
//! es una imagen hecha una vez en memoria y luego solo se mueve.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{Arc, LazyLock, Mutex};

use gpui_kit::{canvas, fill, point, prelude::*, px, size, Bounds, Canvas, ContentMask, Corners, Pixels, RenderImage, Rgba};
use image::{Rgba as Pixel, RgbaImage};

use super::lienzo::{color, ALTO, ANCHO};
use super::piezas::Paleta;

const LADO_MANCHA: u32 = 128;

type Cache = LazyLock<Mutex<HashMap<(u32, u32), Arc<RenderImage>>>>;

static MANCHAS: Cache = LazyLock::new(Mutex::default);
static VELOS: Cache = LazyLock::new(Mutex::default);

fn a_imagen(mut datos: RgbaImage) -> Arc<RenderImage> {
    for p in datos.pixels_mut() {
        p.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(datos)]))
}

fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn clave_color(c: Rgba) -> u32 {
    (u32::from(byte(c.r)) << 16) | (u32::from(byte(c.g)) << 8) | u32::from(byte(c.b))
}

/// Degradado radial del color con `alfa` en el centro a transparente. El
/// borde de la imagen queda del todo transparente: al ampliarla, GPUI mezcla
/// el último píxel con su vecino en el atlas y se veía una raya fina.
fn mancha(c: Rgba, alfa: f32) -> Arc<RenderImage> {
    let clave = (clave_color(c), (alfa * 1000.0) as u32);
    if let Some(imagen) = MANCHAS.lock().ok().and_then(|m| m.get(&clave).cloned()) {
        return imagen;
    }
    let medio = LADO_MANCHA as f32 / 2.0;
    let datos = RgbaImage::from_fn(LADO_MANCHA, LADO_MANCHA, |x, y| {
        let d = ((x as f32 + 0.5 - medio).hypot(y as f32 + 0.5 - medio) / (medio - 2.0)).min(1.0);
        Pixel([byte(c.r), byte(c.g), byte(c.b), byte(alfa * (1.0 - d))])
    });
    let imagen = a_imagen(datos);
    if let Ok(mut m) = MANCHAS.lock() {
        m.insert(clave, imagen.clone());
    }
    imagen
}

/// Generador pequeño y estable (las manchas salen igual en cada fotograma).
struct Azar(u64);

impl Azar {
    fn siguiente(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 40) as f32) / ((1_u64 << 24) as f32)
    }
}

/// Viñeta y grano fijos, al tamaño lógico del lienzo.
fn velo(semilla: u32) -> Arc<RenderImage> {
    if let Some(imagen) = VELOS.lock().ok().and_then(|m| m.get(&(semilla, 0)).cloned()) {
        return imagen;
    }
    let (w, h) = (ANCHO as u32, ALTO as u32);
    let radio = ANCHO.min(ALTO) * 0.95;
    let mut datos = RgbaImage::from_fn(w, h, |x, y| {
        let d = ((x as f32 - ANCHO / 2.0).hypot(y as f32 - ALTO / 2.0) / radio).min(1.0);
        Pixel([0, 0, 0, byte(0.55 * d)])
    });
    let mut azar = Azar(u64::from(semilla) * 7 + 1);
    for _ in 0..900 {
        let (x, y) = ((azar.siguiente() * ANCHO) as u32, (azar.siguiente() * ALTO) as u32);
        if let Some(p) = datos.get_pixel_mut_checked(x.min(w - 1), y.min(h - 1)) {
            // Blanco al 5 % sobre lo que hubiera.
            let alfa = f32::from(p[3]) / 255.0;
            let encima = 0.05;
            let total = encima + alfa * (1.0 - encima);
            *p = Pixel([byte(encima / total), byte(encima / total), byte(encima / total), byte(total)]);
        }
    }
    let imagen = a_imagen(datos);
    if let Ok(mut m) = VELOS.lock() {
        m.insert((semilla, 0), imagen.clone());
    }
    imagen
}

/// Lo que se pinta en cada fotograma: posiciones de las manchas ya calculadas.
pub struct Pintado {
    manchas: Vec<(Bounds<Pixels>, Arc<RenderImage>)>,
    velo: Arc<RenderImage>,
}

fn preparar(b: Bounds<Pixels>, paleta: Paleta, t: f32, semilla: u32) -> Pintado {
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let mut azar = Azar(u64::from(semilla) * 2_654_435_761 + 11);
    let lista = [(paleta.a, 0.95), (paleta.b, 0.85), (paleta.a, 0.6), (paleta.b, 0.55)];
    let manchas = lista
        .iter()
        .enumerate()
        .map(|(i, &(c, peso))| {
            let (fase, vx) = (azar.siguiente() * PI * 2.0, 0.5 + azar.siguiente());
            let i = i as f32;
            let cx = w * (0.5 + 0.42 * (fase + t * PI * vx + i * 1.7).sin());
            let cy = h * (0.5 + 0.4 * (fase * 1.3 + t * PI * 0.8 * vx + i).cos());
            let radio = w * (0.75 + 0.25 * azar.siguiente());
            let sitio = Bounds { origin: b.origin + point(px(cx - radio), px(cy - radio)), size: size(px(radio * 2.0), px(radio * 2.0)) };
            (sitio, mancha(c, 0.78 * peso))
        })
        .collect();
    Pintado { manchas, velo: velo(semilla) }
}

/// El fondo a todo el hueco, con esquinas redondeadas `radio` (en píxeles reales).
pub fn fondo(paleta: Paleta, t: f32, semilla: u32, radio: f32) -> Canvas<Pintado> {
    canvas(
        move |b, _, _| preparar(b, paleta, t, semilla),
        move |b, p, window, _| {
            let esquinas = Corners::all(px(radio));
            window.paint_quad(fill(b, color(0xFF07_070C)).corner_radii(esquinas));
            for (sitio, imagen) in p.manchas {
                // Se recorta un píxel de la imagen por cada lado para no pintar su borde.
                let margen = sitio.size.width / LADO_MANCHA as f32;
                let mascara = ContentMask { bounds: sitio.dilate(-margen) };
                window.with_content_mask(Some(mascara), |window| {
                    let _ = window.paint_image(b, sitio, Corners::default(), imagen, 0, false);
                });
            }
            let _ = window.paint_image(b, b, esquinas, p.velo, 0, false);
        },
    )
    .size_full()
}

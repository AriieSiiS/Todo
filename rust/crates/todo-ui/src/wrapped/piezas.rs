//! Piezas comunes (`wrapped_piezas.dart`): paletas, color de cada portada,
//! portada con lomo, insignias y estrellas.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, AnyElement, Div, Hsla, ObjectFit, Rgba};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::sombra;

use super::lienzo::{blanco, color, Lienzo};

/// Dos colores de fondo y un acento.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paleta {
    pub a: Rgba,
    pub b: Rgba,
    pub acento: Rgba,
}

const fn rgba(v: u32) -> Rgba {
    Rgba { r: ((v >> 16) & 0xFF) as f32 / 255.0, g: ((v >> 8) & 0xFF) as f32 / 255.0, b: (v & 0xFF) as f32 / 255.0, a: 1.0 }
}

const fn paleta(a: u32, b: u32, acento: u32) -> Paleta {
    Paleta { a: rgba(a), b: rgba(b), acento: rgba(acento) }
}

impl Paleta {
    pub const AURORA: Paleta = paleta(0x6D28D9, 0x0EA5E9, 0xA7F3D0);
    pub const ATARDECER: Paleta = paleta(0xE11D48, 0xF59E0B, 0xFFE4B5);
    pub const BOSQUE: Paleta = paleta(0x047857, 0x84CC16, 0xD9F99D);
    pub const OCEANO: Paleta = paleta(0x1D4ED8, 0x06B6D4, 0xBAE6FD);
    pub const BRASA: Paleta = paleta(0xB91C1C, 0x7C2D12, 0xFDBA74);
    pub const ORQUIDEA: Paleta = paleta(0xC026D3, 0x4F46E5, 0xF5D0FE);
    pub const ORO: Paleta = paleta(0xB45309, 0xEAB308, 0xFEF08A);
    pub const NOCHE: Paleta = paleta(0x1E1B4B, 0x7C3AED, 0xC4B5FD);

    pub const CICLO: [Paleta; 8] = [Self::AURORA, Self::ATARDECER, Self::OCEANO, Self::ORQUIDEA, Self::BOSQUE, Self::BRASA, Self::ORO, Self::NOCHE];

    pub fn por_nombre(nombre: &str) -> Option<Paleta> {
        Some(match nombre {
            "aurora" => Self::AURORA,
            "atardecer" => Self::ATARDECER,
            "bosque" => Self::BOSQUE,
            "oceano" | "océano" => Self::OCEANO,
            "brasa" => Self::BRASA,
            "orquidea" | "orquídea" => Self::ORQUIDEA,
            "oro" => Self::ORO,
            "noche" => Self::NOCHE,
            _ => return None,
        })
    }

    /// Paleta derivada del color de una portada.
    pub fn desde(c: Rgba) -> Paleta {
        let h: Hsla = c.into();
        let con = |h: Hsla| -> Rgba { h.to_rgb() };
        Paleta { a: con(Hsla { l: 0.38, ..h }), b: con(Hsla { h: (h.h + 38.0 / 360.0).fract(), l: 0.3, ..h }), acento: con(Hsla { l: 0.8, s: 0.9, ..h }) }
    }
}

/// Ruta local de una portada (`assets/…` o archivo), si existe.
pub fn ruta(fuente: Option<&str>) -> Option<PathBuf> {
    let valor = fuente?.trim();
    let ruta = if valor.starts_with("assets/") { todo_almacen::rutas::recurso(valor) } else { PathBuf::from(valor) };
    (!valor.is_empty() && ruta.is_file()).then_some(ruta)
}

static COLORES: LazyLock<Mutex<HashMap<String, Option<Rgba>>>> = LazyLock::new(Mutex::default);

/// Color más vivo de cada portada ya calculado (`ColoresPortada.deCache`).
pub fn color_de(fuente: Option<&str>) -> Option<Rgba> {
    let fuente = fuente?;
    COLORES.lock().ok()?.get(fuente).copied().flatten()
}

/// Calcula los colores que falten (en un hilo de fondo).
pub fn precargar_colores(fuentes: Vec<String>) {
    for fuente in fuentes {
        if COLORES.lock().is_ok_and(|c| c.contains_key(&fuente)) {
            continue;
        }
        let valor = ruta(Some(&fuente)).and_then(|r| calcular_color(&r));
        if let Ok(mut c) = COLORES.lock() {
            c.insert(fuente, valor);
        }
    }
}

/// Agrupa los píxeles por tono y elige el grupo con más peso, premiando la
/// saturación para huir de grises.
fn calcular_color(ruta: &std::path::Path) -> Option<Rgba> {
    let imagen = image::open(ruta).ok()?.thumbnail(40, 400).to_rgba8();
    let mut pesos = [0.0_f32; 24];
    let mut sumas = [[0.0_f32; 3]; 24];
    for p in imagen.pixels() {
        let (r, g, b) = (f32::from(p[0]) / 255.0, f32::from(p[1]) / 255.0, f32::from(p[2]) / 255.0);
        let h: Hsla = Rgba { r, g, b, a: 1.0 }.into();
        if h.l < 0.12 || h.l > 0.9 {
            continue;
        }
        let peso = h.s.powf(1.6) * (1.0 - (h.l - 0.5).abs() * 1.4);
        if peso <= 0.0 {
            continue;
        }
        let cubo = ((h.h * 360.0 / 15.0).floor() as usize) % 24;
        pesos[cubo] += peso;
        for (suma, v) in sumas[cubo].iter_mut().zip([r, g, b]) {
            *suma += v * peso;
        }
    }
    let mejor = (0..24).fold(0, |m, i| if pesos[i] > pesos[m] { i } else { m });
    let p = pesos[mejor];
    if p < 0.4 {
        return None;
    }
    let [r, g, b] = sumas[mejor].map(|s| ((s / p * 255.0).round().clamp(0.0, 255.0)) / 255.0);
    let h: Hsla = Rgba { r, g, b, a: 1.0 }.into();
    Some(Hsla { s: h.s.max(0.55), l: h.l.clamp(0.42, 0.6), ..h }.to_rgb())
}

/// Portada con sombra, lomo y reflejo; sin imagen, una portada tipográfica.
pub fn portada(l: &Lienzo, fuente: Option<&str>, titulo: &str, tam: (f32, f32), radio: f32) -> Div {
    portada_con(l, fuente, titulo, tam, (radio, Estilo::default()))
}

/// Variantes de la portada: sin sombra (en estantes) o en grises.
#[derive(Clone, Copy, Debug)]
pub struct Estilo {
    pub sombra: bool,
    pub gris: bool,
}

impl Default for Estilo {
    fn default() -> Self {
        Estilo { sombra: true, gris: false }
    }
}

pub fn portada_con(l: &Lienzo, fuente: Option<&str>, titulo: &str, (ancho, alto): (f32, f32), (radio, estilo): (f32, Estilo)) -> Div {
    let cuerpo: AnyElement = match ruta(fuente) {
        Some(r) => {
            let (t, k) = (titulo.to_owned(), l.k);
            nitida(r)
                .object_fit(ObjectFit::Cover)
                .radio(radio * k)
                .gris(estilo.gris)
                .with_fallback(move || tipografica(&Lienzo { k, t: 0.0 }, &t).into_any_element())
                .into_any_element()
        }
        None => tipografica(l, titulo).into_any_element(),
    };
    let lomo = div().absolute().top_0().bottom_0().left_0().w(l.px(ancho * 0.07)).bg(linear_gradient(
        90.0,
        linear_color_stop(color(0x4000_0000), 0.0),
        linear_color_stop(color(0x0000_0000), 1.0),
    ));
    let reflejo = div().absolute().top_0().bottom_0().right_0().w(l.px(ancho * 0.5)).bg(linear_gradient(
        90.0,
        linear_color_stop(color(0x0000_0000), 0.0),
        linear_color_stop(color(0x14FF_FFFF), 1.0),
    ));
    div()
        .relative()
        .flex_none()
        .w(l.px(ancho))
        .h(l.px(alto))
        .rounded(l.px(radio))
        .when(estilo.sombra, |d| d.shadow(sombra::sombras(&[(0x9900_0000, 24.0 * l.k, 12.0 * l.k), (0x3300_0000, 4.0 * l.k, 2.0 * l.k)])))
        .overflow_hidden()
        .child(cuerpo)
        .child(lomo.rounded_l(l.px(radio)))
        .child(reflejo.rounded_r(l.px(radio)))
}

/// Alternativa con el título sobre un degradado de su propio tono.
fn tipografica(l: &Lienzo, titulo: &str) -> Div {
    let semilla = titulo.encode_utf16().fold(7_i64, |s, c| s.wrapping_mul(31).wrapping_add(i64::from(c)));
    let tono = semilla.rem_euclid(360) as f32;
    let de = |h: f32, s, li| -> Rgba { Hsla { h: (h % 360.0) / 360.0, s, l: li, a: 1.0 }.to_rgb() };
    div()
        .size_full()
        .p(l.px(10.0))
        .bg(linear_gradient(135.0, linear_color_stop(de(tono, 0.45, 0.32), 0.0), linear_color_stop(de(tono + 40.0, 0.5, 0.16), 1.0)))
        .child(l.serif_recta(titulo.to_owned(), 18.0).peso(500).max_lineas(5))
}

/// Pequeña insignia redondeada.
pub fn insignia(l: &Lienzo, texto: &str, c: Rgba, relleno: bool) -> Div {
    let tinta = if relleno { color(0xFF00_0000) } else { c };
    div()
        .flex_none()
        .px(l.px(10.0))
        .py(l.px(5.0))
        .rounded(l.px(40.0))
        .bg(if relleno { c } else { Rgba { a: 0.14, ..c } })
        .border_1()
        .border_color(Rgba { a: if relleno { 1.0 } else { 0.35 }, ..c })
        .child(l.texto(texto.to_owned(), 10.5).peso(800).espaciado(0.6 * l.k).color(tinta))
}

/// Estrellas de valoración (0-5, con medias).
pub fn estrellas(l: &Lienzo, valor: f64, tam: f32) -> Div {
    let oro = color(0xFFFF_D166);
    div().flex().children((1..=5).map(|n| {
        let n = f64::from(n);
        let icono = if valor >= n {
            i::STAR_ROUNDED
        } else if valor >= n - 0.5 {
            i::STAR_HALF_ROUNDED
        } else {
            i::STAR_OUTLINE_ROUNDED
        };
        Icono::new(icono, if valor >= n - 0.5 { oro } else { blanco(0.3) }).tam(tam * l.k)
    }))
}

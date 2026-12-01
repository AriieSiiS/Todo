//! Imágenes de Ropa (`wardrobe_asset_service.dart`).
//!
//! Se guardan siempre en la carpeta de la versión en Rust; las de Flutter
//! solo se leen y nunca se borran.

use std::fs;
use std::path::Path;

use image::imageops::{self, FilterType};
use image::RgbaImage;
use sha2::{Digest, Sha256};

use crate::rutas::carpeta_ropa;

const LIENZO: u32 = 1200;
const MINIATURA: u32 = 420;
const LADO_MAXIMO: u32 = 2000;
const RENDER_MINIMO: u32 = 600;

#[derive(Debug, thiserror::Error)]
pub enum ErrorImagen {
    #[error("El archivo seleccionado no es una imagen.")]
    NoEsImagen,
    #[error("La prenda no contiene píxeles visibles.")]
    Vacia,
    #[error("La imagen del conjunto debe medir al menos 600 × 600 píxeles.")]
    Pequena,
    #[error("La imagen debe medir al menos 400 × 400 píxeles.")]
    Pequena400,
    #[error("La imagen debe medir al menos 300 × 200 píxeles.")]
    Pequena300,
    #[error("No se pudo codificar la imagen.")]
    Codificar,
    #[error("No se pudo guardar la imagen: {0}")]
    Disco(#[from] std::io::Error),
}

/// Rutas relativas de una imagen guardada y su huella.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guardada {
    pub imagen: String,
    pub miniatura: String,
    pub sha: String,
}

/// Guarda la imagen de una prenda y su miniatura (`importItemImageBytes`).
pub fn importar_prenda(id: &str, bytes: &[u8], categoria: &str) -> Result<Guardada, ErrorImagen> {
    let (imagen, miniatura) = preparar_prenda(bytes, categoria)?;
    let sha = huella(&imagen);
    let nombre = format!("{}-{}.png", id_seguro(id), &sha[..12]);
    let raiz = carpeta_ropa();
    let ruta_imagen = raiz.join("items").join(&nombre);
    escribir(&ruta_imagen, &imagen)?;
    if let Err(e) = escribir(&raiz.join("thumbnails").join(&nombre), &miniatura) {
        let _ = fs::remove_file(&ruta_imagen);
        return Err(e);
    }
    Ok(Guardada { imagen: format!("items/{nombre}"), miniatura: format!("thumbnails/{nombre}"), sha })
}

/// Guarda el render de un conjunto (`importOutfitRenderBytes`).
pub fn importar_render(id: &str, bytes: &[u8]) -> Result<String, ErrorImagen> {
    let imagen = image::load_from_memory(bytes).map_err(|_| ErrorImagen::NoEsImagen)?;
    if imagen.width() < RENDER_MINIMO || imagen.height() < RENDER_MINIMO {
        return Err(ErrorImagen::Pequena);
    }
    let datos = png(&imagen.to_rgba8())?;
    let nombre = format!("{}-{}.png", id_seguro(id), &huella(&datos)[..12]);
    let ruta = carpeta_ropa().join("outfits").join(&nombre);
    if !ruta.exists() {
        escribir(&ruta, &datos)?;
    }
    Ok(format!("outfits/{nombre}"))
}

/// Borra una imagen que ya no se usa, solo si es de la carpeta de Rust.
pub fn borrar(relativa: &str) {
    let relativa = relativa.trim().replace('\\', "/");
    if relativa.is_empty() || relativa.starts_with('/') || relativa.contains("..") {
        return;
    }
    let _ = fs::remove_file(carpeta_ropa().join(relativa));
}

fn preparar_prenda(bytes: &[u8], categoria: &str) -> Result<(Vec<u8>, Vec<u8>), ErrorImagen> {
    let original = image::load_from_memory(bytes).map_err(|_| ErrorImagen::NoEsImagen)?.to_rgba8();
    let guardada = if original.pixels().any(|p| p[3] < 255) { normalizar(&original, categoria)? } else { reducir(original, LADO_MAXIMO) };
    let miniatura = miniatura(&guardada);
    Ok((png(&guardada)?, png(&miniatura)?))
}

/// `normalizeCatalogPng`: recorta lo transparente y centra la prenda en un
/// lienzo de 1200 con el tamaño que toca a su categoría.
fn normalizar(imagen: &RgbaImage, categoria: &str) -> Result<RgbaImage, ErrorImagen> {
    let (x, y, ancho, alto) = visibles(imagen).ok_or(ErrorImagen::Vacia)?;
    let recorte = imageops::crop_imm(imagen, x, y, ancho, alto).to_image();
    let (ax, ay) = objetivos(categoria);
    let lienzo = f64::from(LIENZO);
    let escala = (lienzo * ax / f64::from(ancho)).min(lienzo * ay / f64::from(alto));
    let nuevo_ancho = escalar(ancho, escala).min(LIENZO);
    let nuevo_alto = escalar(alto, escala).min(LIENZO);
    let reducida = imageops::resize(&recorte, nuevo_ancho, nuevo_alto, FilterType::Triangle);
    let mut resultado = RgbaImage::new(LIENZO, LIENZO);
    imageops::replace(&mut resultado, &reducida, i64::from((LIENZO - nuevo_ancho) / 2), i64::from((LIENZO - nuevo_alto) / 2));
    Ok(resultado)
}

/// Rectángulo con píxeles visibles (alfa mayor que 8).
fn visibles(imagen: &RgbaImage) -> Option<(u32, u32, u32, u32)> {
    let (mut izquierda, mut arriba, mut derecha, mut abajo) = (u32::MAX, u32::MAX, 0, 0);
    let mut alguno = false;
    for (x, y, p) in imagen.enumerate_pixels() {
        if p[3] <= 8 {
            continue;
        }
        alguno = true;
        izquierda = izquierda.min(x);
        arriba = arriba.min(y);
        derecha = derecha.max(x);
        abajo = abajo.max(y);
    }
    alguno.then(|| (izquierda, arriba, derecha - izquierda + 1, abajo - arriba + 1))
}

/// Ancho y alto que ocupa la prenda en el lienzo (`_catalogTargets`).
fn objetivos(categoria: &str) -> (f64, f64) {
    let valor = categoria.to_lowercase();
    let tiene = |palabras: &[&str]| palabras.iter().any(|p| valor.contains(p));
    if tiene(&["calzado", "zapat", "zapato", "bota", "sandalia", "tenis"]) {
        (0.86, 0.52)
    } else if tiene(&["pantalones cortos", "short", "bermuda"]) {
        (0.92, 0.72)
    } else if tiene(&["pantal", "vaquero", "falda"]) {
        (0.76, 0.86)
    } else if tiene(&["accesorio", "gorra", "gorro", "sombrero", "reloj", "bolso"]) {
        (0.68, 0.62)
    } else {
        (0.90, 0.80)
    }
}

/// Fotos sin transparencia: como mucho 2000 de lado.
pub(crate) fn reducir(imagen: RgbaImage, maximo: u32) -> RgbaImage {
    let mayor = imagen.width().max(imagen.height());
    if mayor <= maximo {
        return imagen;
    }
    let escala = f64::from(maximo) / f64::from(mayor);
    imageops::resize(&imagen, escalar(imagen.width(), escala), escalar(imagen.height(), escala), FilterType::Triangle)
}

/// Miniatura de 420 por el lado más largo.
fn miniatura(imagen: &RgbaImage) -> RgbaImage {
    let (ancho, alto) = imagen.dimensions();
    let (nuevo_ancho, nuevo_alto) = if ancho >= alto {
        (MINIATURA, escalar(alto, f64::from(MINIATURA) / f64::from(ancho)))
    } else {
        (escalar(ancho, f64::from(MINIATURA) / f64::from(alto)), MINIATURA)
    };
    imageops::resize(imagen, nuevo_ancho, nuevo_alto, FilterType::Triangle)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) fn escalar(lado: u32, escala: f64) -> u32 {
    ((f64::from(lado) * escala).round() as u32).max(1)
}

pub(crate) fn png(imagen: &RgbaImage) -> Result<Vec<u8>, ErrorImagen> {
    let mut salida = std::io::Cursor::new(Vec::new());
    imagen.write_to(&mut salida, image::ImageFormat::Png).map_err(|_| ErrorImagen::Codificar)?;
    Ok(salida.into_inner())
}

pub(crate) fn huella(datos: &[u8]) -> String {
    Sha256::digest(datos).iter().map(|b| format!("{b:02x}")).collect()
}

/// `_safeId`: solo letras, números, `_` y `-`.
pub(crate) fn id_seguro(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '-' }).collect()
}

/// Escritura atómica: temporal y renombrado.
pub(crate) fn escribir(destino: &Path, datos: &[u8]) -> Result<(), ErrorImagen> {
    if let Some(carpeta) = destino.parent() {
        fs::create_dir_all(carpeta)?;
    }
    let temporal = destino.with_extension("png.tmp");
    fs::write(&temporal, datos)?;
    if let Err(e) = fs::rename(&temporal, destino) {
        let _ = fs::remove_file(&temporal);
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn normaliza_y_hace_miniatura() {
        let mut imagen = RgbaImage::new(300, 200);
        for x in 100..200 {
            for y in 50..150 {
                imagen.put_pixel(x, y, image::Rgba([200, 10, 10, 255]));
            }
        }
        let datos = png(&imagen).unwrap_or_default();
        let (guardada, mini) = preparar_prenda(&datos, "Camisetas").unwrap_or_default();
        let guardada = image::load_from_memory(&guardada).map(|i| i.to_rgba8()).unwrap_or_default();
        assert_eq!(guardada.dimensions(), (LIENZO, LIENZO));
        // 0,8 de alto en un lienzo de 1200 (el cuadrado es más alto que ancho en proporción).
        assert_eq!(visibles(&guardada).map(|v| v.3), Some(960));
        let mini = image::load_from_memory(&mini).map(|i| i.to_rgba8()).unwrap_or_default();
        assert_eq!(mini.dimensions(), (MINIATURA, MINIATURA));
        assert_eq!(id_seguro("a b/c"), "a-b-c");
    }
}

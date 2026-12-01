//! Imágenes de Recetas (`recipe_asset_service.dart`) y la descarga de
//! páginas e imágenes de internet.
//!
//! Las imágenes se guardan en `Documents\Todo-rust\recipes` como JPEG
//! (calidad 92, como mucho 2200 px) con una miniatura de 720 (calidad 86).

use std::io::Read;
use std::time::Duration;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use image::{DynamicImage, RgbaImage};

use crate::ropa_imagenes::{escalar, escribir, huella, id_seguro, reducir, ErrorImagen, Guardada};
use crate::rutas::carpeta_rust;

pub const SECCION: &str = "recipes";
const LADO_MAXIMO: u32 = 2200;
const MINIATURA: u32 = 720;
/// Lo más que se descarga (una página o una imagen).
const LIMITE: u64 = 30 * 1024 * 1024;

/// `_prepararImagenReceta` y `_storeImage`.
pub fn importar(id: &str, bytes: &[u8]) -> Result<Guardada, ErrorImagen> {
    let original = image::load_from_memory(bytes).map_err(|_| ErrorImagen::NoEsImagen)?.to_rgba8();
    if original.width() < 300 || original.height() < 200 {
        return Err(ErrorImagen::Pequena300);
    }
    let imagen = reducir(original, LADO_MAXIMO);
    let escala = f64::from(MINIATURA) / f64::from(imagen.width().max(imagen.height()));
    let miniatura = imageops::resize(&imagen, escalar(imagen.width(), escala), escalar(imagen.height(), escala), FilterType::Triangle);
    let (imagen, miniatura) = (jpeg(&imagen, 92)?, jpeg(&miniatura, 86)?);
    let sha = huella(&imagen);
    let nombre = format!("{}-{}.jpg", id_seguro(id), &sha[..12]);
    let raiz = carpeta_rust(SECCION);
    let (ruta_imagen, ruta_miniatura) = (raiz.join("images").join(&nombre), raiz.join("thumbnails").join(&nombre));
    let nueva = !ruta_imagen.exists();
    if nueva {
        escribir(&ruta_imagen, &imagen)?;
    }
    if !ruta_miniatura.exists() {
        if let Err(e) = escribir(&ruta_miniatura, &miniatura) {
            if nueva {
                let _ = std::fs::remove_file(&ruta_imagen);
            }
            return Err(e);
        }
    }
    Ok(Guardada { imagen: format!("images/{nombre}"), miniatura: format!("thumbnails/{nombre}"), sha })
}

fn jpeg(imagen: &RgbaImage, calidad: u8) -> Result<Vec<u8>, ErrorImagen> {
    let rgb = DynamicImage::ImageRgba8(imagen.clone()).to_rgb8();
    let mut salida = Vec::new();
    JpegEncoder::new_with_quality(&mut salida, calidad).encode_image(&rgb).map_err(|_| ErrorImagen::Codificar)?;
    Ok(salida)
}

/// Por qué falló una descarga.
#[derive(Debug)]
pub enum FalloDescarga {
    /// La página respondió con este código (no 2xx).
    Estado(u16),
    /// No se pudo conectar o leer.
    Red(String),
}

/// Descarga una dirección http(s) con 20 s de espera como mucho.
pub fn descargar(url: &str) -> Result<Vec<u8>, FalloDescarga> {
    let agente = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).user_agent("Todo").build();
    let respuesta = match agente.get(url).call() {
        Ok(r) => r,
        Err(ureq::Error::Status(codigo, _)) => return Err(FalloDescarga::Estado(codigo)),
        Err(e) => return Err(FalloDescarga::Red(e.to_string())),
    };
    let mut datos = Vec::new();
    respuesta.into_reader().take(LIMITE).read_to_end(&mut datos).map_err(|e| FalloDescarga::Red(e.to_string()))?;
    Ok(datos)
}

/// `importImageFromUrl`: descarga la imagen y la guarda.
pub fn importar_de_internet(id: &str, url: &str) -> Result<Guardada, String> {
    let valida = url.starts_with("http://") || url.starts_with("https://");
    if !valida {
        return Err("La dirección de la imagen no es válida.".into());
    }
    let bytes = descargar(url).map_err(|f| match f {
        FalloDescarga::Estado(c) => format!("No se pudo descargar la imagen ({c})."),
        FalloDescarga::Red(e) => e,
    })?;
    importar(id, &bytes).map_err(|e| e.to_string())
}

/// Borra una imagen que ya no se usa, solo si es de la carpeta de Rust.
pub fn borrar(relativa: &str) {
    crate::imagenes::borrar(SECCION, relativa);
}

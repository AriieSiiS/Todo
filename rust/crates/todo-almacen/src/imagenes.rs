//! Imágenes de Hogar y Miniaturas (`household_asset_service.dart`).
//!
//! Se guardan en `Documents\Todo-rust\<sección>`; las de la app Flutter
//! solo se leen y nunca se borran.

use std::fs;

use image::imageops::{self, FilterType};

use crate::ropa_imagenes::{escalar, escribir, huella, id_seguro, png, reducir, ErrorImagen, Guardada};
use crate::rutas::carpeta_rust;

const LADO_MINIMO: u32 = 400;
const LADO_MAXIMO: u32 = 2000;
const MINIATURA: u32 = 640;

/// `importImageBytes`: la imagen (como mucho 2000 px) y una miniatura de 640
/// por el lado largo, en PNG.
pub fn importar(seccion: &str, id: &str, bytes: &[u8]) -> Result<Guardada, ErrorImagen> {
    let original = image::load_from_memory(bytes).map_err(|_| ErrorImagen::NoEsImagen)?.to_rgba8();
    if original.width() < LADO_MINIMO || original.height() < LADO_MINIMO {
        return Err(ErrorImagen::Pequena400);
    }
    let imagen = reducir(original, LADO_MAXIMO);
    let escala = f64::from(MINIATURA) / f64::from(imagen.width().max(imagen.height()));
    let miniatura = imageops::resize(&imagen, escalar(imagen.width(), escala), escalar(imagen.height(), escala), FilterType::Triangle);
    let (imagen, miniatura) = (png(&imagen)?, png(&miniatura)?);
    let sha = huella(&imagen);
    let nombre = format!("{}-{}.png", id_seguro(id), &sha[..12]);
    let raiz = carpeta_rust(seccion);
    let (ruta_imagen, ruta_miniatura) = (raiz.join("images").join(&nombre), raiz.join("thumbnails").join(&nombre));
    let nueva = !ruta_imagen.exists();
    if nueva {
        escribir(&ruta_imagen, &imagen)?;
    }
    if !ruta_miniatura.exists() {
        if let Err(e) = escribir(&ruta_miniatura, &miniatura) {
            if nueva {
                let _ = fs::remove_file(&ruta_imagen);
            }
            return Err(e);
        }
    }
    Ok(Guardada { imagen: format!("images/{nombre}"), miniatura: format!("thumbnails/{nombre}"), sha })
}

/// Borra un archivo que ya no se usa, solo si es de la carpeta de Rust.
pub fn borrar(seccion: &str, relativa: &str) {
    let relativa = relativa.trim().replace('\\', "/");
    if relativa.is_empty() || relativa.starts_with('/') || relativa.contains("..") {
        return;
    }
    let _ = fs::remove_file(carpeta_rust(seccion).join(relativa));
}

/// Ancho y alto de una imagen, leyendo solo su cabecera.
pub fn medidas(ruta: &std::path::Path) -> Option<(u32, u32)> {
    image::image_dimensions(ruta).ok()
}

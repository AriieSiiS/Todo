//! Imágenes y documentos de Hogar y Miniaturas (`household_asset_service.dart`).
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

/// `importPdf`: copia un PDF en `<carpeta>/<id>-<huella>.pdf` y devuelve
/// esa ruta relativa.
pub fn importar_pdf(seccion: &str, id: &str, carpeta: &str, bytes: &[u8]) -> Result<String, String> {
    if !bytes.starts_with(b"%PDF-") {
        return Err("El documento debe ser un PDF válido.".into());
    }
    let nombre = format!("{}-{}.pdf", id_seguro(id), &huella(bytes)[..12]);
    let ruta = carpeta_rust(seccion).join(carpeta).join(&nombre);
    if !ruta.exists() {
        escribir(&ruta, bytes).map_err(|e| e.to_string())?;
    }
    Ok(format!("{carpeta}/{nombre}"))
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

/// Imagen añadida a una nota (Archivo o Portapapeles): en Flutter se guarda
/// en base64 dentro de la nota; aquí se copia a `Todo-rust\notas\imagenes`
/// con su huella por nombre y la nota guarda la ruta (con `/`).
pub fn guardar_de_nota(bytes: &[u8]) -> Result<String, String> {
    let extension = match image::guess_format(bytes).map_err(|_| "El archivo seleccionado no es una imagen.".to_owned())? {
        image::ImageFormat::Png => "png",
        image::ImageFormat::Jpeg => "jpg",
        image::ImageFormat::Gif => "gif",
        image::ImageFormat::WebP => "webp",
        _ => return Err("El archivo seleccionado no es una imagen.".into()),
    };
    let ruta = carpeta_rust("notas").join("imagenes").join(format!("{}.{extension}", &huella(bytes)[..16]));
    if !ruta.exists() {
        escribir(&ruta, bytes).map_err(|e| e.to_string())?;
    }
    Ok(ruta.to_string_lossy().replace('\\', "/"))
}

/// `_copyLibraryCover`: copia una portada de Biblioteca (JPEG, PNG o WebP)
/// en `Todo-rust\library_covers\cover_<micros>.<ext>` y da su ruta.
pub fn guardar_portada(bytes: &[u8]) -> Result<std::path::PathBuf, String> {
    let extension = match bytes {
        [0xFF, 0xD8, 0xFF, ..] => "jpg",
        [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, ..] => "png",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "webp",
        _ => return Err("La imagen no es compatible.".into()),
    };
    let ruta = carpeta_rust("library_covers")
        .join(format!("cover_{}.{extension}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros())));
    escribir(&ruta, bytes).map_err(|e| e.to_string())?;
    Ok(ruta)
}

/// `_portadaDeTomo`: copia una portada con ese nombre solo si aún no está.
pub fn guardar_portada_con_nombre(bytes: &[u8], nombre: &str) -> Result<std::path::PathBuf, String> {
    let ruta = carpeta_rust("library_covers").join(nombre);
    if !ruta.exists() {
        escribir(&ruta, bytes).map_err(|e| e.to_string())?;
    }
    Ok(ruta)
}

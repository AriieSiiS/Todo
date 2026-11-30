//! Medianas en disco, en `%LOCALAPPDATA%\todo-rust\miniaturas` (no son
//! datos: se pueden borrar). De cada imagen grande se guarda una copia
//! mediana: leer y reducir el original (una portada PNG de 2000 px) cuesta
//! unos 50 ms; desde la mediana, unos 3. Si el original cambia (fecha o
//! tamaño), cambia el nombre de la copia y se vuelve a hacer.

use std::collections::hash_map::DefaultHasher;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};

/// Tamaño máximo de la mediana: basta para cualquier tarjeta o ficha, también
/// en el monitor al 133 %.
pub const MEDIANA: (u32, u32) = (480, 720);

fn carpeta() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("todo-rust").join("miniaturas"))
}

/// Nombre de la mediana de `ruta`, sin extensión; `None` si el original no
/// existe.
fn mediana(ruta: &Path) -> Option<PathBuf> {
    let datos = std::fs::metadata(ruta).ok()?;
    let mut h = DefaultHasher::new();
    (ruta, datos.modified().ok(), datos.len()).hash(&mut h);
    Some(carpeta()?.join(format!("{:016x}", h.finish())))
}

/// Las opacas se guardan en JPEG de calidad alta (unos 80 kB; en PNG, más
/// de 500) y las que tienen transparencia, en PNG.
const EXTENSIONES: [&str; 2] = ["jpg", "png"];

pub fn leer_mediana(ruta: &Path) -> Option<RgbaImage> {
    let base = mediana(ruta)?;
    EXTENSIONES.iter().find_map(|e| Some(image::open(base.with_extension(e)).ok()?.into_rgba8()))
}

pub fn hay_mediana(ruta: &Path) -> bool {
    mediana(ruta).is_some_and(|base| EXTENSIONES.iter().any(|e| base.with_extension(e).is_file()))
}

/// Se escribe en un temporal propio y se renombra, para no leer nunca una a
/// medias. Si falla, no pasa nada: se vuelve a hacer la próxima vez.
pub fn guardar_mediana(ruta: &Path, datos: &RgbaImage) {
    static TEMPORALES: AtomicUsize = AtomicUsize::new(0);
    let Some(base) = mediana(ruta) else { return };
    let Some(dir) = base.parent() else { return };
    let opaca = datos.pixels().all(|p| p.0[3] == 255);
    let destino = base.with_extension(if opaca { "jpg" } else { "png" });
    let temporal = base.with_extension(format!("{}.tmp", TEMPORALES.fetch_add(1, Ordering::Relaxed)));
    let escrita = std::fs::create_dir_all(dir).is_ok() && File::create(&temporal).ok().is_some_and(|f| escribir(f, datos, opaca));
    if !escrita || std::fs::rename(&temporal, destino).is_err() {
        let _ = std::fs::remove_file(&temporal);
    }
}

fn escribir(archivo: File, datos: &RgbaImage, opaca: bool) -> bool {
    let salida = BufWriter::new(archivo);
    let (ancho, alto) = datos.dimensions();
    if opaca {
        let rgb = DynamicImage::ImageRgba8(datos.clone()).into_rgb8();
        JpegEncoder::new_with_quality(salida, 95).write_image(&rgb, ancho, alto, ExtendedColorType::Rgb8).is_ok()
    } else {
        PngEncoder::new_with_quality(salida, CompressionType::Fast, FilterType::Adaptive).write_image(datos, ancho, alto, ExtendedColorType::Rgba8).is_ok()
    }
}

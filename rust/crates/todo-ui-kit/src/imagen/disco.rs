//! Copia en disco de las imágenes ya reducidas: la siguiente vez que se
//! abre la app no hay que leer y reducir el original (una portada PNG grande
//! tarda unos 100 ms; su copia reducida, uno o dos). Si el original cambia
//! (fecha o tamaño), cambia el nombre de la copia y se vuelve a reducir.

use std::collections::hash_map::DefaultHasher;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder, RgbaImage};

use super::Pedido;

/// `%LOCALAPPDATA%\todo-rust\miniaturas` (no es un dato: se puede borrar).
fn carpeta() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("todo-rust").join("miniaturas"))
}

/// Copia de un pedido, sin extensión; `None` si el original no existe.
pub fn copia(p: &Pedido) -> Option<PathBuf> {
    let datos = std::fs::metadata(&p.ruta).ok()?;
    let mut h = DefaultHasher::new();
    (p, datos.modified().ok(), datos.len()).hash(&mut h);
    Some(carpeta()?.join(format!("{:016x}", h.finish())))
}

/// El nombre dice si la imagen se guardó entera (era más pequeña que el
/// hueco) o reducida.
fn archivo(copia: &Path, entera: bool) -> PathBuf {
    copia.with_extension(if entera { "e.png" } else { "png" })
}

/// Los píxeles (RGBA) y si está entera.
pub fn leer(copia: &PathBuf) -> Option<(RgbaImage, bool)> {
    [false, true].into_iter().find_map(|entera| Some((image::open(archivo(copia, entera)).ok()?.into_rgba8(), entera)))
}

/// Se guarda en un temporal y se renombra, para no leer nunca una a medias.
/// Si falla, no pasa nada: se vuelve a reducir la próxima vez.
pub fn guardar(copia: &PathBuf, datos: &RgbaImage, entera: bool) {
    let Some(dir) = copia.parent() else { return };
    let temporal = copia.with_extension("tmp");
    let escrita = std::fs::create_dir_all(dir).is_ok()
        && File::create(&temporal).ok().is_some_and(|f| {
            PngEncoder::new_with_quality(BufWriter::new(f), CompressionType::Fast, FilterType::Adaptive)
                .write_image(datos, datos.width(), datos.height(), ExtendedColorType::Rgba8)
                .is_ok()
        });
    if escrita {
        let _ = std::fs::rename(&temporal, archivo(copia, entera));
    }
}

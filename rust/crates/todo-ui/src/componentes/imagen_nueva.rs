//! Imagen nueva elegida en el selector de archivos o pegada del
//! portapapeles (Ropa, Hogar y Notas).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::{img, prelude::*, AnyElement, App, AsyncApp, ClipboardEntry, Image, ImageFormat, ObjectFit, PathPromptOptions, StyledImage};
use todo_ui_kit::Tema;

use crate::pantallas::ropa::imagen::{en_hueco, no_disponible};

/// Imagen elegida o pegada que todavía no se ha guardado.
#[derive(Clone)]
pub struct Nueva {
    pub bytes: Arc<Vec<u8>>,
    pub vista: Arc<Image>,
}

impl Nueva {
    /// `None` si los bytes no son PNG, JPEG, WebP ni GIF.
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        let formato = formato(&bytes)?;
        let bytes = Arc::new(bytes);
        Some(Self { vista: Arc::new(Image::from_bytes(formato, bytes.to_vec())), bytes })
    }

    pub fn dibujar(&self, tema: &Tema) -> AnyElement {
        let reserva = *tema;
        en_hueco(img(self.vista.clone()).object_fit(ObjectFit::Contain).with_fallback(move || no_disponible(&reserva).into_any_element())).into_any_element()
    }
}

fn formato(bytes: &[u8]) -> Option<ImageFormat> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some(ImageFormat::Png),
        [0xFF, 0xD8, ..] => Some(ImageFormat::Jpeg),
        [b'G', b'I', b'F', b'8', ..] => Some(ImageFormat::Gif),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(ImageFormat::Webp),
        _ => None,
    }
}

/// Imagen del portapapeles (`readClipboardImage`): una imagen copiada o un
/// archivo de imagen copiado desde el explorador.
pub fn del_portapapeles(cx: &App) -> Result<Nueva, &'static str> {
    let Some(item) = cx.read_from_clipboard() else {
        return Err("El portapapeles no contiene una imagen.");
    };
    for entrada in item.into_entries() {
        let bytes = match entrada {
            ClipboardEntry::Image(imagen) => Some(imagen.bytes().to_vec()),
            ClipboardEntry::ExternalPaths(rutas) => rutas.paths().iter().find(|r| es_imagen(r)).and_then(|r| std::fs::read(r).ok()),
            ClipboardEntry::String(texto) => {
                let ruta = PathBuf::from(texto.text().trim().trim_matches('"'));
                es_imagen(&ruta).then(|| std::fs::read(&ruta).ok()).flatten()
            }
        };
        if let Some(nueva) = bytes.and_then(Nueva::new) {
            return Ok(nueva);
        }
    }
    Err("El portapapeles no contiene una imagen.")
}

fn es_imagen(ruta: &Path) -> bool {
    let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
    ["jpg", "jpeg", "png", "webp", "gif"].contains(&extension.as_str())
}

/// Abre el selector de archivos y devuelve la imagen elegida (PNG, JPEG o WebP).
pub async fn elegir(cx: &mut AsyncApp) -> Option<Result<Nueva, &'static str>> {
    let opciones = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
    let ruta = cx.update(|cx| cx.prompt_for_paths(opciones)).await.ok()?.ok()??.into_iter().next()?;
    let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
    if !["png", "jpg", "jpeg", "webp"].contains(&extension.as_str()) {
        return Some(Err("El archivo seleccionado no es una imagen."));
    }
    Some(std::fs::read(&ruta).ok().and_then(Nueva::new).ok_or("El archivo seleccionado no es una imagen."))
}

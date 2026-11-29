//! Bloque de imagen: una ruta del disco o la imagen entera en base64 (así
//! guardaba Flutter las que se elegían de archivo o del portapapeles).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::{div, img, prelude::*, px, AnyElement, Image, ImageFormat, ObjectFit};

use crate::icono::Icono;
use crate::iconos as i;
use crate::texto::Texto;
use crate::Tema;

thread_local! {
    static DESCODIFICADAS: RefCell<HashMap<u64, Option<Arc<Image>>>> = RefCell::new(HashMap::new());
}

pub(super) fn bloque(fuente: &str, tema: &Tema) -> AnyElement {
    let dibujo = if fuente.starts_with("http://") || fuente.starts_with("https://") {
        None
    } else if let Some(imagen) = de_base64(fuente) {
        Some(img(imagen).size_full().object_fit(AJUSTE).into_any_element())
    } else {
        Some(crate::imagen::nitida(PathBuf::from(fuente)).object_fit(AJUSTE).into_any_element())
    };
    match dibujo {
        Some(d) => div().w_full().h(px(320.0)).flex().justify_center().child(div().size_full().child(d)).into_any_element(),
        None => div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(Icono::new(i::IMAGE_OUTLINED, tema.texto_suave).tam(20.0))
            .child(Texto::cuerpo(fuente.to_owned(), tema.texto_suave).una_linea())
            .into_any_element(),
    }
}

/// Ajuste de la imagen dentro del hueco.
const AJUSTE: ObjectFit = ObjectFit::Contain;

fn clave(texto: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    texto.len().hash(&mut h);
    texto.as_bytes().iter().take(256).collect::<Vec<_>>().hash(&mut h);
    texto.as_bytes().iter().rev().take(256).collect::<Vec<_>>().hash(&mut h);
    h.finish()
}

fn de_base64(texto: &str) -> Option<Arc<Image>> {
    // Las rutas llevan «.», «:» o «\\»; el base64 no.
    let parece = texto.starts_with("data:") || (texto.len() > 200 && !texto.contains(['\\', ':', '.']));
    if !parece {
        return None;
    }
    DESCODIFICADAS.with(|c| {
        c.borrow_mut()
            .entry(clave(texto))
            .or_insert_with(|| {
                let datos = texto.split_once("base64,").map_or(texto, |(_, d)| d);
                let bytes = descodificar(datos)?;
                Some(Arc::new(Image::from_bytes(formato(&bytes), bytes)))
            })
            .clone()
    })
}

fn formato(bytes: &[u8]) -> ImageFormat {
    match bytes {
        [0x89, b'P', ..] => ImageFormat::Png,
        [0xFF, 0xD8, ..] => ImageFormat::Jpeg,
        [b'G', b'I', b'F', ..] => ImageFormat::Gif,
        [b'R', b'I', b'F', b'F', ..] => ImageFormat::Webp,
        [b'B', b'M', ..] => ImageFormat::Bmp,
        _ => ImageFormat::Png,
    }
}

/// Base64 estándar (con o sin relleno); `None` si no lo es.
fn descodificar(texto: &str) -> Option<Vec<u8>> {
    let valor = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let limpio: Vec<u8> = texto.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').collect();
    let mut salida = Vec::with_capacity(limpio.len() * 3 / 4);
    for trozo in limpio.chunks(4) {
        let mut n = 0u32;
        for (k, c) in trozo.iter().enumerate() {
            n |= valor(*c)? << (18 - 6 * k);
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        salida.extend_from_slice(&bytes[..trozo.len().saturating_sub(1)]);
    }
    Some(salida)
}

#[cfg(test)]
mod pruebas {
    use super::descodificar;

    #[test]
    fn base64() {
        assert_eq!(descodificar("aG9sYQ==").unwrap(), b"hola");
        assert_eq!(descodificar("aG9sYSE").unwrap(), b"hola!");
        assert!(descodificar("no válido").is_none());
    }
}

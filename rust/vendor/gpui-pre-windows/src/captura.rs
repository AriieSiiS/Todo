//! Todo: fotogramas de una ventana sin presentarlos, para exportar el
//! Wrapped a imágenes y a vídeo (GPUI no dibuja fuera de pantalla).
//!
//! La ventana se registra como «de exportación» (puede ser más grande que
//! la pantalla y suele estar oculta). `pedir` fuerza un fotograma y, en
//! lugar de presentarlo, el renderizador lo copia a memoria; `tomar` lo
//! devuelve cuando está.

use std::cell::RefCell;
use std::collections::HashMap;

use raw_window_handle as rwh;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

use windows::Win32::UI::WindowsAndMessaging::WM_USER;

/// Pide dibujar ya un fotograma de la ventana.
pub(crate) const WM_CAPTURA: u32 = WM_USER + 50;

enum Estado {
    Libre,
    Pedida,
    Lista(Result<image::RgbaImage, String>),
}

thread_local! {
    static VENTANAS: RefCell<HashMap<isize, Estado>> = RefCell::default();
}

fn clave(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

/// El identificador de una ventana de GPUI.
pub fn hwnd_de(ventana: &impl rwh::HasWindowHandle) -> Option<isize> {
    match ventana.window_handle().ok()?.as_raw() {
        rwh::RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

pub fn registrar(hwnd: isize) {
    VENTANAS.with_borrow_mut(|v| v.insert(hwnd, Estado::Libre));
}

pub fn olvidar(hwnd: isize) {
    VENTANAS.with_borrow_mut(|v| v.remove(&hwnd));
}

/// La olvida y la cierra (sin necesitar el contexto de la app).
pub fn cerrar(hwnd: isize) {
    olvidar(hwnd);
    unsafe {
        let _ = PostMessageW(Some(HWND(hwnd as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

pub(crate) fn es_de_exportacion(hwnd: HWND) -> bool {
    VENTANAS.with_borrow(|v| v.contains_key(&clave(hwnd)))
}

/// Pide el siguiente fotograma de la ventana. `false` si no está registrada.
pub fn pedir(hwnd: isize) -> bool {
    let registrada = VENTANAS.with_borrow_mut(|v| match v.get_mut(&hwnd) {
        Some(e) => {
            *e = Estado::Pedida;
            true
        }
        None => false,
    });
    registrada && unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_CAPTURA, WPARAM(0), LPARAM(0)).is_ok() }
}

pub(crate) fn pedida(hwnd: HWND) -> bool {
    VENTANAS.with_borrow(|v| matches!(v.get(&clave(hwnd)), Some(Estado::Pedida)))
}

pub(crate) fn guardar(hwnd: HWND, imagen: anyhow::Result<image::RgbaImage>) {
    VENTANAS.with_borrow_mut(|v| {
        if let Some(e) = v.get_mut(&clave(hwnd)) {
            *e = Estado::Lista(imagen.map_err(|e| e.to_string()));
        }
    });
}

/// El fotograma pedido, si ya se dibujó.
pub fn tomar(hwnd: isize) -> Option<Result<image::RgbaImage, String>> {
    VENTANAS.with_borrow_mut(|v| {
        let e = v.get_mut(&hwnd)?;
        match std::mem::replace(e, Estado::Libre) {
            Estado::Lista(r) => Some(r),
            otro => {
                *e = otro;
                None
            }
        }
    })
}

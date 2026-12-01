//! Todo: fotogramas de una ventana sin presentarlos, para exportar el
//! Wrapped a imágenes y a vídeo (GPUI no dibuja fuera de pantalla).
//!
//! La ventana se registra como «de exportación» (puede ser más grande que
//! la pantalla y suele estar oculta). `pedir` fuerza un fotograma y, en
//! lugar de presentarlo, el renderizador lo copia a memoria; `tomar` lo
//! devuelve cuando está.
//!
//! Para comprobar pantallas sin tocar la de verdad, a estas ventanas también
//! se les pueden mandar clics, la rueda y teclas (`raton`, `rueda`, `tecla`,
//! `caracter`); no capturan el ratón real ni siguen su salida.

use std::cell::RefCell;
use std::collections::HashMap;

use raw_window_handle as rwh;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    PostMessageW, WM_CHAR, WM_CLOSE, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_RBUTTONDOWN, WM_RBUTTONUP,
};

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

/// Coordenadas de cliente en un `LPARAM`.
fn punto(x: i32, y: i32) -> LPARAM {
    LPARAM((((y as u32 & 0xFFFF) << 16) | (x as u32 & 0xFFFF)) as isize)
}

fn mandar(hwnd: isize, mensaje: u32, wparam: usize, lparam: LPARAM) {
    unsafe {
        let _ = PostMessageW(Some(HWND(hwnd as _)), mensaje, WPARAM(wparam), lparam);
    }
}

/// Qué hace el ratón en el punto (píxeles reales de la ventana).
pub enum Raton {
    Mover,
    Clic,
    ClicDerecho,
}

pub fn raton(hwnd: isize, accion: Raton, x: i32, y: i32) {
    let p = punto(x, y);
    mandar(hwnd, WM_MOUSEMOVE, 0, p);
    match accion {
        Raton::Mover => {}
        Raton::Clic => {
            mandar(hwnd, WM_LBUTTONDOWN, 0x0001, p);
            mandar(hwnd, WM_LBUTTONUP, 0, p);
        }
        Raton::ClicDerecho => {
            mandar(hwnd, WM_RBUTTONDOWN, 0x0002, p);
            mandar(hwnd, WM_RBUTTONUP, 0, p);
        }
    }
}

/// Rueda en el punto: `delta` en múltiplos de 120 (negativo baja). La
/// ventana oculta está en (0, 0), así que la pantalla y el cliente coinciden.
pub fn rueda(hwnd: isize, x: i32, y: i32, delta: i16) {
    mandar(hwnd, WM_MOUSEMOVE, 0, punto(x, y));
    mandar(hwnd, WM_MOUSEWHEEL, (delta as u16 as usize) << 16, punto(x, y));
}

/// Pulsa y suelta una tecla virtual (p. ej. 0x1B, Esc).
pub fn tecla(hwnd: isize, virtual_: u16) {
    mandar(hwnd, WM_KEYDOWN, virtual_ as usize, LPARAM(1));
    mandar(hwnd, WM_KEYUP, virtual_ as usize, LPARAM((0xC000_0001_u32) as isize));
}

/// Escribe un carácter como si se tecleara.
pub fn caracter(hwnd: isize, c: char) {
    let mut unidades = [0u16; 2];
    for u in c.encode_utf16(&mut unidades) {
        mandar(hwnd, WM_CHAR, *u as usize, LPARAM(1));
    }
}

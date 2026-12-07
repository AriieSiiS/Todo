//! Selección y copia de texto sin convertirlo en un campo editable.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::{
    div, prelude::*, App, ClipboardItem, CursorStyle, ElementId, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, Window,
};

use super::{elemento::ElementoTexto, Texto};

#[derive(Default)]
pub(super) struct Seleccion {
    texto: String,
    ancla: usize,
    extremo: usize,
    arrastrando: bool,
    pub(super) filas: Vec<Fila>,
}

pub(super) struct Fila {
    pub(super) arriba: f32,
    pub(super) alto: f32,
    pub(super) puntos: Vec<(f32, usize)>,
}

impl Seleccion {
    pub(super) fn rango(&self) -> Range<usize> {
        self.ancla.min(self.extremo)..self.ancla.max(self.extremo)
    }

    fn indice(&self, posicion: Point<Pixels>) -> Option<usize> {
        let y = f32::from(posicion.y);
        let x = f32::from(posicion.x);
        let fila = self.filas.iter().find(|f| y < f.arriba + f.alto).or_else(|| self.filas.last())?;
        fila.puntos.iter().min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs())).map(|p| p.1)
    }

    /// Clic: una vez coloca el cursor y empieza a arrastrar; dos veces selecciona todo.
    fn pulsar(&mut self, ev: &MouseDownEvent) -> bool {
        let Some(indice) = self.indice(ev.position) else { return false };
        let doble = ev.click_count >= 2;
        self.ancla = if doble { 0 } else { indice };
        self.extremo = if doble { self.texto.len() } else { indice };
        self.arrastrando = !doble;
        true
    }

    fn arrastrar(&mut self, ev: &MouseMoveEvent) -> bool {
        if ev.pressed_button != Some(MouseButton::Left) || !self.arrastrando {
            return false;
        }
        let Some(indice) = self.indice(ev.position) else { return false };
        self.extremo = indice;
        true
    }

    /// Ctrl+A selecciona todo y Ctrl+C copia la selección.
    fn atajo(&mut self, ev: &KeyDownEvent, cx: &mut App) -> bool {
        let tecla = &ev.keystroke;
        if !(tecla.modifiers.control || tecla.modifiers.platform) {
            return false;
        }
        match tecla.key.as_str() {
            "a" => {
                self.ancla = 0;
                self.extremo = self.texto.len();
            }
            "c" => {
                let rango = self.rango();
                if !rango.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.texto[rango].to_owned()));
                }
            }
            _ => return false,
        }
        true
    }
}

struct Estado {
    foco: FocusHandle,
    seleccion: Rc<RefCell<Seleccion>>,
}

#[derive(IntoElement)]
pub(super) struct Seleccionable {
    id: ElementId,
    texto: Texto,
}

impl Seleccionable {
    pub(super) fn new(id: ElementId, texto: Texto) -> Self {
        Self { id, texto }
    }
}

impl Seleccionable {
    /// Foco y selección guardados entre fotogramas; la selección se vacía si cambia el texto.
    fn estado(&self, window: &mut Window, cx: &mut App) -> (FocusHandle, Rc<RefCell<Seleccion>>) {
        let estado = window.use_keyed_state(self.id.clone(), cx, |_, cx| Estado { foco: cx.focus_handle(), seleccion: Rc::default() });
        let estado = estado.read(cx);
        let seleccion = estado.seleccion.clone();
        if seleccion.borrow().texto != self.texto.contenido.as_ref() {
            *seleccion.borrow_mut() = Seleccion { texto: self.texto.contenido.to_string(), ..Seleccion::default() };
        }
        (estado.foco.clone(), seleccion)
    }
}

impl RenderOnce for Seleccionable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (foco, seleccion) = self.estado(window, cx);
        let elemento = ElementoTexto::con_seleccion(self.texto, seleccion.clone(), foco.clone());
        div()
            .id(self.id)
            .track_focus(&foco)
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(MouseButton::Left, {
                let seleccion = seleccion.clone();
                move |ev: &MouseDownEvent, window, cx| {
                    if seleccion.borrow_mut().pulsar(ev) {
                        window.focus(&foco, cx);
                        cx.stop_propagation();
                        window.refresh();
                    }
                }
            })
            .on_mouse_move({
                let seleccion = seleccion.clone();
                move |ev: &MouseMoveEvent, window, _| {
                    if seleccion.borrow_mut().arrastrar(ev) {
                        window.refresh();
                    }
                }
            })
            .on_mouse_up(MouseButton::Left, {
                let seleccion = seleccion.clone();
                move |_: &MouseUpEvent, _, cx| {
                    seleccion.borrow_mut().arrastrando = false;
                    cx.stop_propagation();
                }
            })
            .on_click(|_, _, cx| cx.stop_propagation())
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if seleccion.borrow_mut().atajo(ev, cx) {
                    window.refresh();
                    cx.stop_propagation();
                }
            })
            .child(elemento)
    }
}

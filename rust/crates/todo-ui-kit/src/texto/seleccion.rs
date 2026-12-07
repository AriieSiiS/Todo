//! Selección y copia de texto sin convertirlo en un campo editable.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::{div, prelude::*, App, ClipboardItem, CursorStyle, ElementId, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window};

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

impl RenderOnce for Seleccionable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let estado = window.use_keyed_state(self.id.clone(), cx, |_, cx| Estado {
            foco: cx.focus_handle(),
            seleccion: Rc::default(),
        });
        let estado = estado.read(cx);
        let foco = estado.foco.clone();
        let seleccion = estado.seleccion.clone();
        if seleccion.borrow().texto != self.texto.contenido.as_ref() {
            *seleccion.borrow_mut() = Seleccion { texto: self.texto.contenido.to_string(), ..Seleccion::default() };
        }
        let elemento = ElementoTexto::con_seleccion(self.texto, seleccion.clone(), foco.clone());
        div().id(self.id).track_focus(&foco).cursor(CursorStyle::IBeam)
            .on_mouse_down(MouseButton::Left, {
                let seleccion = seleccion.clone();
                move |ev: &MouseDownEvent, window, cx| {
                    let mut s = seleccion.borrow_mut();
                    if let Some(indice) = s.indice(ev.position) {
                        window.focus(&foco, cx);
                        s.ancla = if ev.click_count >= 2 { 0 } else { indice };
                        s.extremo = if ev.click_count >= 2 { s.texto.len() } else { indice };
                        s.arrastrando = ev.click_count < 2;
                        cx.stop_propagation();
                        window.refresh();
                    }
                }
            })
            .on_mouse_move({
                let seleccion = seleccion.clone();
                move |ev: &MouseMoveEvent, window, _| {
                    let mut s = seleccion.borrow_mut();
                    if ev.pressed_button == Some(MouseButton::Left) && s.arrastrando {
                        if let Some(indice) = s.indice(ev.position) {
                            s.extremo = indice;
                            window.refresh();
                        }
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
                let tecla = &ev.keystroke;
                let mut s = seleccion.borrow_mut();
                if tecla.modifiers.control || tecla.modifiers.platform {
                    match tecla.key.as_str() {
                        "a" => {
                            s.ancla = 0;
                            s.extremo = s.texto.len();
                            window.refresh();
                        }
                        "c" => {
                            let rango = s.rango();
                            if !rango.is_empty() {
                                cx.write_to_clipboard(ClipboardItem::new_string(s.texto[rango].to_owned()));
                            }
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                }
            })
            .child(elemento)
    }
}

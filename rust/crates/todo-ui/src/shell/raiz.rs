//! Vista raíz: fondo degradado, barra lateral y página actual
//! (`AppShell` en `shell_chrome.dart`).

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, px, AppContext, Context, Entity, FocusHandle, KeyDownEvent, Window};
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::Tema;

use crate::datos::Datos;
use crate::editores::nota::{EditorNota, Forma};
use crate::editores::Cerrar;
use crate::pantallas::Pantallas;
use crate::shell::barra_lateral::BarraLateral;
use crate::wrapped::AvisoWrapped;

pub struct Raiz {
    datos: Entity<Datos>,
    pantallas: Pantallas,
    barra: Entity<BarraLateral>,
    /// Foco de reserva: si nada lo tiene, lo tiene la raíz y las teclas
    /// globales (F11, Esc) siguen llegando.
    foco: FocusHandle,
    /// «Nueva nota» de Ctrl+Mayús+N (`_captureQuickNote`).
    nota_rapida: Option<Entity<EditorNota>>,
    /// Tarjeta de «Tu Wrapped está listo».
    aviso_wrapped: Entity<AvisoWrapped>,
}

impl Raiz {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let barra = cx.new(|cx| BarraLateral::new(datos.clone(), cx));
        let aviso_wrapped = cx.new(|cx| AvisoWrapped::new(datos.clone(), cx));
        Self { datos, pantallas: Pantallas::default(), barra, foco: cx.focus_handle(), nota_rapida: None, aviso_wrapped }
    }
}

impl Render for Raiz {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = self.preparar(window, cx);
        let seccion = self.datos.read(cx).espacio.seccion();
        let pagina = self.pantallas.vista(seccion, &self.datos, window, cx);
        div()
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|r, ev: &KeyDownEvent, window, cx| {
                let k = &ev.keystroke;
                if k.key == "n" && k.modifiers.control && k.modifiers.shift {
                    r.nota_rapida(window, cx);
                } else {
                    teclas_globales(ev, window, cx);
                }
            }))
            .size_full()
            .relative()
            .flex()
            .flex_row()
            .bg(linear_gradient(135.0, linear_color_stop(tema.fondo_inicio, 0.0), linear_color_stop(tema.fondo_fin, 1.0)))
            .font_family(todo_ui_kit::fuentes::SANS)
            .child(self.barra.clone())
            .child(
                div().flex_1().min_w_0().h_full().pt(px(20.0)).pr(px(20.0)).pb(px(36.0)).pl(px(20.0)).child(
                    div()
                        .size_full()
                        .bg(tema.superficie_pagina)
                        .rounded(px(30.0))
                        .relative()
                        .overflow_hidden()
                        .child(borde_de_color(tema.borde_pagina, 30.0))
                        .child(pagina),
                ),
            )
            .child(self.aviso_wrapped.clone())
            .children(self.nota_rapida.clone())
    }
}

impl Raiz {
    /// Devuelve el foco si se perdió y pone el tema (claro u oscuro) que toca.
    fn preparar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Tema {
        if window.focused(cx).is_none() {
            let foco = self.foco.clone();
            window.defer(cx, move |window, cx| window.focus(&foco, cx));
        }
        todo_ui_kit::dialogo::olvidar_escapes(cx);
        let tema = Tema::segun(self.datos.read(cx).espacio.estado.modo_oscuro);
        if cx.try_global::<Tema>() != Some(&tema) {
            cx.set_global(tema);
        }
        tema
    }

    /// Una sola a la vez, como `_quickCaptureOpen`.
    fn nota_rapida(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.nota_rapida.is_some() {
            return;
        }
        let editor = cx.new(|cx| EditorNota::new(self.datos.clone(), None, Forma::Dialogo, window, cx));
        cx.subscribe(&editor, |r, _, _: &Cerrar, cx| {
            r.nota_rapida = None;
            cx.notify();
        })
        .detach();
        self.nota_rapida = Some(editor);
        cx.notify();
    }
}

/// Atajos de `AppShell`: F11 cambia a pantalla completa y Esc cierra el
/// diálogo abierto o, si no hay, deja la pantalla completa. Los editores que
/// usan Esc paran el evento antes de que llegue aquí.
fn teclas_globales(ev: &KeyDownEvent, window: &mut Window, cx: &mut gpui_kit::App) {
    match ev.keystroke.key.as_str() {
        "f11" => window.toggle_fullscreen(),
        "escape" if todo_ui_kit::dialogo::escape(window, cx) => {}
        "escape" if window.is_fullscreen() => window.toggle_fullscreen(),
        _ => {}
    }
}

//! Dibujo del editor de notas: el marco del diálogo (900 de ancho, radio
//! 28) o el del panel (`_SurfaceCard`), y las filas que comparten.

use gpui_kit::{anchored, deferred, div, point, prelude::*, px, AnyElement, Context, Div, KeyDownEvent, MouseButton, Rgba, SharedString, Window};
use todo_ui_kit::icono::{Icono, Simbolo};
use todo_ui_kit::superficie::{borde_de_color, divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, marco, Tema};

use super::barra::{self, con_menu};
use super::{EditorNota, Encima, Forma, MenuNota};
use crate::editores::piezas;

/// Borde de la caja del diálogo y de sus piezas.
const BORDE_DIALOGO: u32 = 0xFFE2_D5C4;

/// Medidas de la fila del título: lado y radio de la caja del emoji y su tamaño.
struct Medidas {
    lado: f32,
    radio: f32,
    emoji: f32,
    borde: Rgba,
}

impl EditorNota {
    fn medidas(&self, tema: &Tema) -> Medidas {
        match self.forma {
            Forma::Dialogo => Medidas { lado: 58.0, radio: 18.0, emoji: 24.0, borde: argb(BORDE_DIALOGO) },
            Forma::Panel => Medidas { lado: 54.0, radio: 16.0, emoji: 23.0, borde: tema.borde_panel },
        }
    }

    fn fila_titulo(&self, tema: &Tema, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let m = self.medidas(tema);
        let simbolo = if self.emoji.is_empty() { "＋".to_owned() } else { self.emoji.clone() };
        let caja = div()
            .id("emoji-nota")
            .relative()
            .size(px(m.lado))
            .rounded(px(m.radio))
            .bg(tema.panel_alt)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .child(borde_de_color(m.borde, m.radio))
            .child(Texto::new(simbolo, tema.texto_fuerte).tam(m.emoji).alto(1.2).una_linea());
        let enfocado = self.titulo.read(cx).enfocado(window);
        let icono = if self.fijada { i::PUSH_PIN_ROUNDED } else { i::PUSH_PIN_OUTLINED };
        let fijar = div()
            .id("fijar-nota-editor")
            .size(px(40.0))
            .flex_none()
            .rounded_full()
            .bg(tema.m3_tonal)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .child(Icono::new(icono, tema.m3_sobre_tonal))
            .on_click(cx.listener(|e, _, _, cx| {
                e.fijada = !e.fijada;
                cx.notify();
            }));
        div()
            .flex()
            .flex_none()
            .items_center()
            .child(con_menu(caja, MenuNota::Emoji, cx))
            .child(div().w(px(12.0)).flex_none())
            .child(div().flex_1().min_w_0().child(marco::campo(tema, enfocado, None, self.titulo.clone(), None)))
            .child(div().w(px(10.0)).flex_none())
            .child(fijar)
    }

    fn fila_categorias(&self, tema: &Tema, cx: &Context<Self>) -> impl IntoElement {
        let espacio = &self.datos.read(cx).espacio;
        let chips = espacio.estado.categorias.iter().filter(|c| self.categorias.contains(&c.id)).map(|c| {
            let id = c.id.clone();
            let icono = Simbolo::guardado(c.icono, i::LABEL_ROUNDED).codigo;
            let quitar = cx.listener(move |e: &mut EditorNota, _, _, cx| e.quitar_categoria(&id, cx));
            chip::entrada_de_color(SharedString::from(format!("cat-editor-{}", c.id)), c.nombre.clone(), (icono, argb(c.color)), tema, move |ev, w, cx| {
                quitar(ev, w, cx)
            })
            .into_any_element()
        });
        let anadir =
            chip::accion("anadir-categoria-nota", "Añadir categoría", i::ADD_ROUNDED, tema).on_click(cx.listener(|e, _, _, cx| e.pedir_categorias(cx)));
        div()
            .flex()
            .flex_none()
            .items_center()
            .child(Texto::cuerpo("Categorías", tema.texto_suave))
            .child(div().w(px(12.0)).flex_none())
            .child(div().flex_1().min_w_0().flex().flex_wrap().gap(px(8.0)).children(chips).child(anadir))
    }

    fn caja_editor(&self, tema: &Tema) -> impl IntoElement {
        let borde = self.medidas(tema).borde;
        div().relative().flex_1().min_h_0().bg(tema.panel).rounded(px(18.0)).overflow_hidden().child(self.cuerpo.clone()).child(borde_de_color(borde, 18.0))
    }

    fn botones(&self, tema: &Tema, cx: &Context<Self>) -> impl IntoElement {
        let texto = if self.nota.is_some() { "Guardar cambios" } else { "Guardar nota" };
        let cancelar =
            boton::contorno("cancelar-nota", tema).child(boton::etiqueta("Cancelar", tema.texto_fuerte)).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
        let guardar = boton::relleno_con_icono("guardar-nota", i::SAVE_OUTLINED, texto, tema).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        div().flex().flex_none().justify_end().child(cancelar).child(div().w(px(12.0))).child(guardar)
    }

    /// Lo común a los dos marcos, de la fila del título a la caja del texto.
    fn cuerpo_comun(&self, separacion: f32, tema: &Tema, window: &Window, cx: &Context<Self>) -> [AnyElement; 7] {
        [
            self.fila_titulo(tema, window, cx).into_any_element(),
            div().h(px(separacion)).flex_none().into_any_element(),
            self.fila_categorias(tema, cx).into_any_element(),
            div().h(px(12.0)).flex_none().into_any_element(),
            barra::barra(self, tema, cx).into_any_element(),
            div().h(px(8.0)).flex_none().into_any_element(),
            self.caja_editor(tema).into_any_element(),
        ]
    }

    fn cabecera_dialogo(&self, tema: &Tema, cx: &Context<Self>) -> impl IntoElement {
        let (titulo, nueva) = match self.nota {
            Some(_) => ("Editar nota", false),
            None => ("Nueva nota", true),
        };
        let textos = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(Texto::titular(titulo, tema.texto_fuerte))
            .child(div().h(px(6.0)))
            .child(Texto::cuerpo("Escribe libremente. Puedes decidir qué hacer con ella más adelante.", tema.texto_suave));
        let plantillas = nueva.then(|| {
            let tinta = tema.texto_fuerte;
            let boton = div()
                .id("plantillas-nota")
                .p(px(12.0))
                .flex()
                .items_center()
                .rounded(px(8.0))
                .cursor_pointer()
                .hover(move |s| s.bg(con_alfa(tinta, 0.08)))
                .child(Icono::new(i::AUTO_AWESOME_OUTLINED, tinta).tam(18.0))
                .child(div().w(px(6.0)))
                .child(Texto::cuerpo("Plantillas", tinta).una_linea());
            con_menu(boton, MenuNota::Plantillas, cx)
        });
        let cerrar = piezas::boton_cerrar("cerrar-nota", tema).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
        div().flex().flex_none().items_start().child(textos).children(plantillas).child(cerrar)
    }

    fn dialogo(&self, tema: &Tema, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let ventana = window.viewport_size();
        let ancho = (f32::from(ventana.width) - 64.0).min(900.0);
        let alto = (f32::from(ventana.height) - 44.0).clamp(360.0, 720.0);
        let panel = div()
            .id("editor-nota")
            .w(px(ancho))
            .h(px(alto))
            // 26/24/28 de Flutter menos el borde, que aquí ocupa sitio.
            .pt(px(25.0))
            .pb(px(23.0))
            .px(px(27.0))
            .bg(tema.panel)
            .border_1()
            .border_color(argb(BORDE_DIALOGO))
            .rounded(px(28.0))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .flex()
            .flex_col()
            .child(self.cabecera_dialogo(tema, cx))
            .child(div().h(px(18.0)).flex_none())
            .children(self.cuerpo_comun(12.0, tema, window, cx))
            .child(div().h(px(22.0)).flex_none())
            .child(divisor(tema))
            .child(div().h(px(20.0)).flex_none())
            .child(self.botones(tema, cx));
        self.con_barrera(panel, window, cx)
    }

    /// Fondo oscuro a toda la ventana: un clic fuera cierra y Esc pasa por `escape`.
    fn con_barrera(&self, panel: impl IntoElement, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let ventana = window.viewport_size();
        let barrera = div()
            .id("barrera-nota")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    e.escape(cx);
                }
            }))
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), 0.30))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|e, _, _, cx| e.cerrar(cx)))
            .child(panel);
        deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(10).into_any_element()
    }

    fn panel(&self, tema: &Tema, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let acento = tema.acento;
        let cabecera = div()
            .flex()
            .flex_none()
            .items_center()
            .child(Icono::new(i::EDIT_NOTE_ROUNDED, acento).tam(19.0))
            .child(div().w(px(8.0)))
            .child(Texto::new("Editando nota", acento).tam(13.0).peso(700).una_linea())
            .child(div().flex_1())
            .child(boton::de_icono("cancelar-edicion-nota", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx))));
        superficie(tema)
            .size_full()
            .pt(px(24.0))
            .pb(px(22.0))
            .px(px(28.0))
            .flex()
            .flex_col()
            .child(cabecera)
            .child(div().h(px(8.0)).flex_none())
            .children(self.cuerpo_comun(14.0, tema, window, cx))
            .child(div().h(px(18.0)).flex_none())
            .child(self.botones(tema, cx))
            .into_any_element()
    }

    fn encima(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<AnyElement> {
        Some(match self.encima.as_ref()? {
            Encima::Categorias(d) => d.clone().into_any_element(),
            Encima::Imagen(d) => d.clone().into_any_element(),
            Encima::Plantilla(tipo) => self.dialogo_plantilla(tipo, tema, cx).into_any_element(),
        })
    }
}

impl Render for EditorNota {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let menu = barra::menu(self, cx);
        let encima = self.encima(&tema, cx);
        let marco = match self.forma {
            Forma::Dialogo => self.dialogo(&tema, window, cx),
            Forma::Panel => self.panel(&tema, window, cx),
        };
        let raiz: Div = if self.forma == Forma::Panel { div().size_full() } else { div().absolute() };
        raiz.child(marco).children(menu).children(encima)
    }
}

//! «Elegir color» (`_showColorPickerDialog`): colores sugeridos, degradado
//! del tono, deslizadores de saturación, valor y tono, el código y una
//! vista previa. El degradado solo se mira; se cambia con los deslizadores.

use gpui_kit::{
    anchored, deferred, div, linear_color_stop, linear_gradient, point, prelude::*, px, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent,
    MouseButton, Window,
};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::color::{hex, leer_hex, Hsv};
use todo_ui_kit::deslizador::Deslizador;
use todo_ui_kit::dialogo::VELO;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, marco, Tema};

use crate::editores::piezas::{boton_cerrar, chip_etiqueta};

const SUGERIDOS: [u32; 10] = [0xFF70_835D, 0xFF92_A4D8, 0xFFC0_A0DA, 0xFFE6_A9A2, 0xFFF2_B68F, 0xFFE7_BE63, 0xFF8E_BBB2, 0xFFD4_C1AA, 0xFFB9_BEC6, 0xFF9D_92D6];
const ANCHO: f32 = 760.0;
const PRIORIDAD: usize = 30;

/// Resultado: el color elegido o `None` si se cierra sin elegir.
pub struct ColorElegido(pub Option<u32>);

pub struct SelectorColor {
    foco: FocusHandle,
    titulo: &'static str,
    subtitulo: &'static str,
    hsv: Hsv,
    codigo: Entity<Campo>,
}

impl EventEmitter<ColorElegido> for SelectorColor {}

impl SelectorColor {
    pub fn new(inicial: u32, titulo: &'static str, subtitulo: &'static str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let codigo = cx.new(|cx| Campo::new(hex(inicial), Estilo::campo(&tema), window, cx));
        cx.subscribe(&codigo, |s, campo, ev: &EventoCampo, cx| {
            if *ev == EventoCampo::Cambio {
                if let Some(color) = leer_hex(campo.read(cx).texto()) {
                    s.poner(Hsv::de_argb(color), cx);
                }
            }
        })
        .detach();
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        Self { foco, titulo, subtitulo, hsv: Hsv::de_argb(inicial), codigo }
    }

    fn color(&self) -> u32 {
        self.hsv.a_argb()
    }

    /// Cambia el color y reescribe el código, como el `StatefulBuilder` de Flutter.
    fn poner(&mut self, hsv: Hsv, cx: &mut Context<Self>) {
        self.hsv = hsv;
        let texto = hex(self.color());
        self.codigo.update(cx, |c, cx| c.poner_texto(texto, cx));
        cx.notify();
    }

    fn terminar(&mut self, color: Option<u32>, cx: &mut Context<Self>) {
        cx.emit(ColorElegido(color));
    }
}

impl Render for SelectorColor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let ancho = (f32::from(ventana.width) - 80.0).min(ANCHO);
        let panel = panel(self, ancho, &tema, window, cx);
        let barrera = div()
            .id("barrera-color")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|s, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    s.terminar(None, cx);
                }
            }))
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), VELO))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|s, _, _, cx| s.terminar(None, cx)))
            .child(panel);
        deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(PRIORIDAD)
    }
}

/// La tarjeta: sugeridos, personalizado, código, vista previa y botones.
fn panel(s: &mut SelectorColor, ancho: f32, tema: &Tema, window: &mut Window, cx: &mut Context<SelectorColor>) -> gpui_kit::Stateful<Div> {
    let color = s.color();
    let (cabecera, pie) = (cabecera(s, tema, cx), pie(tema, cx));
    div()
        .id("selector-color")
        .w(px(ancho))
        // 24/20 de Flutter menos el borde, que aquí ocupa sitio.
        .px(px(23.0))
        .py(px(19.0))
        .bg(tema.panel)
        .border_1()
        .border_color(argb(0xFFE2_D5C4))
        .rounded(px(28.0))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .child(cabecera)
        .child(hueco(18.0))
        .child(subtitulo("Colores sugeridos", tema))
        .child(hueco(12.0))
        .child(s.sugeridos(color, cx))
        .child(hueco(22.0))
        .child(subtitulo("Color personalizado", tema))
        .child(hueco(12.0))
        .child(s.personalizado(cx))
        .child(hueco(12.0))
        .child(s.codigo_y_muestra(color, tema, window, cx))
        .child(hueco(18.0))
        .child(subtitulo("Vista previa", tema))
        .child(hueco(12.0))
        .child(vista_previa(color))
        .child(hueco(22.0))
        .child(pie)
}

/// Título, subtítulo y botón de cerrar.
fn cabecera(s: &SelectorColor, tema: &Tema, cx: &mut Context<SelectorColor>) -> Div {
    let cerrar = boton_cerrar("cerrar-color", tema).on_click(cx.listener(|s, _, _, cx| s.terminar(None, cx)));
    div()
        .flex()
        .items_center()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(Texto::titular(s.titulo, tema.texto_fuerte))
                // 8 en Flutter; su línea de 33,4 px deja un píxel más que la nuestra.
                .child(div().h(px(9.0)))
                .child(Texto::cuerpo(s.subtitulo, argb(0xFF7A_7369))),
        )
        .child(cerrar)
}

/// «Cancelar» a la izquierda y «Usar color» a la derecha.
fn pie(tema: &Tema, cx: &mut Context<SelectorColor>) -> Div {
    div()
        .flex()
        .items_center()
        .child(
            boton::contorno("cancelar-color", tema)
                .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
                .on_click(cx.listener(|s, _, _, cx| s.terminar(None, cx))),
        )
        .child(div().flex_1())
        .child(
            boton::relleno_de_color("usar-color", "Usar color", tema.acento, tinta_rellena(tema))
                .on_click(cx.listener(|s, _, _, cx| s.terminar(Some(s.color()), cx))),
        )
}

impl SelectorColor {
    /// Círculos de 42 con aro musgo de 3 en el que coincide.
    fn sugeridos(&self, actual: u32, cx: &mut Context<Self>) -> Div {
        div().flex().flex_wrap().gap(px(12.0)).children(SUGERIDOS.iter().map(|&sugerido| {
            let aro = if sugerido == actual { argb(0xFF70_835D) } else { con_alfa(argb(0xFF00_0000), 0.0) };
            div()
                .id(("sugerido", sugerido as usize))
                .size(px(42.0))
                .rounded_full()
                .bg(argb(sugerido))
                .border(px(3.0))
                .border_color(aro)
                .cursor_pointer()
                .on_click(cx.listener(move |s, _, _, cx| s.poner(Hsv::de_argb(sugerido), cx)))
        }))
    }

    /// Degradado (190 de alto), saturación y valor; a la derecha, el tono.
    fn personalizado(&self, cx: &mut Context<Self>) -> Div {
        let Hsv { tono, saturacion, valor } = self.hsv;
        let puro = argb(Hsv { tono, saturacion: 1.0, valor: 1.0 }.a_argb());
        let degradado =
            div().h(px(190.0)).rounded(px(14.0)).bg(linear_gradient(90.0, linear_color_stop(argb(0xFFFF_FFFF), 0.0), linear_color_stop(puro, 1.0))).child(
                div().size_full().rounded(px(14.0)).bg(linear_gradient(
                    180.0,
                    linear_color_stop(con_alfa(argb(0xFF00_0000), 0.0), 0.0),
                    linear_color_stop(argb(0xFF00_0000), 1.0),
                )),
            );
        let yo = cx.entity();
        let cambiar = move |cambio: fn(&mut Hsv, f32)| {
            let yo = yo.clone();
            move |v: f32, _: &mut Window, cx: &mut gpui_kit::App| {
                yo.update(cx, |s, cx| {
                    let mut hsv = s.hsv;
                    cambio(&mut hsv, v);
                    s.poner(hsv, cx);
                })
            }
        };
        let izquierda = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(degradado)
            .child(hueco(14.0))
            .child(Deslizador::new("saturacion", saturacion, cambiar(|h, v| h.saturacion = v)))
            .child(Deslizador::new("valor", valor, cambiar(|h, v| h.valor = v)));
        div()
            .flex()
            .items_start()
            .child(izquierda)
            .child(div().w(px(18.0)).flex_none())
            .child(Deslizador::new("tono", tono, cambiar(|h, v| h.tono = v)).rango(0.0, 360.0).vertical())
    }

    /// Círculo de 34 con el color y el campo del código (140 de ancho).
    fn codigo_y_muestra(&self, color: u32, tema: &Tema, window: &Window, cx: &Context<Self>) -> Div {
        let enfocado = self.codigo.read(cx).enfocado(window);
        div()
            .flex()
            .items_center()
            .child(div().size(px(34.0)).flex_none().rounded_full().bg(argb(color)))
            .child(div().w(px(12.0)).flex_none())
            .child(div().w(px(140.0)).flex_none().child(marco::campo(tema, enfocado, None, self.codigo.clone(), None)))
    }
}

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

fn subtitulo(texto: &'static str, tema: &Tema) -> Texto {
    Texto::new(texto, tema.texto_fuerte).tam(16.0).peso(700)
}

/// Dos pastillas con el color al 16 % y el texto del color.
fn vista_previa(color: u32) -> Div {
    let (fondo, tinta) = (con_alfa(argb(color), 0.16), argb(color));
    div().flex().flex_wrap().gap(px(10.0)).child(chip_etiqueta("Autocuidado", fondo, tinta)).child(chip_etiqueta("Cumpleaños", fondo, tinta))
}

/// Texto de un `FilledButton` del tema.
pub(crate) fn tinta_rellena(tema: &Tema) -> gpui_kit::Rgba {
    if tema.oscuro {
        tema.m3_sobre_primario
    } else {
        argb(0xFFFF_FFFF)
    }
}

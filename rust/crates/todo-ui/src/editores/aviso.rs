//! Diálogo «Recordatorio» de «Personalizar» (`_showReminderSettingsDialog`
//! de `editor_pickers.dart`).
//!
//! Medido en la captura de Flutter: 640 de ancho, radio 28, borde claro fijo,
//! relleno 24 a los lados y 20 arriba y abajo. La casilla «por defecto» no
//! hace nada al guardar, igual que en Flutter.

use std::rc::Rc;

use gpui_kit::{
    anchored, deferred, div, point, prelude::*, px, App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    SharedString, Window,
};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos, marco, Tema};

/// Avisos rápidos del diálogo.
const RAPIDOS: [i64; 6] = [0, 5, 15, 30, 60, 1440];
/// Gris de los textos secundarios, fijo en los dos temas.
const GRIS: u32 = 0xFF7A_7369;

/// `_reminderPresetLabelGlobal`.
pub(crate) fn texto_aviso(minutos: i64) -> String {
    match minutos {
        0 => "A la hora exacta".to_owned(),
        60 => "1 hora antes".to_owned(),
        1440 => "24 horas antes".to_owned(),
        m => format!("{m} min antes"),
    }
}

/// Prioridad de dibujo: encima del editor y de sus selectores.
const PRIORIDAD: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unidad {
    Minutos,
    Horas,
    Dias,
}

impl Unidad {
    const TODAS: [Unidad; 3] = [Unidad::Minutos, Unidad::Horas, Unidad::Dias];

    fn texto(self) -> &'static str {
        match self {
            Unidad::Minutos => "minutos",
            Unidad::Horas => "horas",
            Unidad::Dias => "días",
        }
    }

    fn minutos(self) -> i64 {
        match self {
            Unidad::Minutos => 1,
            Unidad::Horas => 60,
            Unidad::Dias => 1440,
        }
    }

    /// Unidad y cantidad con que se muestran unos minutos.
    fn repartir(minutos: i64) -> (Unidad, i64) {
        let unidad = if minutos >= 1440 && minutos % 1440 == 0 {
            Unidad::Dias
        } else if minutos >= 60 && minutos % 60 == 0 {
            Unidad::Horas
        } else {
            Unidad::Minutos
        };
        (unidad, minutos / unidad.minutos())
    }
}

pub enum EventoAviso {
    Elegido(i64),
    Cerrar,
}

pub struct DialogoAviso {
    foco: FocusHandle,
    titulo: SharedString,
    subtitulo: SharedString,
    unidad: Unidad,
    cantidad: i64,
    campo: Entity<Campo>,
    por_defecto: bool,
    medida: Medida,
    menu_abierto: bool,
}

impl EventEmitter<EventoAviso> for DialogoAviso {}

impl DialogoAviso {
    pub fn new(
        minutos: i64,
        titulo: impl Into<SharedString>,
        subtitulo: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let tema = Tema::actual(cx);
        let (unidad, cantidad) = Unidad::repartir(minutos);
        let campo = cx.new(|cx| Campo::new(cantidad.to_string(), Estilo::campo(&tema), window, cx).lineas(1, Some(1)));
        cx.subscribe(&campo, |d: &mut Self, campo, _: &EventoCampo, cx| {
            // Como `int.tryParse(value) ?? amount`: lo que no es un número no cambia nada.
            if let Ok(n) = campo.read(cx).texto().trim().parse::<i64>() {
                d.cantidad = n;
            }
            cx.notify();
        })
        .detach();
        let foco_campo = campo.read(cx).focus_handle(cx);
        cx.on_focus(&foco_campo, window, |_, _, cx| cx.notify()).detach();
        cx.on_blur(&foco_campo, window, |_, _, cx| cx.notify()).detach();
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        Self {
            foco,
            titulo: titulo.into(),
            subtitulo: subtitulo.into(),
            unidad,
            cantidad,
            campo,
            por_defecto: false,
            medida: Medida::default(),
            menu_abierto: false,
        }
    }

    fn minutos(&self) -> i64 {
        self.cantidad * self.unidad.minutos()
    }

    /// Un aviso rápido cambia la unidad y la cantidad (y el número del campo,
    /// que en Flutter se quedaba con el valor anterior).
    fn elegir_rapido(&mut self, minutos: i64, cx: &mut Context<Self>) {
        let (unidad, cantidad) = Unidad::repartir(minutos);
        self.unidad = unidad;
        self.cantidad = cantidad;
        self.campo.update(cx, |c, cx| c.poner_texto(cantidad.to_string(), cx));
        cx.notify();
    }

    fn menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.menu_abierto {
            return None;
        }
        let dialogo = cx.weak_entity();
        let cerrar = {
            let dialogo = dialogo.clone();
            Rc::new(move |_: &mut Window, cx: &mut App| {
                let _ = dialogo.update(cx, |d, cx| {
                    d.menu_abierto = false;
                    cx.notify();
                });
            })
        };
        let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
            let _ = dialogo.update(cx, |d, cx| {
                d.unidad = Unidad::TODAS[n];
                cx.notify();
            });
        });
        let opciones = Unidad::TODAS.iter().map(|u| Opcion::texto(u.texto()).fuerte()).collect();
        let elegida = Unidad::TODAS.iter().position(|u| *u == self.unidad).unwrap_or(0);
        Some(desplegable::Menu::new(opciones, elegida, self.medida.limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2))
    }
}

impl Render for DialogoAviso {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let ancho = (f32::from(ventana.width) - 80.0).min(640.0);
        let panel = div()
            .id("dialogo-aviso")
            .relative()
            .w(px(ancho))
            .bg(tema.panel)
            .rounded(px(28.0))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(borde_de_color(argb(0xFFE2_D5C4), 28.0))
            .child(
                div()
                    .pt(px(20.0))
                    .pb(px(20.0))
                    .px(px(24.0))
                    .flex()
                    .flex_col()
                    .child(cabecera(self, &tema, cx))
                    .child(hueco(18.0))
                    .child(rapidos(self, &tema, cx))
                    .child(hueco(24.0))
                    .child(cantidad(self, &tema, window, cx))
                    .child(hueco(22.0))
                    .child(resumen(self.minutos(), &tema))
                    .child(hueco(18.0))
                    .child(por_defecto(self, &tema, cx))
                    .child(hueco(18.0))
                    .child(pie(&tema, cx)),
            );
        let barrera = div()
            .id("barrera-aviso")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|d, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    if d.menu_abierto {
                        d.menu_abierto = false;
                        cx.notify();
                    } else {
                        cx.emit(EventoAviso::Cerrar);
                    }
                }
            }))
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), 0.54))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(EventoAviso::Cerrar)))
            .child(panel);
        div()
            .absolute()
            .child(deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(PRIORIDAD))
            .children(self.menu(cx))
    }
}

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

fn cabecera(d: &DialogoAviso, tema: &Tema, cx: &mut Context<DialogoAviso>) -> Div {
    div()
        .flex()
        .items_center()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(Texto::titular(d.titulo.clone(), tema.texto_fuerte))
                .child(hueco(8.0))
                .child(Texto::cuerpo(d.subtitulo.clone(), argb(GRIS))),
        )
        .child(
            boton::de_icono("cerrar-aviso", iconos::CLOSE_ROUNDED, tema.m3_variante)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(EventoAviso::Cerrar))),
        )
}

/// `ChoiceChip` de los avisos rápidos, con 10 de separación.
fn rapidos(d: &DialogoAviso, tema: &Tema, cx: &mut Context<DialogoAviso>) -> Div {
    let actual = d.minutos();
    let chips = RAPIDOS.iter().map(|&minutos| {
        let id = SharedString::from(format!("rapido-{minutos}"));
        chip::filtro(id, texto_aviso(minutos), None, actual == minutos, tema)
            .on_click(cx.listener(move |d, _, _, cx| d.elegir_rapido(minutos, cx)))
    });
    div().flex().flex_wrap().gap(px(10.0)).children(chips)
}

/// «Avisarme [n] [unidad] antes».
fn cantidad(d: &DialogoAviso, tema: &Tema, window: &Window, cx: &mut Context<DialogoAviso>) -> Div {
    let palabra = |t: &'static str| Texto::cuerpo(t, tema.texto_fuerte).tam(16.0);
    let enfocado = d.campo.read(cx).enfocado(window);
    let unidad = desplegable::campo("unidad-aviso", &Opcion::texto(d.unidad.texto()).fuerte(), None, &d.medida, tema).on_click(
        cx.listener(|d, _, _, cx| {
            d.menu_abierto = true;
            cx.notify();
        }),
    );
    div()
        .flex()
        .items_center()
        .child(palabra("Avisarme"))
        .child(div().w(px(14.0)))
        .child(div().w(px(90.0)).flex_none().child(marco::campo(tema, enfocado, None, d.campo.clone(), None)))
        .child(div().w(px(14.0)))
        .child(div().w(px(150.0)).flex_none().child(unidad))
        .child(div().w(px(14.0)))
        .child(palabra("antes"))
}

/// Caja con el reloj y lo que va a pasar.
fn resumen(minutos: i64, tema: &Tema) -> Div {
    let musgo = argb(0xFF70_835D);
    let detalle = if minutos == 0 {
        "El aviso coincidirá con la hora programada de la tarea."
    } else {
        "Si la tarea es a las 09:00, el aviso llegará antes según esta configuración."
    };
    let reloj = div()
        .size(px(52.0))
        .flex_none()
        .rounded_full()
        .border(px(3.0))
        .border_color(musgo)
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(iconos::SCHEDULE_ROUNDED, musgo));
    div()
        .w_full()
        .p(px(18.0))
        .bg(tema.m3_contenedor_maximo)
        .rounded(px(18.0))
        .border_1()
        .border_color(argb(0xFFE7_DDCC))
        .flex()
        .items_center()
        .child(reloj)
        .child(div().w(px(16.0)).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::cuerpo(format!("Te avisaré {}", texto_aviso(minutos).to_lowercase()), tema.texto_fuerte).tam(16.0).peso(700))
                .child(hueco(6.0))
                .child(Texto::cuerpo(detalle, argb(GRIS))),
        )
}

fn por_defecto(d: &DialogoAviso, tema: &Tema, cx: &mut Context<DialogoAviso>) -> Div {
    div()
        .flex()
        .items_start()
        .child(casilla("aviso-por-defecto", d.por_defecto, None, tema).on_click(cx.listener(|d, _, _, cx| {
            d.por_defecto = !d.por_defecto;
            cx.notify();
        })))
        .child(div().w(px(8.0)).flex_none())
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(Texto::cuerpo("Usar este recordatorio por defecto", tema.texto_fuerte).peso(600))
                .child(hueco(4.0))
                .child(Texto::cuerpo("Se aplicará a las nuevas tareas que crees.", argb(GRIS))),
        )
}

fn pie(tema: &Tema, cx: &mut Context<DialogoAviso>) -> Div {
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    div()
        .flex()
        .items_center()
        .child(
            boton::contorno("cancelar-aviso", tema)
                .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(EventoAviso::Cerrar))),
        )
        .child(div().flex_1())
        .child(
            boton::relleno_de_color("guardar-aviso", "Guardar recordatorio", tema.acento, tinta)
                .on_click(cx.listener(|d, _, _, cx| cx.emit(EventoAviso::Elegido(d.minutos())))),
        )
}

//! Selector de hora de Todo (`_TodoTimePickerDialog` de `editor_pickers.dart`).
//!
//! Medidas de la captura de Flutter: 610 de ancho, márgenes 34/28/34/24,
//! hora grande en una caja de 410 × 90, dos ruedas de 286 de alto con
//! filas de 47 y la elegida en una píldora primaria, atajos de 48 de alto
//! y los botones abajo a la derecha. La rueda de Flutter es un cilindro en
//! 3D: aquí las filas lejanas se dibujan algo más pequeñas y apagadas.

use chrono::{Duration, NaiveDateTime, NaiveTime, Timelike};
use gpui_kit::{
    anchored, deferred, div, point, prelude::*, px, BoxShadow, Context, Div, EventEmitter, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, ScrollEvent,
    Window,
};

use crate::icono::Icono;
use crate::tema::{argb, con_alfa, hsla, velo};
use crate::texto::Texto;
use crate::{boton, iconos, Tema};

/// Hora elegida; `None` es «Sin hora».
pub enum EventoHora {
    Elegida(Option<NaiveTime>),
    Cerrar,
}

const FILA: f32 = 47.0;
const ALTO_RUEDA: f32 = 286.0;
/// Alto de los botones de flecha (icono de 30 más 8 arriba y abajo).
const FLECHA: f32 = 46.0;
/// Centro de la zona de la rueda entre las dos flechas.
const CENTRO: f32 = (ALTO_RUEDA - 2.0 * FLECHA) / 2.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rueda {
    Horas,
    Minutos,
}

impl Rueda {
    fn cuenta(self) -> i64 {
        match self {
            Rueda::Horas => 24,
            Rueda::Minutos => 60,
        }
    }
}

pub struct SelectorHora {
    hora: i64,
    minuto: i64,
    sin_hora: bool,
    ahora: NaiveDateTime,
    /// Arrastre en curso: rueda, `y` inicial y valor inicial.
    arrastre: Option<(Rueda, Pixels, i64)>,
}

impl EventEmitter<EventoHora> for SelectorHora {}

impl SelectorHora {
    /// `inicial` `None` empieza en «Sin hora» con las ruedas en la hora actual.
    pub fn new(inicial: Option<NaiveTime>, ahora: NaiveDateTime) -> Self {
        let hora = inicial.unwrap_or(ahora.time());
        Self { hora: hora.hour() as i64, minuto: hora.minute() as i64, sin_hora: inicial.is_none(), ahora, arrastre: None }
    }

    fn valor(&self, rueda: Rueda) -> i64 {
        match rueda {
            Rueda::Horas => self.hora,
            Rueda::Minutos => self.minuto,
        }
    }

    fn poner(&mut self, rueda: Rueda, valor: i64, cx: &mut Context<Self>) {
        let valor = valor.rem_euclid(rueda.cuenta());
        match rueda {
            Rueda::Horas => self.hora = valor,
            Rueda::Minutos => self.minuto = valor,
        }
        self.sin_hora = false;
        cx.notify();
    }

    fn mover(&mut self, rueda: Rueda, paso: i64, cx: &mut Context<Self>) {
        self.poner(rueda, self.valor(rueda) + paso, cx);
    }

    fn poner_momento(&mut self, momento: NaiveDateTime, cx: &mut Context<Self>) {
        self.hora = momento.hour() as i64;
        self.minuto = momento.minute() as i64;
        self.sin_hora = false;
        cx.notify();
    }

    fn aceptar(&mut self, cx: &mut Context<Self>) {
        let hora = (!self.sin_hora).then(|| NaiveTime::from_hms_opt(self.hora as u32, self.minuto as u32, 0)).flatten();
        cx.emit(EventoHora::Elegida(hora));
    }

    fn texto_valor(&self) -> String {
        if self.sin_hora {
            "Sin hora".to_owned()
        } else {
            format!("{:02}:{:02}", self.hora, self.minuto)
        }
    }
}

impl Render for SelectorHora {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let panel = panel(self, &tema, cx);
        let alto = 728.0;
        let barrera = div()
            .id("barrera-hora")
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), 0.38))
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(((f32::from(ventana.height) - alto) / 2.0).ceil().max(16.0)))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(EventoHora::Cerrar)))
            .on_mouse_move(cx.listener(|s, ev: &MouseMoveEvent, _, cx| s.arrastrar(ev, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|s, _, _, _| s.arrastre = None))
            .child(panel);
        // Esc cierra el selector antes que el diálogo de debajo.
        let yo = cx.weak_entity();
        let cerrar: crate::dialogo::Accion = std::rc::Rc::new(move |_, cx| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoHora::Cerrar));
        });
        let barrera = barrera.child(crate::dialogo::escape_de(1000, cerrar));
        deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(30)
    }
}

impl SelectorHora {
    fn arrastrar(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some((rueda, y, inicial)) = self.arrastre else {
            return;
        };
        if ev.pressed_button != Some(MouseButton::Left) {
            self.arrastre = None;
            return;
        }
        let pasos = (f32::from(y - ev.position.y) / FILA).round() as i64;
        if (inicial + pasos).rem_euclid(rueda.cuenta()) != self.valor(rueda) {
            self.poner(rueda, inicial + pasos, cx);
        }
    }
}

/// La tarjeta del selector: cabecera, valor, ruedas, atajos y botones.
fn panel(s: &SelectorHora, tema: &Tema, cx: &mut Context<SelectorHora>) -> gpui_kit::Stateful<Div> {
    let (valor, ruedas) = (valor(s, tema), ruedas(s, tema, cx));
    let (atajos, botones) = (atajos(s, tema, cx), botones(tema, cx));
    div()
        .id("selector-hora")
        .relative()
        .w(px(610.0))
        .pt(px(28.0))
        .px(px(34.0))
        .pb(px(24.0))
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(28.0))
        .shadow(vec![BoxShadow {
            color: hsla(argb(0x2600_0000)),
            offset: point(px(0.0), px(16.0)),
            blur_radius: px(30.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(crate::superficie::borde_de_color(tema.m3_divisor, 28.0))
        .child(cabecera(tema, cx))
        .child(div().h(px(26.0)))
        .child(div().flex().justify_center().child(valor))
        .child(div().h(px(18.0)))
        .child(ruedas)
        .child(div().h(px(24.0)))
        .child(div().h(px(16.0)).flex().items_center().child(crate::superficie::divisor(tema)))
        .child(div().h(px(16.0)))
        .child(atajos)
        .child(div().h(px(24.0)))
        .child(botones)
}

/// El valor elegido en grande (o «Sin hora»).
fn valor(s: &SelectorHora, tema: &Tema) -> Div {
    div()
        .w(px(410.0))
        .py(px(14.0))
        .flex()
        .justify_center()
        .rounded(px(20.0))
        .bg(tema.m3_contenedor_primario)
        .child(Texto::new(s.texto_valor(), tema.m3_sobre_contenedor_primario).tam(62.0).alto(1.0).peso(800).espaciado(2.0).una_linea())
}

/// Las ruedas de horas y minutos con su separador.
fn ruedas(s: &SelectorHora, tema: &Tema, cx: &mut Context<SelectorHora>) -> Div {
    div()
        .flex()
        .items_end()
        .child(rueda(s, Rueda::Horas, "Hora", tema, cx))
        .child(div().w(px(24.0)))
        .child(div().w(px(1.0)).h(px(ALTO_RUEDA - 24.0)).bg(tema.m3_divisor))
        .child(div().w(px(24.0)))
        .child(rueda(s, Rueda::Minutos, "Minutos", tema, cx))
}

/// «Ahora», «+30 min» y «Sin hora».
fn atajos(s: &SelectorHora, tema: &Tema, cx: &mut Context<SelectorHora>) -> Div {
    let ahora = s.ahora;
    div()
        .flex()
        .gap(px(10.0))
        .child(
            atajo("hora-ahora", Some(iconos::SCHEDULE_ROUNDED), "Ahora", false, tema).on_click(cx.listener(move |s, _, _, cx| s.poner_momento(ahora, cx))),
        )
        .child(
            atajo("hora-mas-30", None, "+30 min", false, tema)
                .on_click(cx.listener(move |s, _, _, cx| s.poner_momento(ahora + Duration::minutes(30), cx))),
        )
        .child(atajo("hora-sin-hora", None, "Sin hora", s.sin_hora, tema).on_click(cx.listener(|s, _, _, cx| {
            s.sin_hora = true;
            cx.notify();
        })))
}

fn botones(tema: &Tema, cx: &mut Context<SelectorHora>) -> Div {
    div()
        .flex()
        .justify_end()
        .gap(px(10.0))
        .child(
            boton::contorno("hora-cancelar", tema)
                .px(px(18.0))
                .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(EventoHora::Cerrar))),
        )
        .child(boton::relleno_de_color("hora-aceptar", "Aceptar", tema.acento, tinta_rellena(tema)).on_click(cx.listener(|s, _, _, cx| s.aceptar(cx))))
}

fn tinta_rellena(tema: &Tema) -> gpui_kit::Rgba {
    if tema.oscuro {
        tema.m3_sobre_primario
    } else {
        argb(0xFFFF_FFFF)
    }
}

fn cabecera(tema: &Tema, cx: &mut Context<SelectorHora>) -> Div {
    div()
        .flex()
        .items_start()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(Texto::titular("Seleccionar hora", tema.texto_fuerte).peso(800))
                .child(div().h(px(6.0)))
                .child(Texto::new("Elige una hora para esta tarea", tema.m3_variante).tam(16.0).espaciado(0.25)),
        )
        .child(boton::de_icono("hora-cerrar", iconos::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoHora::Cerrar))))
}

/// Posición y tamaño de las filas visibles respecto a la elegida (cilindro).
const FILAS: [(i64, f32, f32, f32); 5] = [(-2, -90.0, 20.0, 0.8), (-1, -48.0, 22.0, 0.95), (0, 0.0, 28.0, 1.0), (1, 47.0, 22.0, 0.95), (2, 88.0, 20.0, 0.8)];

fn rueda(s: &SelectorHora, rueda: Rueda, titulo: &'static str, tema: &Tema, cx: &mut Context<SelectorHora>) -> Div {
    let valor = s.valor(rueda);
    let id = if rueda == Rueda::Horas { "rueda-horas" } else { "rueda-minutos" };
    let filas = filas_rueda(valor, rueda, tema);
    let centro = div()
        .id(id)
        .relative()
        .flex_1()
        .overflow_hidden()
        .on_scroll(cx.listener(move |s, ev: &ScrollEvent, _, cx| {
            let dy = f32::from(ev.delta.pixel_delta(px(FILA)).y);
            if dy != 0.0 {
                s.mover(rueda, if dy < 0.0 { 1 } else { -1 }, cx);
            }
        }))
        .on_mouse_down(MouseButton::Left, cx.listener(move |s, ev: &MouseDownEvent, _, _| s.arrastre = Some((rueda, ev.position.y, s.valor(rueda)))))
        .child(div().absolute().left(px(8.0)).right(px(8.0)).top(px(CENTRO - FILA / 2.0)).h(px(FILA)).rounded(px(18.0)).bg(tema.m3_primario))
        .children(filas);
    let caja = div()
        .h(px(ALTO_RUEDA))
        .flex()
        .flex_col()
        .rounded(px(28.0))
        .bg(tema.m3_contenedor_maximo)
        .child(flecha(rueda, (iconos::ARROW_DROP_UP_ROUNDED, -1), if rueda == Rueda::Horas { "horas-arriba" } else { "minutos-arriba" }, tema, cx))
        .child(centro)
        .child(flecha(rueda, (iconos::ARROW_DROP_DOWN_ROUNDED, 1), if rueda == Rueda::Horas { "horas-abajo" } else { "minutos-abajo" }, tema, cx));
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .child(Texto::new(titulo, tema.texto_fuerte).tam(16.0).peso(600))
        .child(div().h(px(8.0)))
        .child(caja.w_full())
}

/// Los cinco números visibles de una rueda, en cilindro.
fn filas_rueda(valor: i64, rueda: Rueda, tema: &Tema) -> Vec<Div> {
    FILAS
        .iter()
        .map(|&(desfase, y, tam, opacidad)| {
            let numero = (valor + desfase).rem_euclid(rueda.cuenta());
            let elegida = desfase == 0;
            let (color, peso) = if elegida { (tema.m3_sobre_primario, 700) } else { (con_alfa(tema.m3_variante, opacidad), 500) };
            div()
                .absolute()
                .left_0()
                .w_full()
                .top(px(CENTRO + y - FILA / 2.0))
                .h(px(FILA))
                .flex()
                .items_center()
                .justify_center()
                .child(Texto::new(format!("{numero:02}"), color).tam(tam).alto(1.2).peso(peso).espaciado(0.0).una_linea())
        })
        .collect()
}

/// Flecha que sube o baja la rueda un `paso`.
fn flecha(rueda: Rueda, (icono, paso): (char, i64), nombre: &'static str, tema: &Tema, cx: &mut Context<SelectorHora>) -> gpui_kit::Stateful<Div> {
    let color = tema.m3_variante;
    div()
        .id(nombre)
        .flex_none()
        .h(px(FLECHA))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(
            div()
                .size(px(40.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .hover(move |s| s.bg(con_alfa(color, 0.08)))
                .child(Icono::new(icono, color).tam(30.0)),
        )
        .on_click(cx.listener(move |s, _, _, cx| s.mover(rueda, paso, cx)))
}

/// `FilledButton.tonalIcon` de los atajos: 48 de alto, en píldora.
fn atajo(id: &'static str, icono: Option<char>, texto: &'static str, elegido: bool, tema: &Tema) -> gpui_kit::Stateful<Div> {
    let (fondo, tinta) =
        if elegido { (tema.m3_contenedor_primario, tema.m3_sobre_contenedor_primario) } else { (tema.m3_contenedor_maximo, tema.m3_sobre_menu) };
    let mut b = div()
        .id(id)
        .flex_1()
        .h(px(48.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(fondo)
        .cursor_pointer()
        .hover(move |s| s.bg(velo(fondo, tinta)));
    if let Some(c) = icono {
        b = b.child(Icono::new(c, tinta).tam(19.0)).child(div().w(px(8.0)));
    }
    b.child(boton::etiqueta(texto, tinta))
}

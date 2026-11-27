//! Selector de fecha de Material 3 en horizontal (`showDatePicker` en español).
//!
//! Medidas de la captura de Flutter: 496 × 346, cabecera de 152 a la
//! izquierda con «Seleccionar fecha» y la fecha en 32 px, divisor, y a la
//! derecha el mes (52 de alto), la cuadrícula de 7 columnas con filas de
//! 34,67 (la de los días de la semana incluida) y los botones abajo.
//! Pulsar el mes cambia a la lista de años.

use chrono::{Datelike, Months, NaiveDate};
use gpui_kit::{
    anchored, deferred, div, point, prelude::*, px, BoxShadow, Context, Div, EventEmitter, MouseButton, SharedString, Window,
};

use crate::icono::Icono;
use crate::tema::{argb, con_alfa, hsla};
use crate::texto::Texto;
use crate::{boton, iconos, Tema};

pub enum EventoFecha {
    Elegida(NaiveDate),
    Cerrar,
}

const ANCHO: f32 = 496.0;
const ALTO: f32 = 346.0;
const CABECERA: f32 = 152.0;
const MES: f32 = 52.0;
const FILA: f32 = 242.7 / 7.0;
const CHEVRON_IZQ: char = '\u{e15e}';
const CHEVRON_DER: char = '\u{e15f}';
const FLECHA_ABAJO: char = '\u{e098}';
const FLECHA_ARRIBA: char = '\u{e09a}';

const DIAS: [&str; 7] = ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"];
const MESES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];
const MESES_LARGOS: [&str; 12] =
    ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const INICIALES: [&str; 7] = ["L", "M", "X", "J", "V", "S", "D"];

pub struct SelectorFecha {
    elegida: NaiveDate,
    /// Primer día del mes que se ve.
    mes: NaiveDate,
    primera: NaiveDate,
    ultima: NaiveDate,
    hoy: NaiveDate,
    anos: bool,
}

impl EventEmitter<EventoFecha> for SelectorFecha {}

fn primero_de_mes(dia: NaiveDate) -> NaiveDate {
    dia.with_day(1).unwrap_or(dia)
}

impl SelectorFecha {
    pub fn new(inicial: NaiveDate, primera: NaiveDate, ultima: NaiveDate, hoy: NaiveDate) -> Self {
        Self { elegida: inicial, mes: primero_de_mes(inicial), primera, ultima, hoy, anos: false }
    }

    fn cambiar_mes(&mut self, adelante: bool, cx: &mut Context<Self>) {
        let nuevo = if adelante { self.mes.checked_add_months(Months::new(1)) } else { self.mes.checked_sub_months(Months::new(1)) };
        if let Some(mes) = nuevo.filter(|m| *m >= primero_de_mes(self.primera) && *m <= self.ultima) {
            self.mes = mes;
            cx.notify();
        }
    }

    fn elegir_ano(&mut self, ano: i32, cx: &mut Context<Self>) {
        let mes = NaiveDate::from_ymd_opt(ano, self.mes.month(), 1).unwrap_or(self.mes);
        self.mes = mes.clamp(primero_de_mes(self.primera), primero_de_mes(self.ultima));
        self.anos = false;
        cx.notify();
    }

    fn titular(&self) -> String {
        let d = self.elegida;
        format!("{}, {} {}", DIAS[d.weekday().num_days_from_monday() as usize], d.day(), MESES[d.month0() as usize])
    }
}

impl Render for SelectorFecha {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let cuerpo = if self.anos { anos(self, &tema, cx) } else { dias(self, &tema, cx) };
        let derecha = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(barra_mes(self, &tema, cx))
            .child(cuerpo)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_end()
                    .pr(px(8.0))
                    .gap(px(8.0))
                    .child(boton::texto("fecha-cancelar", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoFecha::Cerrar))))
                    .child(boton::texto("fecha-aceptar", "ACEPTAR", &tema).on_click(cx.listener(|s, _, _, cx| cx.emit(EventoFecha::Elegida(s.elegida))))),
            );
        let panel = div()
            .id("selector-fecha")
            .w(px(ANCHO))
            .h(px(ALTO))
            .flex()
            .bg(tema.m3_dialogo)
            .rounded(px(28.0))
            .shadow(sombra())
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(cabecera(self, &tema))
            .child(div().w(px(1.0)).h_full().bg(tema.m3_divisor))
            .child(derecha);
        let barrera = div()
            .id("barrera-fecha")
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), 0.54))
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(((f32::from(ventana.height) - ALTO) / 2.0).round()))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(EventoFecha::Cerrar)))
            .child(panel);
        deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(30)
    }
}

/// Cabecera: «Seleccionar fecha» cortado, la fecha en dos líneas y el lápiz.
fn cabecera(s: &SelectorFecha, tema: &Tema) -> Div {
    let tinta = tema.m3_variante;
    div()
        .relative()
        .w(px(CABECERA))
        .h_full()
        .flex_none()
        .child(div().absolute().top(px(16.0)).left(px(16.0)).w(px(CABECERA - 32.0)).child(Texto::boton("Seleccionar fecha", tinta).una_linea()))
        .child(div().absolute().top(px(50.0)).left(px(16.0)).w(px(CABECERA - 24.0)).child(Texto::new(s.titular(), tinta).tam(32.0).alto(1.25).espaciado(0.0).max_lineas(2)))
        .child(
            div()
                .absolute()
                .left(px(8.0))
                .bottom(px(6.0))
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .child(Icono::new(iconos::EDIT_OUTLINED, tinta)),
        )
}

fn barra_mes(s: &SelectorFecha, tema: &Tema, cx: &mut Context<SelectorFecha>) -> Div {
    let tinta = tema.m3_variante;
    let texto = format!("{} de {}", MESES_LARGOS[s.mes.month0() as usize], s.mes.year());
    let mes = div()
        .id("fecha-mes")
        .h(px(40.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .hover(move |st| st.bg(con_alfa(tinta, 0.08)))
        .child(Texto::boton(texto, tinta).una_linea())
        .child(Icono::new(if s.anos { FLECHA_ARRIBA } else { FLECHA_ABAJO }, tinta).tam(18.0))
        .on_click(cx.listener(|s, _, _, cx| {
            s.anos = !s.anos;
            cx.notify();
        }));
    let mut barra = div().h(px(MES)).flex_none().pl(px(16.0)).pr(px(4.0)).flex().items_center().child(mes).child(div().flex_1());
    if !s.anos {
        let puede_antes = s.mes > primero_de_mes(s.primera);
        let puede_despues = s.mes < primero_de_mes(s.ultima);
        let chevron = |id: &'static str, icono: char, activo: bool| {
            let color = if activo { tinta } else { con_alfa(tema.m3_sobre_menu, 0.38) };
            boton::de_icono(id, icono, color)
        };
        barra = barra
            .child(chevron("fecha-antes", CHEVRON_IZQ, puede_antes).on_click(cx.listener(|s, _, _, cx| s.cambiar_mes(false, cx))))
            .child(chevron("fecha-despues", CHEVRON_DER, puede_despues).on_click(cx.listener(|s, _, _, cx| s.cambiar_mes(true, cx))));
    }
    barra
}

fn celda() -> Div {
    div().flex_1().h(px(FILA)).flex().items_center().justify_center()
}

fn dias(s: &SelectorFecha, tema: &Tema, cx: &mut Context<SelectorFecha>) -> Div {
    let tinta = tema.m3_sobre_menu;
    let semana = div().flex().children(INICIALES.iter().map(|l| celda().child(Texto::new(*l, tinta).tam(16.0).alto(1.5).espaciado(0.5))));
    let hueco = s.mes.weekday().num_days_from_monday() as usize;
    let total = s.mes.checked_add_months(Months::new(1)).map_or(31, |m| (m - s.mes).num_days() as usize);
    let mut filas = vec![semana];
    let mut fila = div().flex();
    for posicion in 0..(hueco + total) {
        if posicion > 0 && posicion % 7 == 0 {
            filas.push(std::mem::replace(&mut fila, div().flex()));
        }
        fila = fila.child(if posicion < hueco { celda() } else { dia(s, s.mes + chrono::Days::new((posicion - hueco) as u64), tema, cx) });
    }
    let resto = (7 - (hueco + total) % 7) % 7;
    fila = fila.children((0..resto).map(|_| celda()));
    filas.push(fila);
    div().h(px(FILA * 7.0)).flex_none().px(px(8.0)).flex().flex_col().children(filas)
}

fn dia(s: &SelectorFecha, fecha: NaiveDate, tema: &Tema, cx: &mut Context<SelectorFecha>) -> Div {
    let activo = fecha >= s.primera && fecha <= s.ultima;
    let elegido = fecha == s.elegida;
    let hoy = fecha == s.hoy;
    let tinta = match (elegido, hoy, activo) {
        (true, _, _) => tema.m3_sobre_primario,
        (_, _, false) => con_alfa(tema.m3_sobre_menu, 0.38),
        (_, true, _) => tema.m3_primario,
        _ => tema.m3_sobre_menu,
    };
    // El día elegido no cambia al pasar el ratón; los demás se tiñen al 8 %.
    let velo = if elegido { tema.m3_primario } else { con_alfa(tema.m3_variante, 0.08) };
    let mut circulo = div()
        .id(SharedString::from(format!("dia-{fecha}")))
        .size(px(FILA))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .child(Texto::new(fecha.day().to_string(), tinta).tam(16.0).alto(1.5).espaciado(0.5));
    if elegido {
        circulo = circulo.bg(tema.m3_primario);
    } else if hoy {
        circulo = circulo.border_1().border_color(tema.m3_primario);
    }
    if activo {
        circulo = circulo.cursor_pointer().hover(move |st| st.bg(velo)).on_click(cx.listener(move |s, _, _, cx| {
            s.elegida = fecha;
            cx.notify();
        }));
    }
    celda().child(circulo)
}

/// Lista de años: 3 columnas, filas de 52 y píldoras de 72 × 36.
fn anos(s: &SelectorFecha, tema: &Tema, cx: &mut Context<SelectorFecha>) -> Div {
    let tinta = tema.m3_variante;
    let anos: Vec<i32> = (s.primera.year()..=s.ultima.year()).collect();
    let filas = anos.chunks(3).map(|grupo| {
        div().h(px(52.0)).flex_none().flex().children(grupo.iter().map(|&ano| {
            let elegido = ano == s.mes.year();
            let actual = ano == s.hoy.year();
            let color = if elegido { tema.m3_sobre_primario } else if actual { tema.m3_primario } else { tinta };
            let mut pildora = div()
                .id(("ano", ano as usize))
                .w(px(72.0))
                .h(px(36.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(Texto::new(ano.to_string(), color).tam(16.0).alto(1.5).espaciado(0.5))
                .on_click(cx.listener(move |s, _, _, cx| s.elegir_ano(ano, cx)));
            if elegido {
                pildora = pildora.bg(tema.m3_primario);
            } else {
                let velo = con_alfa(tinta, 0.08);
                pildora = pildora.hover(move |st| st.bg(velo));
                if actual {
                    pildora = pildora.border_1().border_color(tema.m3_primario);
                }
            }
            div().flex_1().flex().items_center().justify_center().child(pildora)
        }))
    });
    let lista = div().id("fecha-anos").size_full().overflow_y_scroll().px(px(8.0)).flex().flex_col().children(filas);
    div().h(px(FILA * 7.0)).flex_none().child(lista)
}

/// Elevación 6.
fn sombra() -> Vec<BoxShadow> {
    vec![
        BoxShadow { color: hsla(argb(0x3300_0000)), offset: point(px(0.0), px(3.0)), blur_radius: px(5.0), spread_radius: px(-1.0), inset: false },
        BoxShadow { color: hsla(argb(0x2400_0000)), offset: point(px(0.0), px(6.0)), blur_radius: px(10.0), spread_radius: px(0.0), inset: false },
        BoxShadow { color: hsla(argb(0x1F00_0000)), offset: point(px(0.0), px(1.0)), blur_radius: px(18.0), spread_radius: px(0.0), inset: false },
    ]
}

//! Modo calendario: barra del mes, cuadrícula de 7 columnas con filas de
//! 34,67 (la de los días de la semana incluida) y lista de años al pulsar
//! el mes.

use chrono::{Datelike, Months, NaiveDate};
use gpui_kit::{div, prelude::*, px, Context, Div, SharedString};

use super::{primero_de_mes, SelectorFecha};
use crate::icono::Icono;
use crate::tema::con_alfa;
use crate::texto::Texto;
use crate::{boton, Tema};

const MES: f32 = 52.0;
const FILA: f32 = 242.7 / 7.0;
const CHEVRON_IZQ: char = '\u{e15e}';
const CHEVRON_DER: char = '\u{e15f}';
const FLECHA_ABAJO: char = '\u{e098}';
const FLECHA_ARRIBA: char = '\u{e09a}';

const MESES_LARGOS: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const INICIALES: [&str; 7] = ["L", "M", "X", "J", "V", "S", "D"];

impl SelectorFecha {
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
}

pub(super) fn cuerpo(s: &SelectorFecha, tema: &Tema, cx: &mut Context<SelectorFecha>) -> Div {
    let contenido = if s.anos { anos(s, tema, cx) } else { dias(s, tema, cx) };
    div().flex().flex_col().child(barra_mes(s, tema, cx)).child(contenido)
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
            let color = if elegido {
                tema.m3_sobre_primario
            } else if actual {
                tema.m3_primario
            } else {
                tinta
            };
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

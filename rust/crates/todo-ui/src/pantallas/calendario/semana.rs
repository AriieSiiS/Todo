//! Vista Semana (`_CalendarWeekView` y `_CalendarHourSchedule`): cabecera de
//! días, fila «Todo el día» y las 24 horas en franjas de 60 px.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime};
use gpui_kit::{div, point, prelude::*, px, Context, Div, ScrollHandle, SharedString};
use todo_aplicacion::calendario::{inicio_semana, Entrada};
use todo_aplicacion::formato;
use todo_ui_kit::tema::{argb, con_alfa, tinta_legible};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{superficie, Tema};

use super::lateral::{self, BotonAgenda};
use super::piezas::{self, Arrastrada, VERDE};
use super::PantallaCalendario;

const HORA: f32 = 60.0;
const MARGEN: f32 = 76.0;

/// Las horas se abren a las 07:00 para ver la jornada sin desplazarse.
pub(super) fn desplazamiento_inicial() -> ScrollHandle {
    let horas = ScrollHandle::new();
    horas.set_offset(point(px(0.0), px(-7.0 * HORA)));
    horas
}

pub(super) fn vista(p: &PantallaCalendario, entradas: &[Entrada], tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let lunes = inicio_semana(p.elegido);
    let domingo = lunes + Duration::days(6);
    let titulo = format!("Semana del {} de {} al {} de {}", lunes.day(), formato::mes_largo(lunes), domingo.day(), formato::mes_largo(domingo));
    let barra = div()
        .h(px(76.0))
        .flex_none()
        .px(px(22.0))
        .border_b_1()
        .border_color(tema.borde_panel)
        .flex()
        .items_center()
        .child(piezas::flechas("semana", tema, |p, cx| p.mover_semana(-7, cx), |p, cx| p.mover_semana(7, cx), cx))
        .child(div().w(px(18.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(titulo, tema.texto_fuerte).tam(20.0).peso(600).una_linea()));
    let dias: Vec<NaiveDate> = (0..7).map(|n| lunes + Duration::days(n)).collect();
    let tarjeta = superficie::superficie(tema).size_full().flex().flex_col().overflow_hidden().child(barra).child(horario(p, &dias, entradas, tema, cx));
    div()
        .size_full()
        .flex()
        .child(div().flex_1().min_w_0().h_full().child(tarjeta))
        .child(div().w(px(18.0)).flex_none())
        .child(div().w(px(330.0)).flex_none().h_full().child(lateral::panel(p, (entradas, p.elegido), BotonAgenda::Nada, tema, cx)))
}

fn horario(p: &PantallaCalendario, dias: &[NaiveDate], entradas: &[Entrada], tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let hoy = p.hoy(cx);
    let cabecera = div().flex().child(div().w(px(MARGEN)).flex_none()).children(dias.iter().map(|&d| cabecera_dia(d, d == hoy, tema, cx)));
    let todo_el_dia = div()
        .flex()
        .border_t_1()
        .border_color(tema.borde_panel)
        .child(div().w(px(MARGEN)).flex_none().pt(px(12.0)).pr(px(10.0)).child(Texto::new("Todo el día", tema.texto_suave).tam(11.0).a_la_derecha()))
        .children(dias.iter().map(|&d| celda_dia(p, d, entradas, tema, cx)));
    let mut horas = div().flex().flex_col();
    for hora in 0..24u32 {
        let etiqueta =
            div().w(px(MARGEN)).flex_none().pt(px(5.0)).pr(px(10.0)).child(Texto::new(format!("{hora:02}:00"), tema.texto_suave).tam(12.0).a_la_derecha());
        let fila = div().h(px(HORA)).flex_none().flex().child(etiqueta).children(dias.iter().map(|&d| franja(p, (d, hora, d == hoy), entradas, tema, cx)));
        horas = horas.child(fila);
    }
    let lista = div().id("horas-semana").flex_1().min_h_0().overflow_y_scroll().track_scroll(&p.horas).child(horas);
    div()
        .flex_1()
        .min_h_0()
        .pt(px(10.0))
        .px(px(18.0))
        .pb(px(16.0))
        .flex()
        .flex_col()
        .child(Texto::new("Arrastra a un día o a una franja de una hora.", tema.texto_suave).tam(12.0))
        .child(div().h(px(4.0)).flex_none())
        .child(cabecera)
        .child(todo_el_dia)
        .child(lista)
}

fn cabecera_dia(dia: NaiveDate, hoy: bool, tema: &Tema, cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let circulo = div()
        .size(px(30.0))
        .rounded_full()
        .when(hoy, |d| d.bg(argb(VERDE)))
        .flex()
        .items_center()
        .justify_center()
        .child(Texto::new(dia.day().to_string(), if hoy { argb(0xFFFF_FFFF) } else { tema.texto_fuerte }).tam(16.0).peso(700));
    div()
        .id(SharedString::from(format!("cabecera-{dia}")))
        .flex_1()
        .min_w_0()
        .h(px(56.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(cx.listener(move |p, _, _, cx| p.elegir(dia, cx)))
        .child(Texto::new(formato::dia_corto(dia).to_uppercase(), tema.texto_suave).tam(11.0).espaciado(0.6).peso(600))
        .child(div().h(px(3.0)))
        .child(circulo)
}

/// Celda «Todo el día»: hasta tres entradas de 26 px y «+N más».
fn celda_dia(p: &PantallaCalendario, dia: NaiveDate, entradas: &[Entrada], tema: &Tema, cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let del_dia: Vec<&Entrada> = entradas.iter().filter(|e| e.de_todo_el_dia_en(dia)).collect();
    let mut celda = div()
        .id(SharedString::from(format!("todo-el-dia-{dia}")))
        .flex_1()
        .min_w_0()
        .min_h(px(40.0))
        .p(px(4.0))
        .border_l_1()
        .border_color(tema.borde_panel)
        .flex()
        .flex_col();
    for e in del_dia.iter().take(3) {
        let fondo = argb(e.fondo);
        let barra = div()
            .id(SharedString::from(format!("dia-{dia}-{}", e.id)))
            .h(px(26.0))
            .px(px(8.0))
            .rounded(px(8.0))
            .bg(fondo)
            .flex()
            .items_center()
            .child(Texto::new(e.titulo.clone(), tinta_legible(tema, fondo, argb(e.tinta))).tam(12.0).peso(500).una_linea());
        celda = celda.child(div().pb(px(3.0)).child(piezas::arrastrable(e, barra, p, cx)));
    }
    if del_dia.len() > 3 {
        celda = celda.child(Texto::new(format!("+{} más", del_dia.len() - 3), tema.texto_suave).tam(11.0));
    }
    let destino = dia.and_time(NaiveTime::MIN);
    soltar_aqui(celda, destino, true, cx)
}

/// Franja de una hora: el chip de lo que empieza en ella y el color del
/// bloque que la cubre. Doble clic reserva un bloque a esa hora.
fn franja(
    p: &PantallaCalendario,
    (dia, hora, hoy): (NaiveDate, u32, bool),
    entradas: &[Entrada],
    tema: &Tema,
    cx: &Context<PantallaCalendario>,
) -> impl IntoElement {
    let inicio = dia.and_hms_opt(hora, 0, 0).unwrap_or_default();
    let fin = inicio + Duration::hours(1);
    let con_hora: Vec<&Entrada> = entradas.iter().filter(|e| !e.de_todo_el_dia_en(dia) && !e.todo_el_dia).collect();
    let empiezan: Vec<&Entrada> = con_hora.iter().copied().filter(|e| e.inicio >= inicio && e.inicio < fin).collect();
    let cubre = con_hora.iter().find(|e| e.bloque && !e.completada && e.inicio < inicio && e.fin > inicio);
    let fondo = match cubre {
        Some(e) => Some(argb(e.fondo)),
        None if hoy => Some(con_alfa(tema.panel_alt, 0.45)),
        None => None,
    };
    let mut celda = div()
        .id(SharedString::from(format!("franja-{dia}-{hora}")))
        .flex_1()
        .min_w_0()
        .h_full()
        .p(px(3.0))
        .border_t_1()
        .border_l_1()
        .border_color(tema.borde_panel)
        .when_some(fondo, |d, f| d.bg(f))
        .flex()
        .flex_col()
        .on_click(cx.listener(move |p, ev: &gpui_kit::ClickEvent, _, cx| {
            if ev.click_count() == 2 {
                p.reservar(inicio, cx);
            }
        }));
    if let Some(e) = empiezan.first() {
        celda = celda.child(piezas::chip(e, (SharedString::from(format!("chip-semana-{}", e.id)), 32.0), p, tema, cx));
    }
    if empiezan.len() > 1 {
        celda = celda.child(div().pt(px(2.0)).child(Texto::new(format!("+{} más", empiezan.len() - 1), tema.texto_suave).tam(11.0)));
    }
    soltar_aqui(celda, inicio, false, cx)
}

/// `_CalendarDropZone`: verde claro con borde al pasar por encima.
fn soltar_aqui(celda: gpui_kit::Stateful<Div>, destino: NaiveDateTime, conservar_hora: bool, cx: &Context<PantallaCalendario>) -> gpui_kit::Stateful<Div> {
    celda
        .drag_over::<Arrastrada>(|s, _, _, _| s.bg(argb(0xFFDC_E8CF)).border_2().border_color(argb(0xFF60_7A4D)))
        .on_drop(cx.listener(move |p, carga: &Arrastrada, _, cx| p.soltar(carga, destino, conservar_hora, cx)))
}

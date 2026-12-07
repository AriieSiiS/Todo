//! Vista Mes: navegación, cuadrícula y panel del día elegido.

use chrono::{Datelike, NaiveDate, NaiveTime};
use gpui_kit::{canvas, div, prelude::*, px, Context, Div, SharedString};
use todo_aplicacion::calendario::{dias_rejilla, titulo_mes, Entrada};
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{superficie, Tema};

use super::lateral::{self, BotonAgenda};
use super::piezas::{self, Arrastrada, VERDE};
use super::PantallaCalendario;

const DIAS: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
const MARGEN_SUPERIOR: f32 = 6.0;
const MARGEN_INFERIOR: f32 = 4.0;
const CABECERA_DIA: f32 = 24.0;
const SEPARACION: f32 = 4.0;
const CHIP: f32 = 24.0;
const ENTRE_FILAS: f32 = 3.0;
const MAS: f32 = 16.0;

pub(super) fn navegacion(p: &PantallaCalendario, tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.0))
        .child(piezas::flechas("mes", tema, |p, cx| p.mover_mes(-1, true, cx), |p, cx| p.mover_mes(1, true, cx), cx))
        .child(Texto::new(titulo_mes(p.mes), tema.texto_fuerte).tam(20.0).peso(600).una_linea())
}

pub(super) fn vista(p: &PantallaCalendario, entradas: &[Entrada], con_agenda: bool, tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let izquierda = div().flex_1().min_w_0().child(rejilla(p, entradas, tema, cx));
    div().size_full().flex().child(izquierda).child(div().w(px(18.0)).flex_none()).child(div().w(px(330.0)).flex_none().h_full().child(lateral::panel(
        p,
        (entradas, p.elegido),
        if con_agenda { BotonAgenda::Abre } else { BotonAgenda::Apagado },
        tema,
        cx,
    )))
}

fn rejilla(p: &PantallaCalendario, entradas: &[Entrada], tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let mut cabecera = div().h(px(40.0)).flex_none().flex().border_b_1().border_color(tema.borde_panel);
    for dia in DIAS {
        cabecera = cabecera.child(div().flex_1().flex().items_center().justify_center().child(Texto::new(dia, tema.texto_fuerte).tam(16.0).peso(500)));
    }
    let del_mes: Vec<&Entrada> = entradas.iter().filter(|e| e.inicio.year() == p.mes.year() && e.inicio.month() == p.mes.month()).collect();
    let dias = dias_rejilla(p.mes);
    let semanas_del_mes = dias.as_chunks::<7>().0.iter().take_while(|semana| semana[0].month() == p.mes.month() || semana[6].month() == p.mes.month());
    let alto_casilla = p.alto_semanas / semanas_del_mes.clone().count() as f32;
    let mut semanas = div().relative().flex_1().min_h_0().flex().flex_col().child(medidor(cx));
    for semana in semanas_del_mes {
        let mut fila = div().flex_1().min_h_0().flex();
        for &dia in semana {
            let del_dia: Vec<&Entrada> = del_mes.iter().copied().filter(|e| e.inicio.date() == dia).collect();
            fila = fila.child(casilla(p, (dia, &del_dia), alto_casilla, tema, cx));
        }
        semanas = semanas.child(fila);
    }
    superficie::superficie(tema).size_full().flex().flex_col().overflow_hidden().child(cabecera).child(semanas)
}

/// Guarda el alto de la cuadrícula para saber cuántas entradas caben.
fn medidor(cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let pantalla = cx.weak_entity();
    canvas(
        move |limites, _, cx| {
            let alto = f32::from(limites.size.height);
            let _ = pantalla.update(cx, |p, cx| {
                if (p.alto_semanas - alto).abs() > 0.5 {
                    p.alto_semanas = alto;
                    cx.notify();
                }
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Reserva espacio para «+N más» únicamente cuando quedan entradas fuera.
fn visibles(total: usize, alto: f32) -> usize {
    let cuerpo = alto - MARGEN_SUPERIOR - MARGEN_INFERIOR - CABECERA_DIA - SEPARACION - 1.0; // Borde inferior.
    let paso = CHIP + ENTRE_FILAS;
    if total <= ((cuerpo + ENTRE_FILAS) / paso).floor() as usize {
        return total;
    }
    // Cada entrada visible va seguida de un hueco, incluido el anterior al contador.
    ((cuerpo - MAS) / paso).floor() as usize
}

/// Número del día; el elegido lleva además cuántas entradas tiene.
fn cabecera_casilla(dia: NaiveDate, cuantas: usize, (del_mes, elegido, hoy): (bool, bool, bool), tema: &Tema) -> Div {
    if elegido {
        let color = if del_mes { tema.texto_fuerte } else { argb(0xFFB9_AD9D) };
        let cuenta = div()
            .size(px(CABECERA_DIA))
            .flex_none()
            .rounded_full()
            .bg(argb(VERDE))
            .flex()
            .items_center()
            .justify_center()
            .child(Texto::new(cuantas.to_string(), argb(0xFFFF_FFFF)).tam(13.0).peso(700));
        div()
            .h(px(CABECERA_DIA))
            .flex_none()
            .flex()
            .items_center()
            .child(Texto::new(dia.day().to_string(), color).tam(16.0).peso(600))
            .child(div().flex_1())
            .child(cuenta)
    } else {
        let color = if del_mes { tema.texto_fuerte } else { argb(0xFFC3_B8A8) };
        div()
            .size(px(CABECERA_DIA))
            .flex_none()
            .rounded_full()
            .when(hoy, |d| d.bg(argb(0xFFEA_F0DE)))
            .flex()
            .items_center()
            .pl(px(2.0))
            .child(Texto::new(dia.day().to_string(), color).tam(16.0).peso(500))
    }
}

fn casilla(p: &PantallaCalendario, (dia, entradas): (NaiveDate, &[&Entrada]), alto: f32, tema: &Tema, cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let del_mes = dia.month() == p.mes.month();
    let elegido = dia == p.elegido;
    let hoy = dia == p.hoy(cx);
    let n = visibles(entradas.len(), alto);
    let cabecera = cabecera_casilla(dia, entradas.len(), (del_mes, elegido, hoy), tema);
    let filas = entradas.iter().take(n).map(|e| {
        let id = SharedString::from(format!("chip-mes-{}", e.id));
        piezas::chip(e, (id, CHIP), p, tema, cx)
    });
    let mas = (entradas.len() > n).then(|| {
        div().h(px(MAS)).flex_none().child(Texto::new(format!("+{} más", entradas.len() - n), tema.texto_suave).tam(12.0).alto(1.25).peso(500).una_linea())
    });
    let contenido = div()
        .size_full()
        .overflow_hidden()
        .pt(px(MARGEN_SUPERIOR))
        .pl(px(10.0))
        .pr(px(10.0))
        .pb(px(MARGEN_INFERIOR))
        .flex()
        .flex_col()
        .child(cabecera)
        .child(div().mt(px(SEPARACION)).flex_none().flex().flex_col().gap(px(ENTRE_FILAS)).children(filas).children(mas));
    let destino = dia.and_time(NaiveTime::MIN);
    div()
        .id(SharedString::from(format!("dia-{dia}")))
        .flex_1()
        .min_w_0()
        .h_full()
        .border_r_1()
        .border_b_1()
        .border_color(tema.borde_panel)
        .when(elegido, |d| d.bg(tema.panel_alt))
        .on_click(cx.listener(move |p, _, _, cx| p.elegir(dia, cx)))
        .drag_over::<Arrastrada>(|s, _, _, _| s.bg(argb(0xFFDC_E8CF)).border_2().border_color(argb(0xFF60_7A4D)))
        .on_drop(cx.listener(move |p, carga: &Arrastrada, _, cx| p.soltar(carga, destino, true, cx)))
        .child(contenido)
}

#[cfg(test)]
mod pruebas {
    use super::visibles;

    #[test]
    fn muestra_todas_las_entradas_que_caben() {
        assert_eq!(visibles(0, 126.0), 0);
        assert_eq!(visibles(1, 63.0), 1);
        assert_eq!(visibles(2, 90.0), 2);
        assert_eq!(visibles(3, 117.0), 3);
        assert_eq!(visibles(4, 144.0), 4);
    }

    #[test]
    fn reserva_sitio_para_el_contador_si_quedan_entradas_fuera() {
        assert_eq!(visibles(5, 135.0), 2);
        assert_eq!(visibles(5, 136.0), 3);
        assert_eq!(visibles(5, 163.0), 4);
    }
}

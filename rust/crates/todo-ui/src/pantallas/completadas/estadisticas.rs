//! «Estadísticas rápidas» y «¿Completaste algo por error?».

use gpui_kit::{div, prelude::*, px, relative, AnyElement, Context, Div, SharedString};
use todo_aplicacion::completadas::texto_dias;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{chip, iconos as i, Tema};

use super::resumen::pildora;
use super::vista::Vista;
use super::{tarjeta as panel, Dialogo, PantallaCompletadas};

const DIAS: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];

pub fn columna(v: &Vista, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    div().flex().flex_col().child(rapidas(v, tema)).child(div().h(px(16.0))).child(recuperar(v, tema, cx))
}

/// `_CompletedQuickStatsCard`.
fn rapidas(v: &Vista, tema: &Tema) -> Div {
    let periodo = div()
        .relative()
        .h(px(30.5))
        .px(px(11.0))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(10.0))
        .child(borde_de_color(con_alfa(tema.borde_panel, 0.82), 10.0))
        .child(Texto::new("Esta semana", tema.texto_suave).tam(11.0).peso(600).una_linea())
        .child(div().w(px(5.0)))
        .child(Icono::new(i::KEYBOARD_ARROW_DOWN_ROUNDED, tema.acento).tam(15.0));
    let titulo = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::new("Estadísticas rápidas", tema.texto_fuerte).tam(18.0).peso(800)))
        .child(periodo);
    panel(tema, true).p(px(18.0)).flex().flex_col().child(titulo).child(div().h(px(18.0))).child(cuerpo(v, tema))
}

/// `_CompletedStatisticsBody`: gráfico de la semana y tres líneas.
pub fn cuerpo(v: &Vista, tema: &Tema) -> Div {
    let destacada: AnyElement = match &v.destacada {
        Some((nombre, color, n)) => div()
            .flex()
            .items_center()
            .child(chip::suave(nombre.clone(), None, Some(argb(*color)), tema))
            .child(div().w(px(8.0)))
            .child(Texto::new(n.to_string(), tema.texto_fuerte).peso(700))
            .into_any_element(),
        None => chip::suave("Sin categoría", None, None, tema).into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .child(grafico(&v.actividad, tema))
        .child(div().h(px(18.0)))
        .child(div().h(px(1.0)).bg(con_alfa(tema.borde_panel, 0.72)))
        .child(div().h(px(10.0)))
        .child(linea(i::LOCAL_FIRE_DEPARTMENT_ROUNDED, "Racha actual", valor(texto_dias(v.racha), tema), tema))
        .child(linea(i::BAR_CHART_ROUNDED, "Día más productivo", valor(v.dia_productivo.to_owned(), tema), tema))
        .child(linea(i::SELL_OUTLINED, "Categoría destacada", destacada, tema))
}

fn valor(texto: String, tema: &Tema) -> AnyElement {
    Texto::new(texto, tema.texto_fuerte).tam(12.0).peso(700).una_linea().into_any_element()
}

/// `_CompletedStatLine`: icono de 20, etiqueta de 12 y el valor a la derecha.
fn linea(icono: char, etiqueta: &'static str, valor: AnyElement, tema: &Tema) -> Div {
    div()
        .py(px(8.0))
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.acento).tam(20.0))
        .child(div().w(px(11.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(etiqueta, tema.texto_suave).tam(12.0)))
        .child(div().flex_initial().min_w_0().child(valor))
}

/// `_CompletedWeeklyChart`: barras de 122 de alto; la más alta, en color.
fn grafico(valores: &[usize; 7], tema: &Tema) -> Div {
    let pico = valores.iter().copied().max().unwrap_or(0).max(1);
    let columnas = valores.iter().zip(DIAS).map(|(&n, dia)| {
        let factor = if n > 0 { (n as f32 / pico as f32).max(0.18) } else { 0.04 };
        let color = if n > 0 && n == pico { tema.acento } else { con_alfa(tema.acento, 0.38) };
        let barra = div().w(relative(0.58)).h(relative(factor)).bg(color).rounded_t(px(8.0)).rounded_b(px(2.0));
        div()
            .flex_1()
            .min_w_0()
            .px(px(3.0))
            .flex()
            .flex_col()
            .items_center()
            .child(Texto::new(n.to_string(), tema.texto_fuerte).tam(11.0).peso(600).una_linea())
            .child(div().h(px(4.0)))
            .child(div().flex_1().min_h_0().w_full().flex().flex_col().justify_end().items_center().child(barra))
            .child(div().h(px(6.0)))
            .child(Texto::new(SharedString::from(dia), tema.texto_suave).tam(10.0).una_linea())
    });
    div().h(px(122.0)).flex().children(columnas)
}

/// `_CompletedRecoverCard`: el botón se desactiva si no hay completadas.
fn recuperar(v: &Vista, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let icono = div()
        .size(px(38.0))
        .flex_none()
        .rounded_full()
        .bg(con_alfa(tema.acento, 0.12))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(i::RESTORE_ROUNDED, tema.acento).tam(21.0));
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new("¿Completaste algo por error?", tema.texto_fuerte).tam(16.0).peso(800))
        .child(div().h(px(5.0)))
        .child(Texto::new("Restaura una completada a tu lista de hoy en pocos segundos.", tema.texto_suave).tam(12.0).alto(1.4));
    let boton = pildora("recuperar-tarea", "Recuperar una tarea", false, tema).w_full();
    let boton =
        if v.todas.is_empty() { boton.opacity(0.38).cursor_default() } else { boton.on_click(cx.listener(|p, _, _, cx| p.abrir(Dialogo::Recuperar, cx))) };
    panel(tema, true)
        .p(px(16.0))
        .flex()
        .flex_col()
        .child(div().flex().items_start().child(icono).child(div().w(px(12.0))).child(textos))
        .child(div().h(px(12.0)))
        .child(boton)
}

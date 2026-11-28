//! Cabecera de la página y tarjeta «Resumen de completadas».

use gpui_kit::{div, prelude::*, px, Context, Div, SharedString, Stateful};
use todo_aplicacion::completadas::{texto_dias, OBJETIVO_SEMANAL};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{con_alfa, tinta_legible, velo};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, fuentes, iconos as i, progreso, Tema};

use super::vista::Vista;
use super::{tarjeta as panel, Dialogo, PantallaCompletadas};

/// `_PageHeader` sin `compact`: título de 48 y subtítulo. El botón va en un
/// `Flexible` junto al `Expanded` del título, así que empieza a media fila.
pub fn cabecera(tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let titulo = Texto::new("Completadas", tema.texto_fuerte).familia(fuentes::SERIF_TITULAR).tam(48.0).peso(700).alto(0.95).espaciado(0.0);
    let subtitulo = Texto::cuerpo("Revisa lo que ya has resuelto y mantén perspectiva de tu progreso.", tema.texto_suave);
    let resumen = boton::secundario_cabecera("resumen-semanal", i::SUMMARIZE_ROUNDED, "Resumen semanal", tema)
        .on_click(cx.listener(|p, _, _, cx| p.abrir(Dialogo::Resumen { semanas_atras: 0, copiado: false }, cx)));
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().flex().flex_col().child(titulo).child(div().h(px(6.0))).child(subtitulo))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().flex().child(resumen))
}

/// Botón de píldora con el texto de 12 en negrita y la flecha detrás
/// (`FilledButton.icon` / `OutlinedButton.icon` con `IconAlignment.end`).
/// Pide 38 de alto, pero la densidad compacta de escritorio le quita 8.
pub fn pildora(id: &'static str, texto: &'static str, relleno: bool, tema: &Tema) -> Stateful<Div> {
    let tinta = if relleno { tinta_legible(tema, tema.acento, tema.texto_fuerte) } else { tema.acento };
    let fondo = if relleno { tema.acento } else { tema.panel };
    div()
        .id(id)
        .relative()
        .h(px(30.0))
        .px(px(if relleno { 16.0 } else { 14.0 }))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .bg(fondo)
        .hover(move |s| s.bg(velo(fondo, tinta)))
        .when(!relleno, |d| d.child(borde_de_color(con_alfa(tema.acento, 0.8), 15.0)))
        .child(Texto::boton(texto, tinta).tam(12.0).peso(700).una_linea())
        .child(div().w(px(8.0)))
        .child(Icono::new(i::ARROW_FORWARD_ROUNDED, tinta).tam(17.0))
}

/// `_CompletedSummaryCard`: cifras y, al lado (≥ 790) o debajo, el anillo.
pub fn tarjeta(v: &Vista, ancho: f32, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let interior = ancho - 36.0;
    let titulo = Texto::new("Resumen de completadas", tema.texto_fuerte).tam(18.0).peso(700);
    let cuerpo = if interior >= 790.0 {
        let resto = interior - 37.0;
        let linea = div().w(px(1.0)).h(px(138.0)).mx(px(18.0)).flex_none().bg(con_alfa(tema.borde_panel, 0.7));
        div()
            .flex()
            .items_center()
            .child(cifras(v, resto * 5.0 / 9.0, tema))
            .child(linea)
            .child(div().w(px(resto * 4.0 / 9.0)).flex_none().child(progreso_semana(v, tema, cx)))
    } else {
        let linea = div().h(px(1.0)).my(px(18.0)).bg(con_alfa(tema.borde_panel, 0.7));
        div().flex().flex_col().child(cifras(v, interior, tema)).child(linea).child(progreso_semana(v, tema, cx))
    };
    panel(tema, false).pt(px(16.0)).px(px(18.0)).pb(px(18.0)).flex().flex_col().child(titulo).child(div().h(px(16.0))).child(cuerpo)
}

/// `_CompletedMetricGrid`: cuatro columnas si caben (≥ 430) o dos.
fn cifras(v: &Vista, ancho: f32, tema: &Tema) -> Div {
    let columnas = if ancho >= 430.0 { 4.0 } else { 2.0 };
    let lado = (ancho - 10.0 * (columnas - 1.0)) / columnas;
    let datos: [(char, String, &str); 4] = [
        (i::EVENT_AVAILABLE_OUTLINED, v.secciones[0].len().to_string(), "Hoy"),
        (i::CALENDAR_MONTH_OUTLINED, v.en_semana.to_string(), "Esta semana"),
        (i::LOCAL_FIRE_DEPARTMENT_ROUNDED, texto_dias(v.racha), "Racha"),
        (i::CHECK_CIRCLE_ROUNDED, v.todas.len().to_string(), "Total"),
    ];
    let fichas = datos.into_iter().map(|(icono, valor, etiqueta)| cifra(icono, valor, etiqueta, tema).w(px(lado)));
    div().w(px(ancho)).flex_none().flex().flex_wrap().gap(px(10.0)).children(fichas)
}

/// `_CompletedMetricTile`: 78 de alto, radio 12.
fn cifra(icono: char, valor: String, etiqueta: &str, tema: &Tema) -> Div {
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .child(Texto::new(valor, tema.texto_fuerte).tam(19.0).peso(800).una_linea())
        .child(div().h(px(2.0)))
        .child(Texto::new(SharedString::from(etiqueta.to_owned()), tema.texto_suave).tam(12.0).una_linea());
    div()
        .relative()
        .h(px(78.0))
        .px(px(10.0))
        .py(px(11.0))
        .flex()
        .items_center()
        .bg(tema.panel)
        .rounded(px(12.0))
        .child(borde_de_color(con_alfa(tema.borde_panel, 0.78), 12.0))
        .child(Icono::new(icono, tema.acento).tam(23.0))
        .child(div().w(px(9.0)))
        .child(textos)
}

/// `_CompletedProgressPanel`: anillo de 142 y «Ver estadísticas».
fn progreso_semana(v: &Vista, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let centro = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(Texto::new(format!("{} %", (v.progreso * 100.0).round()), tema.texto_fuerte).tam(23.0).peso(800).una_linea())
        .child(div().h(px(3.0)))
        .child(Texto::new("completado", tema.texto_suave).tam(12.0).alto(1.25).una_linea())
        .child(Texto::new("esta semana", tema.texto_suave).tam(12.0).alto(1.25).una_linea());
    let anillo = progreso::circular(142.0, 11.0, v.progreso, con_alfa(tema.acento, 0.14), tema.acento).child(centro);
    let titulo = if v.en_objetivo == 0 { "Tu progreso empieza aquí" } else { "¡Vas muy bien!" };
    let detalle = format!("Has completado {} de {OBJETIVO_SEMANAL} tareas esta semana.", v.en_objetivo);
    let ver = pildora("ver-estadisticas", "Ver estadísticas", true, tema).on_click(cx.listener(|p, _, _, cx| p.abrir(Dialogo::Estadisticas, cx)));
    // `Flexible`: ocupa lo que mide, y la fila entera va centrada.
    let textos = div()
        .flex_initial()
        .min_w_0()
        .flex()
        .flex_col()
        .items_start()
        .child(Texto::new(titulo, tema.texto_fuerte).tam(16.0).peso(800))
        .child(div().h(px(5.0)))
        .child(Texto::new(detalle, tema.texto_suave).tam(12.0).alto(1.45))
        .child(div().h(px(12.0)))
        .child(ver);
    div().flex().items_center().justify_center().child(anillo).child(div().w(px(18.0)).flex_none()).child(textos)
}

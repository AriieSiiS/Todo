//! Cuerpo del Diario: vacío, o recuerdos, ánimo de dos semanas y las
//! entradas agrupadas por mes.

use chrono::{Datelike, Duration, NaiveDate};
use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, ObjectFit, Rgba, SharedString, Stateful};
use todo_almacen::rutas::archivo_de;
use todo_aplicacion::formato;
use todo_dominio::diario::EntradaDiario;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::superficie::superficie;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{globo, iconos as i, Tema};

use super::{color_animo, PantallaDiario, ETIQUETAS_ANIMO, ICONOS_ANIMO, SECCION};

pub fn vista(p: &PantallaDiario, hoy: NaiveDate, tema: &Tema, cx: &mut Context<PantallaDiario>) -> Div {
    let espacio = &p.datos.read(cx).espacio;
    let entradas: Vec<EntradaDiario> = espacio.diario_ordenado().into_iter().cloned().collect();
    if entradas.is_empty() {
        return div().flex_1().min_h_0().child(vacio(tema));
    }
    let recuerdos: Vec<EntradaDiario> = espacio.recuerdos_diario(hoy).into_iter().cloned().collect();
    let animos: Vec<(NaiveDate, usize)> =
        (0..14).map(|n| hoy - Duration::days(13 - n)).map(|d| (d, espacio.entrada_del_dia(d).map_or(0, EntradaDiario::animo))).collect();
    let mut hijos: Vec<AnyElement> = Vec::new();
    if !recuerdos.is_empty() {
        hijos.push(tarjeta_recuerdos(&recuerdos, tema, cx).into_any_element());
        hijos.push(div().h(px(16.0)).into_any_element());
    }
    hijos.push(franja_animo(&animos, tema).into_any_element());
    hijos.push(div().h(px(18.0)).into_any_element());
    let mut mes_actual = None;
    for e in &entradas {
        let dia = e.fecha.dia();
        if mes_actual != Some((dia.year(), dia.month())) {
            mes_actual = Some((dia.year(), dia.month()));
            let titulo = format!("{} de {}", capitalizar(formato::mes_largo(dia)), dia.year());
            hijos.push(div().pt(px(4.0)).pb(px(10.0)).child(Texto::titulo_medio(titulo, tema.texto_fuerte)).into_any_element());
        }
        hijos.push(tarjeta(e, tema, cx).into_any_element());
        hijos.push(div().h(px(10.0)).into_any_element());
    }
    div().flex_1().min_h_0().relative().child(
        div()
            .id("diario-lista")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .children(hijos.into_iter().map(|h| div().flex_none().child(h))),
    )
}

fn capitalizar(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map_or_else(String::new, |p| p.to_uppercase().chain(letras).collect())
}

/// `_JournalEmpty`.
fn vacio(tema: &Tema) -> Div {
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::AUTO_STORIES_ROUNDED, tema.texto_suave).tam(46.0))
        .child(div().h(px(12.0)))
        .child(Texto::titulo_medio("Todavía no hay entradas", tema.texto_fuerte))
        .child(div().h(px(6.0)))
        .child(Texto::cuerpo("Escribe unas líneas sobre hoy, con tu ánimo y una foto si quieres.", tema.texto_suave));
    div().size_full().flex().items_center().justify_center().child(columna)
}

/// `_JournalMemories`: el año y el texto de cada recuerdo.
fn tarjeta_recuerdos(recuerdos: &[EntradaDiario], tema: &Tema, cx: &mut Context<PantallaDiario>) -> Div {
    let cabeza = div()
        .flex()
        .items_center()
        .child(Icono::new(i::HISTORY_ROUNDED, tema.acento))
        .child(div().w(px(8.0)))
        .child(Texto::titulo_medio("Hace tiempo, un día como hoy", tema.texto_fuerte));
    let filas = recuerdos.iter().map(|r| {
        let dia = r.fecha.dia();
        let (texto, color) = if r.texto.is_empty() { ("Sin texto".to_owned(), tema.texto_suave) } else { (r.texto.clone(), tema.texto_fuerte) };
        let encima = tema.velo_raton();
        div()
            .id(SharedString::from(format!("recuerdo-{}", r.id)))
            .flex()
            .items_start()
            .py(px(6.0))
            .rounded(px(14.0))
            .cursor_pointer()
            .hover(move |s| s.bg(encima))
            .on_click(cx.listener(move |p, _, window, cx| p.abrir(dia, window, cx)))
            .child(div().w(px(56.0)).flex_none().child(Texto::cuerpo(dia.year().to_string(), tema.acento).peso(800)))
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(texto, color).max_lineas(3)))
    });
    superficie(tema).p(px(18.0)).flex().flex_col().child(cabeza).child(div().h(px(10.0))).children(filas)
}

/// `_JournalMoodStrip`: una barra por día, más alta cuanto mejor el ánimo.
fn franja_animo(animos: &[(NaiveDate, usize)], tema: &Tema) -> Div {
    let barras = animos.iter().map(|&(dia, animo)| {
        let etiqueta = if animo == 0 { "sin indicar" } else { ETIQUETAS_ANIMO[animo - 1] };
        let color = if animo == 0 { tema.borde_panel } else { color_animo(animo) };
        let barra = div()
            .id(SharedString::from(format!("animo-{dia}")))
            .mx(px(3.0))
            .h(px(8.0 + animo as f32 * 7.0))
            .rounded(px(6.0))
            .bg(color)
            .tooltip(globo::de(format!("{}: {etiqueta}", formato::fecha_con_dia(dia))));
        div().flex_1().min_w_0().child(barra)
    });
    superficie(tema)
        .p(px(18.0))
        .flex()
        .flex_col()
        .child(Texto::new("Ánimo de las últimas dos semanas", tema.texto_fuerte).tam(14.0).peso(500).alto(20.0 / 14.0).espaciado(0.1))
        .child(div().h(px(12.0)))
        .child(div().flex().items_center().children(barras))
}

/// `_JournalEntryCard`: día, ánimo, el texto y la foto si la hay.
fn tarjeta(e: &EntradaDiario, tema: &Tema, cx: &mut Context<PantallaDiario>) -> Stateful<Div> {
    let dia = e.fecha.dia();
    let semana: String = formato::dia_largo(dia).chars().take(3).collect::<String>().to_uppercase();
    let mut fecha = div()
        .w(px(64.0))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .child(Texto::titular_pequeno(dia.day().to_string(), tema.texto_fuerte).peso(800))
        .child(Texto::new(semana, tema.texto_suave).tam(12.0));
    if e.animo() > 0 {
        fecha = fecha.child(div().h(px(6.0))).child(Icono::new(ICONOS_ANIMO[e.animo() - 1], color_animo(e.animo())));
    }
    let (texto, color) = if e.texto.is_empty() { ("Sin texto".to_owned(), tema.texto_suave) } else { (e.texto.clone(), tema.texto_fuerte) };
    // `InkWell` sobre el panel: el velo de «ratón encima» ya mezclado.
    let (panel, v) = (tema.panel, tema.velo_raton());
    let mezcla = |a: f32, b: f32| a * (1.0 - v.a) + b * v.a;
    let encima = Rgba { r: mezcla(panel.r, v.r), g: mezcla(panel.g, v.g), b: mezcla(panel.b, v.b), a: panel.a };
    div()
        .id(SharedString::from(format!("entrada-{}", e.id)))
        .p(px(16.0))
        .flex()
        .items_start()
        .bg(panel)
        .rounded(px(22.0))
        .cursor_pointer()
        .hover(move |s| s.bg(encima))
        .on_click(cx.listener(move |p, _, window, cx| p.abrir(dia, window, cx)))
        .child(fecha)
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(texto, color).alto(1.35).max_lineas(5)))
        .children(e.tiene_imagen().then(|| foto(e.ruta_miniatura())))
}

/// Foto de 84 × 84 recortada, con 14 de separación.
fn foto(relativa: &str) -> Div {
    let imagen = archivo_de(SECCION, relativa).map(|ruta| nitida(ruta).object_fit(ObjectFit::Cover).radio(14.0).with_fallback(|| div().into_any_element()));
    div().flex_none().flex().child(div().w(px(14.0))).child(div().size(px(84.0)).rounded(px(14.0)).overflow_hidden().children(imagen))
}

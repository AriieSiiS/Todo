//! Pestaña Récords y hábitos: récords, hábitos y tiempo por hora
//! (`_ReadingRecords`), o el mapa de día y hora (`_AnnualHabitMap`).

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Rgba, SharedString};
use todo_aplicacion::biblioteca::anual::{Anual, Record, DIAS_SEMANA};
use todo_aplicacion::biblioteca::estadisticas as est;
use todo_ui_kit::globo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::{con_alfa, mezclar_lineal};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::super::graficas;
use super::PantallaBiblioteca;

const ICONOS_RECORDS: [char; 5] = [i::WB_SUNNY_OUTLINED, i::BOLT_ROUNDED, i::MENU_BOOK_OUTLINED, i::STAR_OUTLINE_ROUNDED, i::LOCAL_FIRE_DEPARTMENT_OUTLINED];
const ICONOS_HABITOS: [char; 4] = [i::SCHEDULE_ROUNDED, i::EVENT_OUTLINED, i::TIMELAPSE_ROUNDED, i::SPEED_ROUNDED];
/// Alto de una línea de récord (texto de 15 a 1,5) con sus 10 de abajo.
const ALTO_RECORD: f32 = 15.0 * 1.5 + 10.0;

/// `_ReadingRecord`: icono, etiqueta de 170 y valor (en verde si abre un libro).
fn record(r: Record, icono: char, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let enlazado = r.obra.is_some();
    let color = if enlazado { tema.m3_primario } else { tema.m3_sobre_menu };
    let valor = div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .child(div().min_w_0().child(Texto::cuerpo(r.valor.clone(), color).peso(600).una_linea()))
        .children(enlazado.then(|| Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.m3_primario).tam(17.0)));
    let fila = div()
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.m3_primario).tam(18.0))
        .child(div().w(px(10.0)).flex_none())
        .child(div().w(px(170.0)).flex_none().child(Texto::pequeno(r.etiqueta, tema.m3_variante)))
        .child(valor);
    let Some(obra) = r.obra else { return div().pb(px(10.0)).child(fila).into_any_element() };
    let titulo = r.valor.split(" · ").next().unwrap_or_default().to_owned();
    let enlace = div()
        .id(SharedString::from(format!("record-{}", r.etiqueta)))
        .rounded(px(6.0))
        .cursor_pointer()
        .tooltip(globo::de(format!("Abrir ficha de {titulo}")))
        .on_click(cx.listener(move |p, _, window, cx| p.abrir_libro_anual(&obra, window, cx)))
        .child(fila);
    div().pb(px(10.0)).child(enlace).into_any_element()
}

fn columna(titulo: &'static str, tema: &Tema) -> Div {
    div().flex_1().min_w_0().h_full().flex().flex_col().child(div().pb(px(12.0)).child(Texto::titulo_medio(titulo, tema.m3_sobre_menu)))
}

pub fn records(datos: &Anual, alto: f32, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let izquierda = columna("Récords", tema).children(datos.records().into_iter().zip(ICONOS_RECORDS).map(|(r, icono)| record(r, icono, tema, cx)));
    let alto_barras = (alto - (17.0 * 1.5 + 12.0) - 4.0 * ALTO_RECORD - 4.0).max(0.0);
    let derecha = columna("Tus hábitos", tema)
        .children(datos.habitos().into_iter().zip(ICONOS_HABITOS).map(|(r, icono)| record(r, icono, tema, cx)))
        .child(div().h(px(4.0)))
        .child(div().h(px(alto_barras)).child(graficas::barras(&datos.barras_horas(), alto_barras, tema)));
    div().size_full().flex().items_start().child(izquierda).child(div().w(px(28.0)).flex_none()).child(derecha).into_any_element()
}

fn hora(h: usize) -> String {
    format!("{h:02}:00")
}

/// Color de una casilla: del gris al primario según la raíz de la parte.
fn tono(parte: f32, tema: &Tema) -> Rgba {
    mezclar_lineal(con_alfa(tema.m3_sobre_menu, 0.08), tema.m3_primario, parte.sqrt())
}

/// `_AnnualHabitMap`: 7 filas (días) × 24 columnas (horas).
pub fn mapa(habitos: &[[i64; 24]; 7], (ancho, alto): (f32, f32), tema: &Tema) -> AnyElement {
    let maximo = habitos.iter().flatten().copied().max().unwrap_or(0);
    let contenido = if maximo == 0 {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Texto::cuerpo("Aún no hay tiempo de lectura registrado.", tema.m3_sobre_menu))
            .into_any_element()
    } else {
        // Hueco de la tarjeta: 19 de relleno, título, subtítulo y 14.
        let interior = (ancho - 38.0, alto - 38.0 - 17.0 * 1.5 - 13.0 * 1.45 - 14.0);
        tabla(habitos, maximo, interior, tema).into_any_element()
    };
    graficas::tarjeta("Tiempo por día y hora", Some("Hora local · El color indica el tiempo leído"), contenido, tema).into_any_element()
}

fn tabla(habitos: &[[i64; 24]; 7], maximo: i64, (ancho, alto): (f32, f32), tema: &Tema) -> impl IntoElement {
    let compacto = ancho < 650.0;
    let primera = if compacto { 36.0 } else { 90.0 };
    let alto_fila = ((alto - 54.0) / 7.0).max(14.0);
    let cada = if compacto { 4 } else { 3 };
    let etiqueta = |texto: String| Texto::pequeno(texto, tema.m3_variante).una_linea();
    let horas = div().h(px(24.0)).flex().child(div().w(px(primera)).flex_none()).children((0..24).map(|h| {
        let rotulo = (h % cada == 0).then(|| div().absolute().left_0().top_0().h(px(24.0)).w(px(48.0)).flex().items_center().child(etiqueta(hora(h))));
        div().relative().flex_1().min_w_0().h(px(24.0)).children(rotulo)
    }));
    let fila = |dia: usize| {
        let nombre = if compacto { DIAS_SEMANA[dia].chars().take(3).collect() } else { DIAS_SEMANA[dia].to_owned() };
        let casillas = (0..24).map(move |h| {
            let segundos = habitos[dia][h];
            let aviso = format!("{} · {}–{} · {}", DIAS_SEMANA[dia], hora(h), hora(h + 1), est::duracion(segundos));
            div()
                .id(SharedString::from(format!("habito-{dia}-{h}")))
                .flex_1()
                .min_w_0()
                .p(px(1.5))
                .child(div().h(px(alto_fila - 3.0)).rounded(px(3.0)).bg(tono(segundos as f32 / maximo as f32, tema)))
                .tooltip(globo::de(aviso))
        });
        div().flex().items_center().child(div().w(px(primera)).flex_none().child(etiqueta(nombre))).children(casillas)
    };
    let muestra = |parte: f32| div().w(px(16.0)).h(px(13.0)).mr(px(3.0)).rounded(px(3.0)).bg(tono(parte, tema));
    let leyenda = div()
        .pt(px(9.0))
        .flex()
        .justify_end()
        .items_center()
        .child(etiqueta("0 min".to_owned()))
        .child(div().w(px(6.0)))
        .children([0.0, 0.12, 0.35, 0.65, 1.0].map(muestra))
        .child(etiqueta(est::duracion(maximo)));
    div().id("mapa-habitos").size_full().overflow_y_scroll().child(horas).children((0..7).map(fila)).child(leyenda)
}

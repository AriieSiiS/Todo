//! Pestaña Estadísticas de un libro (`BookStatisticsPanel`): cuatro cifras,
//! el selector de gráficas (calendario de calor, por días, por hora y por
//! meses) y cuatro notas.

use chrono::{Datelike, Duration, Local};
use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, IntoElement, SharedString};
use todo_aplicacion::biblioteca::estadisticas::{self as est, Barras, Calor, Estadisticas, MedidasCalor};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::globo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::ficha_ui::superficie;
use super::PantallaBiblioteca;

const VISTAS: [&str; 4] = ["Calendario de calor", "Por días", "Por hora", "Por meses"];
const MESES: [&str; 12] = ["Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic"];
const DIAS: [&str; 7] = ["L", "M", "X", "J", "V", "S", "D"];
const ICONOS: [char; 4] = [i::SCHEDULE_ROUNDED, i::AUTO_STORIES_OUTLINED, i::CALENDAR_TODAY_OUTLINED, i::LOCAL_FIRE_DEPARTMENT_OUTLINED];
/// Alturas fijas: cifras (con su borde), notas y selector con su hueco.
const ALTO_CIFRAS: f32 = 15.0 + 13.0 * 1.45 + 10.0 + 32.0 + 15.0;
const ALTO_NOTAS: f32 = 13.0 * 1.45 + 4.0 + 15.0 * 1.5;
const ALTO_SELECTOR: f32 = 3.0 + 6.0 + 12.0 * 1.5 + 6.0 + 3.0 + 14.0;
/// Título de una gráfica (`titleMedium`) y sus 14 de hueco.
const ALTO_TITULO: f32 = 17.0 * 1.5 + 14.0;

pub fn panel(e: &ElementoBiblioteca, vista: usize, (ancho, alto): (f32, f32), cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let hoy = Local::now().date_naive();
    let datos = Estadisticas::de(e, hoy);
    let compacto = alto < 380.0;
    let (hueco_arriba, hueco_abajo) = if compacto { (12.0, 10.0) } else { (24.0, 20.0) };
    let alto_grafica = (alto - ALTO_CIFRAS - hueco_arriba - hueco_abajo - ALTO_NOTAS - ALTO_SELECTOR).max(0.0);
    let grafica = match vista {
        1 => barras(&datos.por_dias(hoy), alto_grafica, &tema),
        2 => barras(&datos.por_hora(), alto_grafica, &tema),
        3 => meses(&datos.mensuales, &format!("Actividad de {}", datos.anio), alto_grafica, &tema),
        _ => calor(&datos, (ancho, alto_grafica), &tema),
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(cifras(&datos, &tema))
        .child(div().h(px(hueco_arriba)))
        .child(selector(vista, &tema, cx))
        .child(div().h(px(14.0)))
        .child(div().h(px(alto_grafica)).child(grafica))
        .child(div().h(px(hueco_abajo)))
        .child(notas(&datos, &tema))
        .into_any_element()
}

/// `_ReadingMetrics`: cuatro tarjetas iguales con 12 entre ellas.
fn cifras(datos: &Estadisticas, tema: &Tema) -> Div {
    let tarjeta = |(n, (etiqueta, valor)): (usize, (&'static str, String))| {
        let cabecera = div()
            .flex()
            .items_center()
            .child(Icono::new(ICONOS[n], tema.m3_primario).tam(17.0))
            .child(div().w(px(7.0)).flex_none())
            .child(div().flex_1().min_w_0().child(Texto::pequeno(etiqueta, tema.m3_variante).una_linea()));
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .p(px(15.0))
            .rounded(px(12.0))
            .bg(con_alfa(tema.m3_primario, 0.055))
            .child(borde_de_color(con_alfa(tema.m3_primario, 0.10), 12.0))
            .child(cabecera)
            .child(div().h(px(10.0)))
            .child(Texto::titular_pequeno(valor, tema.m3_sobre_menu).peso(800).una_linea())
    };
    div().flex().gap(px(12.0)).children(datos.cifras().into_iter().enumerate().map(tarjeta))
}

/// Las cuatro pestañas de gráfica sobre un fondo gris.
fn selector(elegida: usize, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let pestana = |(n, nombre): (usize, &&'static str)| {
        let activa = n == elegida;
        let color = if activa { tema.m3_primario } else { tema.m3_variante };
        let caja = div().id(SharedString::from(format!("vista-lectura-{n}"))).px(px(12.0)).py(px(6.0)).rounded(px(7.0)).cursor_pointer();
        let caja = if activa { caja.bg(superficie(tema)) } else { caja };
        caja.child(Texto::new(*nombre, color).tam(12.0).peso(if activa { 700 } else { 500 }))
            .on_click(cx.listener(move |p, _, _, cx| p.con_ficha(cx, |f| f.vista_estadisticas = n)))
    };
    let fila = div().flex().p(px(3.0)).rounded(px(9.0)).bg(con_alfa(tema.m3_sobre_menu, 0.06)).children(VISTAS.iter().enumerate().map(pestana));
    div().flex().child(fila)
}

/// `_ReadingNote` de dos en dos líneas, 28 entre ellas.
fn notas(datos: &Estadisticas, tema: &Tema) -> Div {
    let nota = |(etiqueta, valor): (&'static str, String)| {
        div()
            .flex()
            .flex_col()
            .child(Texto::pequeno(etiqueta, tema.m3_variante))
            .child(div().h(px(4.0)))
            .child(Texto::cuerpo(valor, tema.m3_sobre_menu).peso(600))
    };
    div().flex().flex_wrap().gap_x(px(28.0)).gap_y(px(8.0)).children(datos.notas().into_iter().map(nota))
}

fn titulo(texto: &str, tema: &Tema) -> Div {
    div().h(px(ALTO_TITULO)).child(Texto::titulo_medio(texto.to_owned(), tema.m3_sobre_menu))
}

/// Color de una barra: gris sin datos, primario al 65 % y entero la mayor.
fn color_barra(valor: i64, maximo: i64, tema: &Tema) -> gpui_kit::Rgba {
    match valor {
        0 => con_alfa(tema.m3_sobre_menu, 0.07),
        v if v == maximo => tema.m3_primario,
        _ => con_alfa(tema.m3_primario, 0.65),
    }
}

/// `_ReadingBars`: barras pegadas abajo con su rótulo cada tantas.
fn barras(b: &Barras, alto: f32, tema: &Tema) -> AnyElement {
    let maximo = b.valores.iter().copied().max().unwrap_or(0).max(1);
    let alto_barras = (alto - ALTO_TITULO - 6.0 - 14.0).max(0.0);
    let barra = |n: usize| {
        let valor = b.valores[n];
        let parte = if valor == 0 { 0.02 } else { 0.06 + 0.94 * valor as f32 / maximo as f32 };
        let rotulo = n
            .is_multiple_of(b.cada.max(1))
            .then(|| div().flex_none().w(px(40.0)).flex().justify_center().child(Texto::new(b.etiquetas[n].clone(), tema.m3_variante).tam(10.0)));
        div()
            .id(SharedString::from(format!("barra-{}-{n}", b.titulo)))
            .flex_1()
            .min_w_0()
            .px(px(1.5))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(alto_barras))
                    .flex()
                    .flex_col()
                    .justify_end()
                    .child(div().h(px(alto_barras * parte)).rounded(px(3.0)).bg(color_barra(valor, maximo, tema))),
            )
            .child(div().h(px(6.0)))
            .child(div().h(px(14.0)).flex().justify_center().children(rotulo))
            .tooltip(globo::de(b.avisos[n].clone()))
    };
    div().flex().flex_col().child(titulo(b.titulo, tema)).child(div().flex().items_end().children((0..b.valores.len()).map(barra))).into_any_element()
}

/// `_ReadingMonthlyChart`: doce columnas con su duración encima.
fn meses(valores: &[i64; 12], texto: &str, alto: f32, tema: &Tema) -> AnyElement {
    let maximo = valores.iter().copied().max().unwrap_or(0).max(1);
    let hueco = (alto - ALTO_TITULO - 8.0 - 11.0 * 1.5).max(0.0);
    let columna = |n: usize| {
        let valor = valores[n];
        let mayor = valor == maximo;
        let etiqueta = (valor > 0).then(|| {
            let color = if mayor { tema.m3_primario } else { tema.m3_variante };
            div().pb(px(4.0)).child(Texto::new(est::corta(valor), color).tam(11.0).peso(if mayor { 800 } else { 600 }).una_linea())
        });
        let libre = if valor > 0 { hueco - 11.0 * 1.5 - 4.0 } else { hueco };
        let parte = if valor == 0 { 0.025 } else { 0.08 + 0.92 * valor as f32 / maximo as f32 };
        let barra = div().w(gpui_kit::relative(0.7)).h(px(libre.max(0.0) * parte)).rounded(px(5.0)).bg(color_barra(valor, maximo, tema));
        div()
            .id(SharedString::from(format!("mes-lectura-{n}")))
            .flex_1()
            .min_w_0()
            .px(px(4.0))
            .flex()
            .flex_col()
            .items_center()
            .child(div().w_full().h(px(hueco)).flex().flex_col().justify_end().items_center().children(etiqueta).child(barra))
            .child(div().h(px(8.0)))
            .child(Texto::new(MESES[n], tema.m3_variante).tam(11.0))
            .tooltip(globo::de(format!("{} · {}", MESES[n], est::duracion(valor))))
    };
    div().flex().flex_col().child(titulo(texto, tema)).child(div().flex().items_end().children((0..12).map(columna))).into_any_element()
}

/// `_ReadingHeatmap` dentro de la ficha: las últimas semanas que caben.
fn calor(datos: &Estadisticas, hueco: (f32, f32), tema: &Tema) -> AnyElement {
    let diarios = &datos.resumen.diarios;
    let c = Calor::new(diarios, None, Local::now().date_naive());
    let m = c.medidas(hueco, false);
    let maximo = diarios.values().copied().max().unwrap_or(0).max(1);
    let rango = match (diarios.keys().next(), diarios.keys().next_back()) {
        (Some(a), Some(b)) => format!("{} – {}", est::fecha(*a), est::fecha(*b)),
        _ => String::new(),
    };
    let cabecera = div()
        .flex()
        .items_center()
        .child(Texto::titulo_medio("Calendario de lectura", tema.m3_sobre_menu))
        .child(div().flex_1())
        .children((!rango.is_empty()).then(|| Texto::pequeno(rango, tema.m3_variante)));
    let mut fila = div().flex().items_start().child(dias_semana(&m, tema));
    for semana in 0..m.mostradas {
        if semana > 0 {
            fila = fila.child(div().w(px(m.hueco)).flex_none());
        }
        fila = fila.child(columna_semana(datos, (&c, &m), semana, maximo, tema));
    }
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(cabecera)
        .child(div().h(px(14.0)))
        .child(div().flex_1().min_h_0().flex().items_center().justify_center().child(fila))
        .child(leyenda(maximo, tema))
        .into_any_element()
}

fn tono(segundos: i64, maximo: i64, tema: &Tema) -> gpui_kit::Rgba {
    est::tono(segundos, maximo).map_or(con_alfa(tema.m3_sobre_menu, 0.07), |alfa| con_alfa(tema.m3_primario, alfa))
}

fn celda(m: &MedidasCalor, color: gpui_kit::Rgba) -> Div {
    div().w(px(m.ancho_celda)).h(px(m.alto_celda)).flex_none().rounded(px(m.ancho_celda.min(m.alto_celda) * 0.22)).bg(color)
}

/// Columna de la izquierda con L, M, X…
fn dias_semana(m: &MedidasCalor, tema: &Tema) -> Div {
    let tam = if m.ancho_celda < 14.0 { 9.0 } else { 11.0 };
    let dia = |(fila, letra): (usize, &&'static str)| {
        div()
            .w(px(Calor::ANCHO_ETIQUETA))
            .h(px(m.alto_celda))
            .mb(px(if fila < 6 { m.hueco } else { 0.0 }))
            .flex()
            .items_center()
            .child(Texto::new(*letra, tema.m3_variante).tam(tam).alto(1.0).una_linea())
    };
    div().flex().flex_col().flex_none().child(div().h(px(20.0))).children(DIAS.iter().enumerate().map(dia))
}

/// Una semana: el mes si empieza uno y sus siete días.
fn columna_semana(datos: &Estadisticas, (c, m): (&Calor, &MedidasCalor), semana: usize, maximo: i64, tema: &Tema) -> Div {
    let mes = c.mes(m, semana, false);
    let nuevo = semana == 0 || mes != c.mes(m, semana - 1, false);
    let rotulo = nuevo.then(|| {
        div().absolute().left_0().top_0().w(px(60.0)).h(px(20.0)).flex().items_center().child(Texto::new(MESES[mes as usize - 1], tema.m3_variante).tam(11.0))
    });
    let dia = |fila: usize| {
        let fecha = m.inicio + Duration::days(7 * semana as i64 + fila as i64);
        let segundos = datos.resumen.diarios.get(&fecha).copied().unwrap_or(0);
        let paginas = datos.paginas_diarias.get(&fecha).copied().unwrap_or(0);
        let mut aviso = est::fecha(fecha);
        if segundos > 0 {
            aviso = format!("{aviso} · {} · {paginas} {}", est::duracion(segundos), est::etiqueta_unidad(datos.unidad, paginas != 1));
        }
        div()
            .id(SharedString::from(format!("dia-lectura-{}", fecha.num_days_from_ce())))
            .mb(px(if fila < 6 { m.hueco } else { 0.0 }))
            .child(celda(m, tono(segundos, maximo, tema)))
            .tooltip(globo::de(aviso))
    };
    div().flex().flex_col().flex_none().child(div().relative().w(px(m.ancho_celda)).h(px(20.0)).children(rotulo)).children((0..7).map(dia))
}

/// «Menos ▢▢▢▢▢ Más», a la derecha.
fn leyenda(maximo: i64, tema: &Tema) -> Div {
    let caja = |n: i64| div().w(px(14.0)).h(px(14.0)).mr(px(3.0)).rounded(px(3.0)).bg(tono(n * maximo / 4, maximo, tema));
    div()
        .flex()
        .justify_end()
        .items_center()
        .child(Texto::new("Menos", tema.m3_variante).tam(11.0))
        .child(div().w(px(6.0)))
        .children((0..5).map(caja))
        .child(div().w(px(3.0)))
        .child(Texto::new("Más", tema.m3_variante).tam(11.0))
}

//! Piezas de las estadísticas de lectura que comparten la ficha y «Tu año
//! de lectura»: cifras, pestañitas, barras, meses y calendario de calor.

use std::collections::BTreeMap;
use std::rc::Rc;

use chrono::{Datelike, Duration, NaiveDate};
use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, IntoElement, Rgba, SharedString};
use todo_aplicacion::biblioteca::estadisticas::{self as est, Barras, Calor, Estadisticas, HitosLectura, MarcaLectura, MedidasCalor};
use todo_ui_kit::globo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use super::ficha_ui::superficie;
use super::PantallaBiblioteca;

pub const MESES: [&str; 12] = ["Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic"];
const DIAS: [&str; 7] = ["L", "M", "X", "J", "V", "S", "D"];
/// Título de una gráfica (`titleMedium`) y sus 14 de hueco.
pub const ALTO_TITULO: f32 = 17.0 * 1.5 + 14.0;

/// Una cifra: icono, etiqueta, valor y, si se compara, la variación.
pub struct Cifra {
    pub icono: char,
    pub etiqueta: &'static str,
    pub valor: String,
    /// `None`: no se compara; `Some(None)`: sin datos del año anterior.
    pub comparacion: Option<Option<(String, bool)>>,
}

/// `_ReadingMetrics`: tarjetas iguales con 12 entre ellas.
pub fn cifras(lista: Vec<Cifra>, tema: &Tema) -> Div {
    let tarjeta = |c: Cifra| {
        let cabecera = div()
            .flex()
            .items_center()
            .child(Icono::new(c.icono, tema.m3_primario).tam(17.0))
            .child(div().w(px(7.0)).flex_none())
            .child(div().flex_1().min_w_0().child(Texto::pequeno(c.etiqueta, tema.m3_variante).una_linea()));
        let comparacion = c.comparacion.map(|cmp| {
            let (texto, color) = match cmp {
                None => ("Sin datos del año anterior".to_owned(), tema.m3_variante),
                Some((texto, true)) => (texto, argb(0xFF2E_7D32)),
                Some((texto, false)) => (texto, tema.peligro),
            };
            div().pt(px(4.0)).child(Texto::new(texto, color).tam(11.0).peso(600).una_linea())
        });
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
            .child(Texto::titular_pequeno(c.valor, tema.m3_sobre_menu).peso(800).una_linea())
            .children(comparacion)
    };
    div().flex().gap(px(12.0)).children(lista.into_iter().map(tarjeta))
}

type AlElegir = Rc<dyn Fn(&mut PantallaBiblioteca, usize, &mut Context<PantallaBiblioteca>)>;

/// `_MiniTabs`: pestañitas sobre un fondo gris.
pub fn pestanas((id, nombres): (&'static str, &[&'static str]), elegida: usize, al_elegir: AlElegir, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let pestana = |(n, nombre): (usize, &&'static str)| {
        let activa = n == elegida;
        let color = if activa { tema.m3_primario } else { tema.m3_variante };
        let caja = div().id(SharedString::from(format!("{id}-{n}"))).px(px(12.0)).py(px(6.0)).rounded(px(7.0)).cursor_pointer();
        let caja = if activa { caja.bg(superficie(tema)) } else { caja };
        let al_elegir = al_elegir.clone();
        caja.child(Texto::new(*nombre, color).tam(12.0).peso(if activa { 700 } else { 500 })).on_click(cx.listener(move |p, _, _, cx| al_elegir(p, n, cx)))
    };
    let fila = div().flex().flex_wrap().p(px(3.0)).rounded(px(9.0)).bg(con_alfa(tema.m3_sobre_menu, 0.06)).children(nombres.iter().enumerate().map(pestana));
    div().flex().child(fila)
}

pub fn titulo(texto: &str, tema: &Tema) -> Div {
    div().h(px(ALTO_TITULO)).child(Texto::titulo_medio(texto.to_owned(), tema.m3_sobre_menu))
}

/// Color de una barra: gris sin datos, primario al 65 % y entero la mayor.
fn color_barra(valor: i64, maximo: i64, tema: &Tema) -> Rgba {
    match valor {
        0 => con_alfa(tema.m3_sobre_menu, 0.07),
        v if v == maximo => tema.m3_primario,
        _ => con_alfa(tema.m3_primario, 0.65),
    }
}

fn icono_hito(marca: MarcaLectura, tam: f32, tema: &Tema) -> Icono {
    let (icono, color) = match marca {
        MarcaLectura::Inicio => (i::STAR_ROUNDED, argb(if tema.oscuro { 0xFFF7_D36B } else { 0xFF85_5700 })),
        MarcaLectura::Fin => (i::CHECK_CIRCLE_ROUNDED, tema.m3_primario),
    };
    Icono::new(icono, color).tam(tam)
}

fn leyenda_hitos(hitos: HitosLectura, tema: &Tema) -> Div {
    div().flex().flex_wrap().items_center().gap_x(px(14.0)).children(hitos.fechas().map(|(marca, dia)| {
        let etiqueta = match marca {
            MarcaLectura::Inicio => "Inicio",
            MarcaLectura::Fin => "Fin",
        };
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(icono_hito(marca, 13.0, tema))
            .child(Texto::new(format!("{etiqueta} · {}", est::fecha(dia)), tema.m3_variante).tam(11.0))
    }))
}

fn aviso_hitos(mut aviso: String, marcas: impl Iterator<Item = MarcaLectura>) -> String {
    for marca in marcas {
        aviso.push_str(" · ");
        aviso.push_str(marca.etiqueta());
    }
    aviso
}

/// Sitio para las marcas de inicio y fin encima de las barras: doble si
/// caen el mismo día.
fn alto_de_hitos(hitos: &HitosLectura, tam_marca: f32) -> f32 {
    if hitos.inicio.is_some() && hitos.inicio == hitos.fin {
        2.0 * tam_marca
    } else if hitos.fechas().next().is_some() {
        tam_marca
    } else {
        0.0
    }
}

/// `_ReadingBars`: barras pegadas abajo con su rótulo cada tantas.
pub fn barras(b: &Barras, alto: f32, tema: &Tema) -> AnyElement {
    let maximo = b.valores.iter().copied().max().unwrap_or(0).max(1);
    let hitos = b.dias.as_ref().map_or_else(HitosLectura::default, |dias| dias.hitos);
    let tam_marca = 13.0;
    let alto_hitos = alto_de_hitos(&hitos, tam_marca);
    let alto_barras = (alto - ALTO_TITULO - 6.0 - 14.0 - alto_hitos).max(0.0);
    let barra = |n: usize| {
        let valor = b.valores[n];
        let parte = if valor == 0 { 0.02 } else { 0.06 + 0.94 * valor as f32 / maximo as f32 };
        let dia = b.dias.as_ref().and_then(|dias| dias.fechas.get(n)).copied();
        let marcas = || dia.into_iter().flat_map(|dia| hitos.en(dia));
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
                    .h(px(alto_barras + alto_hitos))
                    .flex()
                    .flex_col()
                    .justify_end()
                    .children(marcas().map(|marca| div().flex().justify_center().child(icono_hito(marca, tam_marca, tema))))
                    .child(div().h(px(alto_barras * parte)).rounded(px(3.0)).bg(color_barra(valor, maximo, tema))),
            )
            .child(div().h(px(6.0)))
            .child(div().h(px(14.0)).flex().justify_center().children(rotulo))
            .tooltip(globo::de(aviso_hitos(b.avisos[n].clone(), marcas())))
    };
    let cabecera = div().flex().justify_between().items_start().child(titulo(b.titulo, tema)).child(leyenda_hitos(hitos, tema));
    div().flex().flex_col().child(cabecera).child(div().flex().items_end().children((0..b.valores.len()).map(barra))).into_any_element()
}

/// `_ReadingMonthlyChart`: doce columnas con su duración encima.
pub fn meses(valores: &[i64; 12], texto: &str, alto: f32, tema: &Tema) -> AnyElement {
    let columnas = valores.iter().zip(MESES).map(|(&valor, mes)| (mes.to_owned(), valor, None)).collect();
    grafica_meses(columnas, texto, HitosLectura::default(), alto, tema)
}

pub fn meses_libro(datos: &Estadisticas, alto: f32, tema: &Tema) -> AnyElement {
    let (hitos, meses) = datos.por_meses();
    let varios_anios = meses.iter().any(|m| m.fecha.year() != datos.anio);
    let titulo = if varios_anios { "Actividad mensual".to_owned() } else { format!("Actividad de {}", datos.anio) };
    let columnas = meses.into_iter().map(|m| {
        let mes = MESES[m.fecha.month0() as usize];
        let rotulo = if varios_anios { format!("{mes} {}", m.fecha.year()) } else { mes.to_owned() };
        (rotulo, m.segundos, m.marca)
    });
    grafica_meses(columnas.collect(), &titulo, hitos, alto, tema)
}

fn grafica_meses(columnas: Vec<(String, i64, Option<MarcaLectura>)>, texto: &str, hitos: HitosLectura, alto: f32, tema: &Tema) -> AnyElement {
    let maximo = columnas.iter().map(|(_, segundos, _)| *segundos).max().unwrap_or(0).max(1);
    let alto_hito = if hitos.inicio.is_some() { 17.0 } else { 0.0 };
    let hueco = (alto - ALTO_TITULO - 8.0 - 11.0 * 1.5 - alto_hito).max(0.0);
    let columna = |(n, (mes, valor, marca)): (usize, (String, i64, Option<MarcaLectura>))| {
        let mayor = valor == maximo;
        let etiqueta = (valor > 0).then(|| {
            let color = if mayor { tema.m3_primario } else { tema.m3_variante };
            div().pb(px(4.0)).child(Texto::new(est::corta(valor), color).tam(11.0).peso(if mayor { 800 } else { 600 }).una_linea())
        });
        let libre = if valor > 0 { hueco - 11.0 * 1.5 - 4.0 } else { hueco };
        let parte = if valor == 0 { 0.025 } else { 0.08 + 0.92 * valor as f32 / maximo as f32 };
        let barra = div().w(gpui_kit::relative(0.7)).h(px(libre.max(0.0) * parte)).rounded(px(5.0)).bg(color_barra(valor, maximo, tema));
        let aviso = aviso_hitos(format!("{mes} · {}", est::duracion(valor)), marca.into_iter());
        div()
            .id(SharedString::from(format!("mes-lectura-{n}")))
            .flex_1()
            .min_w_0()
            .px(px(4.0))
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w_full()
                    .h(px(hueco + alto_hito))
                    .flex()
                    .flex_col()
                    .justify_end()
                    .items_center()
                    .children(marca.map(|marca| div().pb(px(3.0)).child(icono_hito(marca, 14.0, tema))))
                    .children(etiqueta)
                    .child(barra),
            )
            .child(div().h(px(8.0)))
            .child(Texto::new(mes, tema.m3_variante).tam(11.0).una_linea())
            .tooltip(globo::de(aviso))
    };
    let cabecera = div().flex().justify_between().items_start().child(titulo(texto, tema)).child(leyenda_hitos(hitos, tema));
    div().flex().flex_col().child(cabecera).child(div().flex().items_end().children(columnas.into_iter().enumerate().map(columna))).into_any_element()
}

/// Lo que pinta el calendario de calor.
pub struct DatosCalor<'a> {
    pub diarios: &'a BTreeMap<NaiveDate, i64>,
    pub paginas: &'a BTreeMap<NaiveDate, i64>,
    pub unidad: &'static str,
    /// Hoy, del reloj del espacio.
    pub hoy: NaiveDate,
    pub hitos: HitosLectura,
}

/// `_ReadingHeatmap`. Sin intervalo (la ficha): título y las últimas
/// semanas que caben. Con intervalo (un año): sin título, todo el hueco.
pub fn calor(d: &DatosCalor, hueco: (f32, f32), intervalo: Option<(NaiveDate, NaiveDate)>, tema: &Tema) -> AnyElement {
    let expandir = intervalo.is_some();
    let c = Calor::new(d.diarios, intervalo.or_else(|| d.hitos.fin.map(|_| d.hitos.intervalo(d.diarios, d.hoy))), d.hoy);
    let m = c.medidas(hueco, expandir);
    let maximo = d.diarios.values().copied().max().unwrap_or(0).max(1);
    let mut fila = div().flex().items_start().child(dias_semana(&m, expandir, tema));
    let tam_mes = if expandir && hueco.0 < 480.0 { 9.0 } else { 11.0 };
    for semana in 0..m.mostradas {
        if semana > 0 {
            fila = fila.child(div().w(px(m.hueco)).flex_none());
        }
        fila = fila.child(columna_semana(d, (&c, &m), (semana, maximo, tam_mes, expandir), tema));
    }
    let cabecera = (!expandir).then(|| {
        let rango = (!d.diarios.is_empty() || d.hitos.fin.is_some())
            .then(|| Texto::pequeno(format!("{} – {}", est::fecha(c.primer_dia), est::fecha(c.ultimo_dia)), tema.m3_variante));
        let fila = div().flex().items_center().child(Texto::titulo_medio("Calendario de lectura", tema.m3_sobre_menu)).child(div().flex_1()).children(rango);
        div().pb(px(14.0)).child(fila)
    });
    div()
        .size_full()
        .flex()
        .flex_col()
        .children(cabecera)
        .child(div().flex_1().min_h_0().flex().items_center().justify_center().child(fila))
        .child(div().flex().items_center().justify_between().child(leyenda_hitos(d.hitos, tema)).child(leyenda(maximo, tema)))
        .into_any_element()
}

fn tono(segundos: i64, maximo: i64, tema: &Tema) -> Rgba {
    est::tono(segundos, maximo).map_or(con_alfa(tema.m3_sobre_menu, 0.07), |alfa| con_alfa(tema.m3_primario, alfa))
}

fn celda(m: &MedidasCalor, color: Rgba) -> Div {
    div().w(px(m.ancho_celda)).h(px(m.alto_celda)).flex_none().rounded(px(m.ancho_celda.min(m.alto_celda) * 0.22)).bg(color)
}

fn hitos_en_celda(hitos: HitosLectura, dia: NaiveDate, m: &MedidasCalor, tema: &Tema) -> Option<Div> {
    let cantidad = hitos.en(dia).count();
    if cantidad == 0 {
        return None;
    }
    let tam = ((m.ancho_celda - 4.0) / cantidad as f32).min(m.alto_celda - 4.0).clamp(0.0, 17.0);
    Some(div().flex().items_center().rounded(px(20.0)).bg(superficie(tema)).p(px(2.0)).children(hitos.en(dia).map(|marca| icono_hito(marca, tam, tema))))
}

/// Columna de la izquierda con L, M, X…
fn dias_semana(m: &MedidasCalor, expandir: bool, tema: &Tema) -> Div {
    let tam = if m.ancho_celda < 14.0 && !expandir { 9.0 } else { 11.0 };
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
fn columna_semana(d: &DatosCalor, (c, m): (&Calor, &MedidasCalor), (semana, maximo, tam_mes, expandido): (usize, i64, f32, bool), tema: &Tema) -> Div {
    let mes = c.mes(m, semana, expandido);
    let nuevo = semana == 0 || mes != c.mes(m, semana - 1, expandido);
    let rotulo = nuevo.then(|| {
        div()
            .absolute()
            .left_0()
            .top_0()
            .w(px(60.0))
            .h(px(20.0))
            .flex()
            .items_center()
            .child(Texto::new(MESES[mes as usize - 1], tema.m3_variante).tam(tam_mes))
    });
    let dia = |fila: usize| {
        let fecha = m.inicio + Duration::days(7 * semana as i64 + fila as i64);
        let caja = div().mb(px(if fila < 6 { m.hueco } else { 0.0 }));
        if c.fuera(fecha, expandido) {
            return caja.child(celda(m, argb(0x0000_0000))).into_any_element();
        }
        let segundos = d.diarios.get(&fecha).copied().unwrap_or(0);
        let paginas = d.paginas.get(&fecha).copied().unwrap_or(0);
        let mut aviso = est::fecha(fecha);
        if segundos > 0 {
            aviso = format!("{aviso} · {} · {paginas} {}", est::duracion(segundos), est::etiqueta_unidad(d.unidad, paginas != 1));
        }
        let celda = celda(m, tono(segundos, maximo, tema));
        let celda = if let Some(hitos) = hitos_en_celda(d.hitos, fecha, m, tema) { celda.flex().items_center().justify_center().child(hitos) } else { celda };
        caja.id(SharedString::from(format!("dia-lectura-{}", fecha.format("%Y%m%d"))))
            .child(celda)
            .tooltip(globo::de(aviso_hitos(aviso, d.hitos.en(fecha))))
            .into_any_element()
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

/// `_AnnualChartCard`: tarjeta con título, subtítulo y la gráfica.
pub fn tarjeta(titulo: &str, subtitulo: Option<&str>, contenido: impl IntoElement, tema: &Tema) -> Div {
    let subtitulo = subtitulo.map(|s| Texto::pequeno(s.to_owned(), tema.m3_variante));
    div()
        .relative()
        .size_full()
        .p(px(19.0))
        .flex()
        .flex_col()
        .rounded(px(16.0))
        .bg(superficie(tema))
        .child(borde_de_color(tema.m3_divisor, 16.0))
        .child(Texto::titulo_medio(titulo.to_owned(), tema.m3_sobre_menu).peso(800))
        .children(subtitulo)
        .child(div().h(px(14.0)))
        .child(div().flex_1().min_h_0().child(contenido))
}

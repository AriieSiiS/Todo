//! Diapositivas propias de videojuegos (`wrapped_juegos.dart`): logros,
//! racha, día de vicio, reloj, logro raro, top, al 100 % y horas.

use gpui_kit::{div, linear_color_stop, linear_gradient, point, prelude::*, px, AnyElement, BoxShadow, Div, ObjectFit, Rgba, Window};
use todo_aplicacion::wrapped::cifras::momento_de;
use todo_aplicacion::wrapped::juegos::{JuegoConLogros, ResumenJuegos};
use todo_aplicacion::wrapped::textos::{decimal, fecha_larga};
use todo_aplicacion::wrapped::Resumen;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::imagen::nitida;

use super::comun::centrado;
use super::graficas::calendario;
use super::libros::{cifra_con, dia_destacado, ranking, reloj_de, vacio, Dia, TextosReloj};
use super::piezas::{alto_de, cifra, deriva, entero, etiqueta, icono, marco, portada_obra, titular, titulo_obra, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL};
use super::Lista;
use crate::wrapped::lienzo::{blanco, color, Curva, Lienzo, Mov, BLANCO};
use crate::wrapped::piezas::{insignia, portada_con, ruta, Estilo, Paleta};

const ORO: u32 = 0xFFFF_D166;

/// Diapositivas comunes del final, en orden.
const FINALES: [&str; 13] =
    ["meses", "creador", "sagas", "generos", "epocas", "curiosidades", "notas", "propositos", "destacado", "comparativa", "perfil", "lo-que-viene", "resumen"];

/// Orden de las diapositivas de videojuegos.
pub(super) fn lista(d: &mut Lista<'_>, r: &Resumen<'_>) {
    let Resumen::Juegos(j) = r else { return };
    d.comunes("inicio");
    d.comunes("terminados");
    if j.hay_logros() {
        d.anadir("logros", Paleta::ORO, d.con(logros), 1.0);
        if j.logros_por_dia.len() >= 5 {
            let p = d.paleta(None);
            d.anadir("calendario", p, d.con(racha), 1.15);
        }
        if j.dia_record.is_some() && j.logros_dia_record >= 3 {
            let p = d.paleta(j.juego_dia_record);
            d.anadir("dia-record", p, d.con(vicio), 1.0);
        }
        if j.logros.len() >= 15 {
            d.anadir("reloj", Paleta::NOCHE, d.con(cuando), 1.0);
        }
        if j.logro_mas_raro.as_ref().is_some_and(|l| l.porcentaje_global.unwrap_or(100.0) < 25.0) {
            d.anadir("raro", Paleta::ORQUIDEA, d.con(raro), 1.0);
        }
        d.comunes("adivina");
        if j.por_logros.len() >= 3 {
            let p = d.paleta(j.por_logros.first().map(|e| e.juego));
            d.anadir("top-logros", p, d.con(top_logros), 1.15);
        }
    }
    if !j.completados.is_empty() {
        d.anadir("cien", Paleta::ORO, d.con(cien), 1.0);
    }
    if j.por_horas.len() >= 3 {
        let p = d.paleta(j.por_horas.first().map(|e| e.juego));
        d.anadir("horas", p, d.con(horas), 1.1);
    }
    for id in FINALES {
        d.comunes(id);
    }
}

fn de<'r, 'a>(r: &'r Resumen<'a>) -> Option<&'r ResumenJuegos<'a>> {
    match r {
        Resumen::Juegos(j) => Some(j),
        _ => None,
    }
}

/// `_IconoLogro`: el icono guardado en disco o un trofeo.
fn icono_logro(l: &Lienzo, fuente: Option<&str>, lado: f32) -> Div {
    let radio = lado * 0.18;
    let caja = div()
        .size(l.px(lado))
        .flex_none()
        .rounded(l.px(radio))
        .bg(blanco(0.12))
        .shadow(todo_ui_kit::sombra::sombras(&[(0x8800_0000, 20.0 * l.k, 10.0 * l.k)]))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center();
    match ruta(fuente) {
        Some(r) => caja.child(nitida(r).object_fit(ObjectFit::Cover).radio(radio * l.k)),
        None => caja.child(Icono::new(i::EMOJI_EVENTS_ROUNDED, blanco(0.7)).tam(lado * 0.5 * l.k)),
    }
}

/// Logros del año con un mosaico de sus iconos.
fn logros(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let n = j.logros.len();
    let iconos: Vec<&str> = j.logros.iter().rev().filter_map(|l| l.icono.as_deref()).take(24).collect();
    let juegos = j.por_logros.len();
    let texto = l
        .texto(format!("en {juegos} {}. Uno cada {} días de media.", if juegos == 1 { "juego" } else { "juegos" }, decimal(365.0 / n.max(1) as f64, 1)), 14.0)
        .color(blanco(0.7));
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 120.0 * 0.9 - 36.0 * 0.95 - 6.0 - alto_de(l, &texto, None, window) - 18.0;
    const COLUMNAS: usize = 6;
    let lado = (ANCHO_UTIL - (COLUMNAS - 1) as f32 * 8.0) / COLUMNAS as f32;
    let filas = (((caja + 8.0) / (lado + 8.0)).floor() as usize).max(1);
    let mostrados = &iconos[..iconos.len().min(filas * COLUMNAS)];
    let quieto = Mov { duracion: 0.1, dy: 0.0, dx: 0.0 };
    let paso = 0.3 / mostrados.len().max(1) as f32;
    let mosaico = div()
        .flex()
        .flex_wrap()
        .gap(l.px(8.0))
        .children(mostrados.iter().enumerate().map(|(k, f)| l.aparece_con(0.28 + k as f32 * paso, quieto, icono_logro(l, Some(f), lado))));
    let hijos = vec![
        etiqueta(l, 0.0, "Este año desbloqueaste").into_any_element(),
        cifra(l, 0.04, (n as f64, 120.0, ANCHO_UTIL), entero, window).into_any_element(),
        l.aparece(0.2, l.titular("logros", 36.0)).into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.24, texto).into_any_element(),
        l.alto(18.0).into_any_element(),
        div().flex_1().min_h_0().child(mosaico).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Calendario y racha de logros.
fn racha(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let dias = j.racha.dias;
    let rango = j.racha.inicio.zip(j.racha.fin);
    let mut hijos = vec![
        etiqueta(l, 0.0, "Tu racha de logros").into_any_element(),
        cifra_con(l, (dias as f64, 112.0, 200.0), (if dias == 1 { "día" } else { "días seguidos" }, 28.0, 12.0), 0.16, window).into_any_element(),
    ];
    let mut alto_texto = 0.0;
    if let Some((inicio, fin)) = rango {
        let total = j.logros_por_dia.len();
        let texto = if dias == 1 {
            format!("{total} días del año con algún logro.")
        } else {
            format!("Del {} al {}, sin un día sin logro. {total} días con logros en total.", fecha_larga(inicio, false), fecha_larga(fin, false))
        };
        let texto = l.texto(texto, 14.0).color(blanco(0.7));
        alto_texto = alto_de(l, &texto, None, window);
        hijos.push(l.aparece(0.22, texto).into_any_element());
    }
    hijos.push(l.alto(16.0).into_any_element());
    let alto = ALTO_UTIL - ALTO_ETIQUETA - 112.0 * 0.9 - alto_texto - 16.0;
    let valores = j.logros_por_dia.iter().map(|(d, n)| (*d, *n as f64)).collect();
    hijos.push(calendario(l, valores, j.comun.anio, rango, (ANCHO_UTIL, alto)).into_any_element());
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Tu día de vicio.
fn vicio(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let (Some(dia), Some(juego)) = (j.dia_record, j.juego_dia_record) else { return vacio() };
    let d = Dia {
        rotulo: "Tu día de vicio",
        dia,
        obra: juego,
        valor: j.logros_dia_record as f64,
        formato: |v| format!("{} logros", v.round() as i64),
        frase: "en un solo día con",
    };
    dia_destacado(r, l, &d, window)
}

/// Cuándo juegas.
fn cuando(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let (nombre, detalle, ic) = momento_de(&j.logros_por_hora);
    let horas = j.logros_por_hora.map(|n| n as f64);
    let dias = j.logros_por_dia_semana.map(|n| n as f64);
    let textos = TextosReloj { etiqueta: "Cuándo juegas", punta: "tu hora de más logros", dia: "tu día con más logros es el" };
    reloj_de(r, l, (horas, dias), (nombre, detalle, icono(ic), &textos), window)
}

/// Tu logro más raro, con rayos y halo dorado.
fn raro(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let Some(logro) = &j.logro_mas_raro else { return vacio() };
    let escala = (0.5 + 0.5 * l.tramo_con(0.1, 0.4, Curva::SalidaAtras)) * (1.0 + 0.04 * l.t);
    let halo = BoxShadow {
        color: Rgba { a: 0.55, ..color(ORO) }.into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: l.px(60.0),
        spread_radius: l.px(6.0),
        inset: false,
    };
    let icono = div().opacity(l.tramo(0.08, 0.2)).rounded(l.px(32.0)).shadow(vec![halo]).child(icono_logro(l, logro.icono.as_deref(), 150.0 * escala));
    let escena = div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .child(div().absolute().inset_0().opacity(l.tramo(0.15, 0.4)).child(super::comun4::rayos(l.t)))
        .child(centrado(icono));
    let mut hijos = vec![
        etiqueta(l, 0.0, "Tu logro más raro").into_any_element(),
        l.alto(8.0).into_any_element(),
        escena.into_any_element(),
        l.alto(10.0).into_any_element(),
        l.aparece(0.4, l.titular(logro.nombre.clone(), 30.0).centrado().max_lineas(2)).into_any_element(),
    ];
    if !logro.descripcion.is_empty() {
        hijos.push(
            l.aparece(0.45, div().pt(l.px(6.0)).child(l.serif(logro.descripcion.clone(), 16.0).color(blanco(0.7)).centrado().max_lineas(3))).into_any_element(),
        );
    }
    hijos.push(l.alto(14.0).into_any_element());
    let pct = decimal(logro.porcentaje_global.unwrap_or(0.0), 1);
    hijos.push(l.aparece(0.52, insignia(l, &format!("Solo el {pct} % de los jugadores lo tiene"), color(ORO), true)).into_any_element());
    hijos.push(l.alto(8.0).into_any_element());
    let pie = format!("{} · {}", logro.juego.titulo, fecha_larga(logro.cuando.date_naive(), false));
    hijos.push(l.aparece(0.58, l.texto(pie, 12.0).color(blanco(0.6)).centrado()).into_any_element());
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

/// Los que más logros te dieron.
fn top_logros(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let top: Vec<_> = j.por_logros.iter().take(5).collect();
    let maximo = top.first().map_or(1, |e| e.del_anio).max(1) as f32;
    let filas = top
        .iter()
        .map(|e| {
            (e.juego, e.del_anio as f32 / maximo, format!("{} este año · {} de {} ({} %)", e.del_anio, e.desbloqueados, e.total, e.porcentaje().round() as i64))
        })
        .collect();
    ranking(r, l, ("Los que más logros te dieron", "Tu top de logros"), filas)
}

/// Al 100 %: juegos con todos sus logros, en marco dorado.
fn cien(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let juegos: Vec<_> = j.completados.iter().take(6).collect();
    let n = juegos.len();
    let titulo = if n == 1 { "Todos los logros de un juego".to_owned() } else { format!("Todos los logros de {n} juegos") };
    let columnas = if n <= 2 { n.max(1) } else { 3 };
    let alto_titulo = alto_de(l, &l.titular(titulo.clone(), 32.0).alto(1.0), None, window);
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 6.0 - alto_titulo - 6.0 - 21.0 - 18.0;
    let filas = n.div_ceil(columnas) as f32;
    let ancho = 150.0_f32.min((ANCHO_UTIL - (columnas - 1) as f32 * 14.0) / columnas as f32).min(((caja - 14.0 * (filas - 1.0)) / filas - 44.0) / 1.5 + 6.0);
    let mov = Mov { duracion: 0.16, dy: 20.0, dx: 0.0 };
    let tarjetas = juegos.iter().enumerate().map(|(k, e)| l.aparece_con(0.2 + k as f32 * 0.07, mov, ficha_cien(l, e, k, ancho)));
    let hijos = vec![
        etiqueta(l, 0.0, "Al 100 %").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.04, &titulo, 32.0).into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.14, l.serif("Sin dejarte ni uno. Eso es dedicación.", 17.0).color(blanco(0.7))).into_any_element(),
        l.alto(18.0).into_any_element(),
        div().flex_1().min_h_0().flex().flex_wrap().justify_center().gap(l.px(14.0)).children(tarjetas).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Un juego al 100 %: portada en marco dorado que brilla, título y fecha.
fn ficha_cien(l: &Lienzo, e: &JuegoConLogros<'_>, k: usize, ancho: f32) -> Div {
    let brillo = BoxShadow {
        color: Rgba { a: 0.4 + 0.2 * deriva(l.t, k as f32), ..color(ORO) }.into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: l.px(24.0),
        spread_radius: px(0.0),
        inset: false,
    };
    let marco_oro = div()
        .p(l.px(3.0))
        .rounded(l.px(8.0))
        .bg(linear_gradient(90.0, linear_color_stop(color(0xFFFF_E08A), 0.0), linear_color_stop(color(0xFFB8_860B), 1.0)))
        .shadow(vec![brillo])
        .child(portada_obra(l, e.juego, ancho - 6.0, 5.0));
    let fecha = e.completado_en.map(|c| fecha_larga(c.date_naive(), false)).unwrap_or_default();
    div()
        .w(l.px(ancho))
        .flex()
        .flex_col()
        .items_center()
        .child(marco_oro)
        .child(l.alto(8.0))
        .child(l.texto(e.juego.titulo.clone(), 12.0).peso(800).centrado().max_lineas(2))
        .child(l.texto(format!("{} logros · {fecha}", e.total), 10.5).color(blanco(0.6)).centrado())
}

/// Horas en Steam de los juegos tocados este año.
fn horas(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(j) = de(r) else { return vacio() };
    let top: Vec<_> = j.por_horas.iter().take(5).collect();
    let maximo = top.first().and_then(|e| e.minutos).unwrap_or(1.0).max(1.0) as f32;
    let total = (j.minutos_jugados() / 60.0).round();
    let texto = l.texto(format!("acumuladas en los {} juegos que tocaste este año (desde que los tienes).", j.por_horas.len()), 13.0).color(blanco(0.7));
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 104.0 * 0.9 - alto_de(l, &texto, None, window) - 18.0;
    let fila_alto = caja / 5.0 - 8.0;
    let mut hijos = vec![
        etiqueta(l, 0.0, "Horas en Steam").into_any_element(),
        cifra_con(l, (total, 104.0, 200.0), ("horas", 32.0, 12.0), 0.18, window).into_any_element(),
        l.aparece(0.22, texto).into_any_element(),
        l.alto(18.0).into_any_element(),
    ];
    let lateral = Mov { duracion: 0.16, dy: 0.0, dx: -30.0 };
    for (k, e) in top.iter().enumerate() {
        let fila = fila_horas(l, e, (k, maximo), fila_alto);
        hijos.push(div().flex_1().min_h_0().child(l.aparece_con(0.26 + k as f32 * 0.06, lateral, fila).size_full()).into_any_element());
    }
    for _ in top.len()..5 {
        hijos.push(div().flex_1().into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Un juego con su portada, su barra de horas y cuántas.
fn fila_horas(l: &Lienzo, e: &JuegoConLogros<'_>, (k, maximo): (usize, f32), fila_alto: f32) -> Div {
    let minutos = e.minutos.unwrap_or(0.0) as f32;
    let parte = (minutos / maximo * l.tramo(0.3 + k as f32 * 0.06, 0.62 + k as f32 * 0.06)).max(0.04);
    let datos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .child(titulo_obra(l, &e.juego.titulo, 13.0, 1))
        .child(l.alto(6.0))
        .child(div().h(l.px(10.0)).w(gpui_kit::relative(parte)).rounded(l.px(5.0)).bg(if k == 0 { BLANCO } else { blanco(0.45) }));
    div()
        .size_full()
        .py(l.px(4.0))
        .flex()
        .items_center()
        .child(portada_con(l, e.juego.portada.as_deref(), &e.juego.titulo, (fila_alto / 1.5, fila_alto), (4.0, Estilo { sombra: false, gris: false })))
        .child(l.ancho(12.0))
        .child(datos)
        .child(l.ancho(8.0))
        .child(l.titular(format!("{} h", (minutos / 60.0).round() as i64), 20.0))
}

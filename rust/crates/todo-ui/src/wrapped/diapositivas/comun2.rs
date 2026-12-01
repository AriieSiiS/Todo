//! Diapositivas comunes, segunda parte: mes a mes, creador y sagas.

use chrono::Datelike;
use gpui_kit::{div, prelude::*, AnyElement, Div, Window};
use todo_aplicacion::wrapped::obras::{dia_terminado, Obra, Siguiente};
use todo_aplicacion::wrapped::textos::{capitalizar, nombre_mes, porcentaje};
use todo_aplicacion::wrapped::Resumen;
use todo_dominio::enumerados::EstadoBiblioteca;

use super::comun::centrado;
use super::piezas::{alto_de, deriva, encoger, etiqueta, etiqueta_de, marco, portada_obra, titular, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL};
use crate::wrapped::lienzo::{blanco, color, Curva, Lienzo, Mov, BLANCO};
use crate::wrapped::piezas::{insignia, portada};

/// 8. Mes a mes: el mes del año y dos estantes de seis meses.
pub(super) fn meses(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let por_mes = por_mes(&c.terminados);
    let peso = |m: usize| por_mes[m].len() as f64 * 1e9 + r.peso_mes(m);
    let mejor = (1..12).fold(0, |mejor, m| if peso(m) > peso(mejor) { m } else { mejor });
    let maximo = por_mes.iter().map(Vec::len).max().unwrap_or(1).max(1) as f32;
    let titulo = format!("{} fue tu mes", capitalizar(nombre_mes(mejor)));
    let detalle = l.texto(r.detalle_mes(mejor, por_mes[mejor].len()), 14.0).color(blanco(0.7));
    let caja = ALTO_UTIL
        - ALTO_ETIQUETA
        - 6.0
        - alto_de(l, &l.titular(titulo.clone(), 34.0).alto(1.0), None, window)
        - 6.0
        - alto_de(l, &detalle, None, window)
        - 18.0;
    const HUECO: f32 = 6.0;
    let ancho = (ANCHO_UTIL - 5.0 * HUECO) / 6.0;
    let alto_fila = (caja - 14.0) / 2.0;
    let alto = (ancho * 1.5).min((alto_fila - 30.0 - maximo * 3.0) / maximo);
    let mes = |m: usize| columna_mes(l, &por_mes[m], m, (ancho, alto, alto_fila), mejor);
    let estante = |fila: usize| div().flex().gap(l.px(HUECO)).children((fila..fila + 6).map(mes));
    let hijos = vec![
        etiqueta(l, 0.0, "Tu año, mes a mes").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.04, &titulo, 34.0).into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.14, detalle).into_any_element(),
        l.alto(18.0).into_any_element(),
        div().flex_1().min_h_0().flex().flex_col().child(estante(0)).child(l.alto(14.0)).child(estante(6)).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Terminados de cada mes.
fn por_mes<'a>(terminados: &[Obra<'a>]) -> [Vec<Obra<'a>>; 12] {
    let mut por_mes: [Vec<Obra<'a>>; 12] = Default::default();
    for o in terminados {
        if let Some(d) = dia_terminado(o) {
            por_mes[d.month0() as usize].push(*o);
        }
    }
    por_mes
}

/// Columna de un mes: sus portadas apiladas, la balda y el nombre.
fn columna_mes(l: &Lienzo, obras: &[Obra<'_>], m: usize, (ancho, alto, alto_fila): (f32, f32, f32), mejor: usize) -> Div {
    let caida = Mov { duracion: 0.12, dy: -50.0, dx: 0.0 };
    let pila = obras.iter().enumerate().rev().map(|(i, o)| {
        let tapa = portada(l, o.portada.as_deref(), &o.titulo, (alto / 1.5, alto), 3.0);
        div().pt(l.px(3.0)).child(l.aparece_con(0.2 + m as f32 * 0.025 + i as f32 * 0.03, caida, tapa))
    });
    let tinta = if m == mejor { BLANCO } else { blanco(0.54) };
    div()
        .w(l.px(ancho))
        .h(l.px(alto_fila))
        .flex()
        .flex_col()
        .justify_end()
        .items_center()
        .children(pila)
        .child(div().mt(l.px(4.0)).h(l.px(2.0)).w_full().bg(if m == mejor { BLANCO } else { blanco(0.24) }))
        .child(l.alto(4.0))
        .child(l.etiqueta(&nombre_mes(m)[..3], tinta).tam(8.5 * l.k))
}

/// 10. Autor, director o estudio del año, con sus obras en abanico.
pub(super) fn autor(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let k = r.rotulos();
    let autor = &c.creadores[0];
    let obras: Vec<Obra<'_>> = autor.obras.iter().rev().take(6).copied().collect();
    let otros: Vec<String> = c.creadores.iter().skip(1).filter(|a| a.obras.len() > 1).take(3).map(|a| format!("{} ({})", a.nombre, a.obras.len())).collect();
    let chapa = chapa_creadores(r);
    let nombre = l.titular(autor.nombre.clone(), 46.0).espaciado(-1.6 * l.k);
    let cuantas = l.serif(format!("{} {} este año", autor.obras.len(), k.varios), 20.0).color(blanco(0.7));
    let tambien = (!otros.is_empty()).then(|| l.texto(format!("También: {}", otros.join(" · ")), 12.5).color(blanco(0.7)));
    let alto_tambien = tambien.as_ref().map_or(0.0, |t| alto_de(l, t, None, window));
    let caja = ALTO_UTIL - 8.0 - ALTO_ETIQUETA - 8.0 - 46.0 * 0.95 - 25.0 - alto_tambien - 6.0 - 26.0;
    let ancho = (ANCHO_UTIL * 0.44).min(caja / 1.5 * 0.8);
    let n = obras.len();
    let centro = (n as f32 - 1.0) / 2.0;
    let mut abanico = div().relative().flex_1().min_h_0().w_full();
    for (i, o) in obras.iter().enumerate() {
        let rel = i as f32 - centro;
        let v = l.tramo_con(0.2 + i as f32 * 0.05, 0.5 + i as f32 * 0.05, Curva::SalidaAtras);
        let dx = rel * (ANCHO_UTIL - ancho) / (n.max(2) - 1) as f32 * v;
        let dy = rel.abs() * 10.0 + 3.0 * deriva(l.t, i as f32 * 0.7);
        let opacidad = l.tramo(0.18 + i as f32 * 0.05, 0.3 + i as f32 * 0.05);
        abanico = abanico.child(centrado(div().relative().left(l.px(dx)).top(l.px(dy)).opacity(opacidad).child(portada_obra(l, o, ancho, 6.0))));
    }
    let mut hijos = vec![
        etiqueta(l, 0.0, k.creador).into_any_element(),
        l.alto(8.0).into_any_element(),
        l.aparece(0.04, encoger(nombre, ANCHO_UTIL * l.k, 46.0 * l.k, window)).into_any_element(),
        l.aparece(0.12, cuantas).into_any_element(),
        abanico.into_any_element(),
    ];
    if let Some(t) = tambien {
        hijos.push(l.aparece(0.55, t).into_any_element());
    }
    hijos.push(l.alto(6.0).into_any_element());
    hijos.push(l.aparece(0.6, div().flex().child(insignia(l, &chapa, BLANCO, false))).into_any_element());
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// «n firmas en total · m nuevas».
fn chapa_creadores(r: &Resumen<'_>) -> String {
    let (c, k) = (r.comun(), r.rotulos());
    let nuevos = c.creadores.iter().filter(|a| a.nuevo).count();
    let total = c.creadores.len();
    let mut chapa = format!("{total} {} en total", if total == 1 { k.firma } else { k.firmas });
    if nuevos > 0 && nuevos < total {
        chapa.push_str(&format!(" · {nuevos} {}", if nuevos == 1 { k.nueva } else { k.nuevas }));
    }
    chapa
}

/// Entrega que aún no ha salido: tiene fecha prevista o sale más adelante.
pub(super) fn es_estreno(s: &Siguiente<'_>, anio: i32) -> bool {
    s.fecha_prevista.is_some() || s.anio_salida.unwrap_or(0) > i64::from(anio)
}

fn en_curso(s: &Siguiente<'_>) -> bool {
    s.libro.is_some_and(|l| l.estado == EstadoBiblioteca::EnCurso)
}

pub(super) fn texto_salida(s: &Siguiente<'_>, anio: i32) -> String {
    if let Some(libro) = s.libro.filter(|_| en_curso(s)) {
        return porcentaje(libro).map_or_else(|| "Ya estás con ella".to_owned(), |p| format!("Ya vas por el {p} %"));
    }
    if let Some(fecha) = &s.fecha_prevista {
        let fecha = fecha.find(" (").filter(|_| fecha.ends_with(')')).map_or(fecha.as_str(), |i| &fecha[..i]).trim();
        return if fecha.starts_with(|c: char| c.is_ascii_digit()) { format!("Llega el {fecha}") } else { format!("Llega: {fecha}") };
    }
    match s.anio_salida {
        Some(a) if a > i64::from(anio) => format!("Llega en {a}"),
        _ if s.libro.is_none() => "Ya está a la venta".to_owned(),
        _ => "Ya te espera en la estantería".to_owned(),
    }
}

/// 11. La saga que te atrapó: sus entregas, la siguiente y otras sagas.
pub(super) fn sagas(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let c = r.comun();
    let saga = &c.sagas[0];
    let siguiente = saga.siguiente.as_ref().filter(|s| es_estreno(s, c.anio) || en_curso(s));
    let n = saga.leidos.len();
    let hijos = vec![
        etiqueta(l, 0.0, "La saga que te atrapó").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, &saga.nombre, 36.0).into_any_element(),
        l.alto(4.0).into_any_element(),
        l.aparece(0.1, l.serif(format!("{n} {} este año", if n == 1 { "entrega" } else { "entregas" }), 18.0).color(blanco(0.7))).into_any_element(),
        l.alto(14.0).into_any_element(),
        entregas(l, &saga.leidos).into_any_element(),
        l.alto(16.0).into_any_element(),
    ];
    let mut hijos = hijos;
    if let Some(s) = siguiente {
        hijos.push(l.aparece(0.42, proxima(l, s, c.anio)).into_any_element());
    }
    hijos.push(div().flex_1().into_any_element());
    let otras: Vec<_> = c.sagas.iter().skip(1).filter(|s| s.leidos.len() >= 2).take(3).collect();
    if !otras.is_empty() {
        hijos.push(etiqueta_de(l, 0.55, "Otras sagas del año", blanco(0.54)).into_any_element());
        hijos.push(l.alto(6.0).into_any_element());
        for (i, s) in otras.iter().enumerate() {
            let n = s.leidos.len();
            let fila = div()
                .py(l.px(3.0))
                .flex()
                .items_center()
                .child(div().flex_1().min_w_0().child(l.texto(s.nombre.clone(), 14.0).peso(700).una_linea()))
                .child(l.texto(format!("{n} {}", if n == 1 { r.rotulos().uno } else { r.rotulos().varios }), 13.0).color(blanco(0.7)));
            hijos.push(l.aparece(0.58 + i as f32 * 0.04, fila).into_any_element());
        }
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Las entregas leídas, solapadas si no caben, con su número.
fn entregas(l: &Lienzo, leidos: &[Obra<'_>]) -> Div {
    const ANCHO: f32 = 80.0;
    let n = leidos.len();
    let paso = if n <= 1 { 0.0 } else { (ANCHO + 6.0).min((ANCHO_UTIL - ANCHO) / (n - 1) as f32) };
    let lateral = Mov { duracion: 0.16, dy: 0.0, dx: -30.0 };
    let mut caja = div().relative().h(l.px(128.0)).w_full();
    for (i, o) in leidos.iter().enumerate() {
        caja = caja.child(div().absolute().top_0().left(l.px(i as f32 * paso)).child(l.aparece_con(
            0.14 + i as f32 * 0.045,
            lateral,
            portada_obra(l, o, ANCHO, 4.0),
        )));
    }
    for (i, o) in leidos.iter().enumerate() {
        let Some(numero) = o.numero_saga else { continue };
        let circulo = div()
            .size(l.px(22.0))
            .rounded_full()
            .bg(BLANCO)
            .shadow(todo_ui_kit::sombra::sombras(&[(0x8A00_0000, 6.0 * l.k, 0.0)]))
            .flex()
            .items_center()
            .justify_center()
            .child(l.texto(numero.to_string(), 11.0).peso(800).color(color(0xFF00_0000)));
        let quieto = Mov { duracion: 0.16, dy: 0.0, dx: 0.0 };
        caja = caja.child(div().absolute().bottom(l.px(5.0)).left(l.px(i as f32 * paso + 5.0)).child(l.aparece_con(0.2 + i as f32 * 0.045, quieto, circulo)));
    }
    caja
}

/// Tarjeta «Prepárate» con la siguiente entrega.
fn proxima(l: &Lienzo, s: &Siguiente<'_>, anio: i32) -> Div {
    let datos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().flex().child(insignia(l, "PREPÁRATE", BLANCO, true)))
        .child(l.alto(6.0))
        .child(l.texto(format!("Entrega {}", s.numero), 11.0).peso(700).color(blanco(0.6)))
        .child(l.serif_recta(s.titulo.clone(), 16.0).max_lineas(2))
        .child(l.alto(2.0))
        .child(l.texto(texto_salida(s, anio), 12.0).peso(800));
    div()
        .p(l.px(12.0))
        .rounded(l.px(18.0))
        .bg(blanco(0.1))
        .border_1()
        .border_color(blanco(0.24))
        .flex()
        .items_center()
        .child(portada(l, s.portada.as_deref(), &s.titulo, (58.0, 87.0), 4.0))
        .child(l.ancho(12.0))
        .child(datos)
}

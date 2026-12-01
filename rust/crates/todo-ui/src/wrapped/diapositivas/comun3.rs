//! Diapositivas comunes, tercera parte: géneros, épocas, curiosidades,
//! notas y propósitos.

use gpui_kit::{canvas, div, fill, point, prelude::*, px, size, AnyElement, Bounds, Div, Window};
use todo_aplicacion::wrapped::obras::{Obra, Proposito};
use todo_aplicacion::wrapped::textos::decimal;
use todo_aplicacion::wrapped::Resumen;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;

use super::piezas::{alto_de, cifra, encoger, entero, etiqueta, icono, marco, portada_obra, titular, titulo_obra, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL};
use crate::wrapped::lienzo::{blanco, color, Curva, Lienzo, Mov, BLANCO};
use crate::wrapped::piezas::{estrellas, portada_con, Estilo};

/// Huecos de hasta siete burbujas: centro y radio relativos.
const HUECOS: [(f32, f32, f32); 7] =
    [(0.42, 0.40, 0.30), (0.80, 0.20, 0.17), (0.80, 0.62, 0.19), (0.20, 0.78, 0.16), (0.14, 0.14, 0.13), (0.55, 0.86, 0.12), (0.88, 0.93, 0.11)];

/// 12. Géneros: burbujas que saltan con el peso de cada género.
pub(super) fn generos(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let generos = &c.generos[..c.generos.len().min(HUECOS.len())];
    let maximo = generos[0].1.max(1) as f32;
    let primero = &generos[0].0;
    let detalle = l.serif(format!("en {} de tus {} {}", generos[0].1, c.terminados.len(), r.rotulos().varios), 18.0).color(blanco(0.7));
    let caja_alto =
        ALTO_UTIL - ALTO_ETIQUETA - 6.0 - alto_de(l, &l.titular(primero.clone(), 38.0).alto(1.0), None, window) - alto_de(l, &detalle, None, window) - 10.0;
    let base = ANCHO_UTIL.min(caja_alto);
    let mut caja = div().relative().flex_1().min_h_0().w_full();
    for (n, (nombre, cuenta)) in generos.iter().enumerate() {
        let (hx, hy, hr) = HUECOS[n];
        let proporcion = 0.6 + 0.4 * *cuenta as f32 / maximo;
        let radio = base * hr * if n == 0 { 1.0 } else { proporcion.max(0.8) };
        let v = l.tramo_con(0.18 + n as f32 * 0.06, 0.5 + n as f32 * 0.06, Curva::Elastica).max(0.0);
        let flota = 4.0 * super::piezas::deriva(l.t, n as f32 * 1.3);
        let burbuja = burbuja(l, (nombre, *cuenta), (n, generos.len()), (ANCHO_UTIL * hx, caja_alto * hy + flota), radio * v);
        caja = caja.child(burbuja);
    }
    let hijos = vec![
        etiqueta(l, 0.0, "Lo que más te tiró").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, primero, 38.0).into_any_element(),
        l.aparece(0.12, detalle).into_any_element(),
        l.alto(10.0).into_any_element(),
        caja.into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Burbuja de un género centrada en (x, y); la primera, blanca.
fn burbuja(l: &Lienzo, (nombre, cuenta): (&String, usize), (n, total): (usize, usize), (x, y): (f32, f32), visible: f32) -> Div {
    let (fondo, tinta, tinta_cifra) =
        if n == 0 { (BLANCO, color(0xFF00_0000), color(0x8A00_0000)) } else { (blanco(0.1 + 0.06 * (total - n) as f32), BLANCO, blanco(0.6)) };
    div()
        .absolute()
        .left(l.px(x - visible))
        .top(l.px(y - visible))
        .size(l.px(visible * 2.0))
        .rounded_full()
        .bg(fondo)
        .border_1()
        .border_color(blanco(0.3))
        .p(l.px(visible * 0.18))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(div().w(l.px(visible * 1.5)).child(l.texto(nombre.clone(), visible * 0.26).peso(800).alto(1.05).color(tinta).centrado().max_lineas(3)))
        .child(l.titular(cuenta.to_string(), visible * 0.34).color(tinta_cifra))
}

/// `_Extremo`: una obra con su etiqueta, título y un detalle.
pub fn extremo(l: &Lienzo, desde: f32, (rotulo, detalle): (&str, String), o: Obra<'_>, ancho: f32) -> Div {
    let columna = div()
        .flex()
        .flex_col()
        .child(l.etiqueta(rotulo, BLANCO).tam(9.5 * l.k))
        .child(l.alto(8.0))
        .child(portada_obra(l, o, ancho, 6.0))
        .child(l.alto(10.0))
        .child(titulo_obra(l, &o.titulo, 13.0, 2))
        .child(l.texto(detalle, 12.0).peso(700).color(blanco(0.7)));
    l.aparece_con(desde, Mov { duracion: 0.16, dy: 40.0, dx: 0.0 }, columna)
}

/// 13. Viaje en el tiempo: del más antiguo al más reciente.
pub(super) fn epocas(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let (Some(desde), Some(hasta), Some(antigua), Some(reciente)) = (c.anio_mas_antiguo, c.anio_mas_reciente, c.obra_mas_antigua, c.obra_mas_reciente) else {
        return div().into_any_element();
    };
    let anios: Vec<i64> = c.terminados.iter().filter_map(|o| o.ficha.anio_salida).filter(|a| *a > 0).collect();
    let media = (anios.iter().map(|a| i64::from(c.anio) - a).sum::<i64>() as f64 / anios.len().max(1) as f64).round() as i64;
    let rango = l.titular(format!("{desde} → {hasta}"), 54.0).espaciado(-2.0 * l.k);
    let fila = div()
        .flex()
        .items_end()
        .child(div().flex_1().child(extremo(l, 0.2, ("El más antiguo", format!("Publicado en {desde}")), antigua, 104.0)))
        .child(l.ancho(14.0))
        .child(div().flex_1().child(extremo(l, 0.28, ("El más reciente", format!("Publicado en {hasta}")), reciente, 104.0)));
    let hijos = vec![
        etiqueta(l, 0.0, "Viajaste en el tiempo").into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.03, encoger(rango, ANCHO_UTIL * l.k, 54.0 * l.k, window)).into_any_element(),
        l.aparece(0.1, l.serif(format!("{} años de historias en un solo año.", hasta - desde), 18.0).color(blanco(0.7))).into_any_element(),
        div().flex_1().into_any_element(),
        fila.into_any_element(),
        l.alto(22.0).into_any_element(),
        linea(l, anios, (desde, hasta)).into_any_element(),
        l.alto(12.0).into_any_element(),
        l.aparece(0.55, l.texto(format!("De media, tus {} tienen {media} años.", r.rotulos().varios), 13.0).color(blanco(0.7))).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// `_PintorLinea`: la línea del tiempo con un punto por obra.
fn linea(l: &Lienzo, anios: Vec<i64>, (desde, hasta): (i64, i64)) -> Div {
    let (k, t) = (l.k, l.t);
    let dibujo = canvas(
        |_, _, _| {},
        move |b: Bounds<gpui_kit::Pixels>, _, window, _| {
            let (x0, y0, ancho) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width));
            let y = y0 + f32::from(b.size.height) / 2.0;
            let v = crate::wrapped::lienzo::tramo(t, 0.3, 0.6, Curva::SalidaCubica);
            window.paint_quad(fill(Bounds::new(point(px(x0), px(y - k)), size(px(ancho * v), px(2.0 * k))), blanco(0.38)));
            let rango = (hasta - desde).max(1) as f32;
            let mut cuenta = std::collections::HashMap::new();
            for a in &anios {
                let x = (a - desde) as f32 / rango * ancho;
                let veces = cuenta.entry(*a).or_insert(-1);
                *veces += 1;
                let pila = (*veces).min(3) as f32;
                let r = 4.0 * k * crate::wrapped::lienzo::tramo(t, 0.32 + x / ancho * 0.3, 0.4 + x / ancho * 0.3, Curva::SalidaCubica);
                let centro = (x0 + x, y - pila * 7.0 * k);
                window.paint_quad(fill(Bounds::new(point(px(centro.0 - r), px(centro.1 - r)), size(px(2.0 * r), px(2.0 * r))), BLANCO).corner_radii(px(r)));
            }
        },
    );
    div().h(l.px(40.0)).w_full().child(dibujo.size_full())
}

/// 14. Datos curiosos: hasta cuatro tarjetas que entran de lado.
pub(super) fn curiosidades(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let datos: Vec<_> = r.curiosidades().into_iter().take(4).collect();
    let mut hijos = vec![
        etiqueta(l, 0.0, "Datos curiosos").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, "Lo que no sabías de tu año", 32.0).into_any_element(),
        l.alto(16.0).into_any_element(),
    ];
    for (n, (valor, texto, ic)) in datos.iter().enumerate() {
        let tarjeta = div()
            .size_full()
            .my(l.px(5.0))
            .px(l.px(16.0))
            .py(l.px(10.0))
            .rounded(l.px(20.0))
            .bg(blanco(0.1))
            .border_1()
            .border_color(blanco(0.14))
            .flex()
            .items_center()
            .child(Icono::new(icono(*ic), BLANCO).tam(26.0 * l.k))
            .child(l.ancho(14.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .child(encoger(l.titular(valor.clone(), 28.0), 210.0 * l.k, 28.0 * l.k, window))
                    .child(l.alto(2.0))
                    .child(l.texto(texto.clone(), 12.0).alto(1.2).color(blanco(0.7)).max_lineas(2)),
            );
        let lado = if n % 2 == 0 { -40.0 } else { 40.0 };
        let mov = Mov { duracion: 0.16, dy: 0.0, dx: lado };
        hijos.push(div().flex_1().min_h_0().child(l.aparece_con(0.14 + n as f32 * 0.08, mov, tarjeta).size_full()).into_any_element());
    }
    for _ in datos.len()..4 {
        hijos.push(div().flex_1().into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// 15. Tus notas: la media, el reparto por estrellas y la peor.
pub(super) fn notas(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let media = c.nota_media.unwrap_or(0.0);
    let maximo = c.notas_por_estrella.iter().copied().max().unwrap_or(1).max(1) as f32;
    let fila = div()
        .flex()
        .items_end()
        .child(cifra(l, 0.04, (media, 120.0, 200.0), |v| decimal(v, 1), window))
        .child(l.ancho(10.0))
        .child(div().pb(l.px(18.0)).child(l.aparece(0.18, estrellas(l, media, 22.0))));
    let mut hijos = vec![
        etiqueta(l, 0.0, "Tus notas").into_any_element(),
        fila.into_any_element(),
        l.aparece(0.2, l.serif(format!("de nota media en {} {} con nota", c.valorados().len(), r.rotulos().varios), 17.0).color(blanco(0.7)))
            .into_any_element(),
        l.alto(22.0).into_any_element(),
    ];
    for e in (1..=5).rev() {
        let n = c.notas_por_estrella[e - 1];
        let linea = barra_estrellas(l, e, n, maximo);
        hijos.push(linea.into_any_element());
    }
    hijos.push(div().flex_1().into_any_element());
    if let Some(peor) = c.peor_valorado {
        let caja = peor_valorado(l, peor);
        hijos.push(l.aparece(0.55, caja).into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Fila «e ★», su barra proporcional y cuántas hay.
fn barra_estrellas(l: &Lienzo, e: usize, n: usize, maximo: f32) -> Div {
    let avance = l.tramo(0.25 + (5 - e) as f32 * 0.05, 0.55 + (5 - e) as f32 * 0.05);
    let parte = (n as f32 / maximo * avance).max(0.02);
    let barra = div().h(l.px(18.0)).w(gpui_kit::relative(parte)).rounded(l.px(9.0)).bg(blanco(if n == 0 { 0.15 } else { 0.9 }));
    div()
        .py(l.px(5.0))
        .flex()
        .items_center()
        .child(div().w(l.px(34.0)).child(l.texto(format!("{e} ★"), 13.0).peso(800)))
        .child(div().flex_1().child(barra))
        .child(div().w(l.px(26.0)).child(l.texto(n.to_string(), 13.0).color(blanco(0.7)).a_la_derecha()))
}

/// «El que no te convenció»: portada, título y estrellas.
fn peor_valorado(l: &Lienzo, peor: Obra<'_>) -> Div {
    let datos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(l.etiqueta("El que no te convenció", BLANCO).tam(9.5 * l.k))
        .child(l.alto(4.0))
        .child(titulo_obra(l, &peor.titulo, 15.0, 2))
        .child(l.alto(2.0))
        .child(estrellas(l, peor.valoracion.unwrap_or(0.0), 14.0));
    div().flex().items_center().child(portada_obra(l, peor, 54.0, 4.0)).child(l.ancho(12.0)).child(datos)
}

/// 16. Propósitos: cuántos se cumplieron y sus portadas.
pub(super) fn propositos(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let todos = c.propositos_cumplidos == c.propositos;
    let lista = &c.lista_propositos[..c.lista_propositos.len().min(12)];
    let fila = div()
        .flex()
        .items_end()
        .child(cifra(l, 0.04, (c.propositos_cumplidos as f64, 120.0, 200.0), entero, window))
        .child(div().pb(l.px(16.0)).pl(l.px(8.0)).child(l.aparece(0.16, l.titular(format!("de {}", c.propositos), 40.0).color(blanco(0.6)).una_linea())));
    let texto = if todos {
        "¡Todos cumplidos! Lo que te propusiste, lo leíste.".to_owned()
    } else {
        format!("Te quedan {} para seguir en {}.", c.propositos - c.propositos_cumplidos, c.anio + 1)
    };
    let texto = l.serif(texto, 18.0).color(blanco(0.7));
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 120.0 * 0.9 - alto_de(l, &texto, None, window) - 18.0;
    let n = lista.len().max(1);
    let columnas = match n {
        0..=4 => n,
        5..=9 => 3,
        _ => 4,
    };
    let filas = n.div_ceil(columnas) as f32;
    let ancho = (ANCHO_UTIL - (columnas - 1) as f32 * 8.0) / columnas as f32;
    let alto = (ancho * 1.5).min((caja - 8.0 * (filas - 1.0)) / filas);
    let tapas = lista.iter().enumerate().map(|(n, p)| l.aparece_con(0.26 + n as f32 * 0.03, super::piezas::MOV_CORTO, tapa_proposito(l, p, alto)));
    let hijos = vec![
        etiqueta(l, 0.0, "Tus propósitos lectores").into_any_element(),
        fila.into_any_element(),
        l.aparece(0.2, texto).into_any_element(),
        l.alto(18.0).into_any_element(),
        div().flex_1().min_h_0().flex().flex_wrap().gap(l.px(8.0)).children(tapas).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Portada de un propósito: en gris si no se cumplió y con una marca si sí.
fn tapa_proposito(l: &Lienzo, p: &Proposito, alto: f32) -> Div {
    let estilo = Estilo { sombra: p.cumplido, gris: !p.cumplido };
    let mut tapa =
        div().relative().opacity(if p.cumplido { 1.0 } else { 0.38 }).child(portada_con(l, p.portada.as_deref(), &p.titulo, (alto / 1.5, alto), (4.0, estilo)));
    if p.cumplido {
        let marca = div()
            .absolute()
            .right(l.px(4.0))
            .top(l.px(4.0))
            .size(l.px(20.0))
            .rounded_full()
            .bg(BLANCO)
            .flex()
            .items_center()
            .justify_center()
            .child(Icono::new(i::CHECK_ROUNDED, color(0xFF00_0000)).tam(14.0 * l.k));
        tapa = tapa.child(marca);
    }
    tapa
}

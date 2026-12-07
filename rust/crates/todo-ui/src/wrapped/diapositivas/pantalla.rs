//! Diapositivas propias de series y películas (`wrapped_pantalla.dart`).

use gpui_kit::{div, prelude::*, AnyElement, Div, Window};
use todo_aplicacion::wrapped::obras::Obra;
use todo_aplicacion::wrapped::pantalla::ResumenPantalla;
use todo_aplicacion::wrapped::textos::{capitalizar, decimal, duracion_larga, fecha_larga, nombre_dia};
use todo_aplicacion::wrapped::Resumen;

use super::comun::{centrado, muro};
use super::comun3::extremo;
use super::libros::{cifra_con, vacio};
use super::piezas::{alto_de, cifra, deriva, etiqueta, marco, portada_obra, titular, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL};
use super::Lista;
use crate::wrapped::lienzo::{blanco, color, Curva, Lienzo, Mov, BLANCO};
use crate::wrapped::piezas::Paleta;

const AMARILLO: u32 = 0xFFFF_D166;
const VERDE: u32 = 0xFF06_D6A0;

/// Orden de las diapositivas de series y películas.
pub(super) fn lista(d: &mut Lista<'_>, r: &Resumen<'_>) {
    let Resumen::Pantalla(p) = r else { return };
    d.comunes("inicio");
    d.comunes("terminados");
    if p.minutos_totales() > 0 {
        d.anadir("pantalla", Paleta::NOCHE, d.con(horas), 1.0);
    }
    d.comunes("adivina");
    if let (Some(larga), Some(corta)) = (p.mas_larga, p.mas_corta) {
        if larga.id != corta.id {
            let c = d.paleta(Some(larga));
            d.anadir("extremos", c, d.con(extremos), 1.0);
        }
    }
    if p.comun.terminados_dia_record.len() >= 2 {
        let c = d.paleta(p.comun.terminados_dia_record.first().copied());
        d.anadir("maraton", c, d.con(maraton), 1.0);
    }
    if p.comun.terminados.len() >= 8 {
        let c = d.paleta(None);
        d.anadir("semana", c, d.con(sofa), 1.0);
    }
    d.comunes("meses");
    d.comunes("creador");
    if p.paises.len() >= 3 {
        d.anadir("paises", Paleta::OCEANO, d.con(paises), 1.0);
    }
    d.comunes("sagas");
    d.comunes("generos");
    if p.estrenos.len() >= 3 {
        let c = d.paleta(p.estrenos.last().copied());
        d.anadir("estrenos", c, d.con(estrenos), 1.0);
    }
    for id in ["epocas", "curiosidades", "notas", "propositos", "destacado", "comparativa", "perfil", "lo-que-viene", "resumen"] {
        d.comunes(id);
    }
}

fn de<'r, 'a>(r: &'r Resumen<'a>) -> Option<&'r ResumenPantalla<'a>> {
    match r {
        Resumen::Pantalla(p) => Some(p),
        _ => None,
    }
}

/// Las dos primeras palabras de una duración («3 h 20 min» → «3 h»).
fn corta(minutos: i64) -> String {
    duracion_larga(minutos * 60).split(' ').take(2).collect::<Vec<_>>().join(" ")
}

/// Frente a la pantalla: horas, reparto y una barra por tipo.
fn horas(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(p) = de(r) else { return vacio() };
    let total = p.minutos_totales();
    let horas = (total as f64 / 60.0).round();
    let fraccion = if total == 0 { 0.0 } else { p.minutos_peliculas as f32 / total as f32 };
    let aprox = p.hay_estimaciones;
    let cifra_horas = div()
        .flex()
        .items_end()
        .child(cifra(l, 0.04, (horas, 132.0, 200.0), move |v| format!("{}{}", if aprox { "≈" } else { "" }, v.round() as i64), window))
        .child(l.ancho(8.0))
        .child(div().pb(l.px(16.0)).child(l.aparece(0.2, l.titular("horas", 36.0))));
    let episodios = if p.episodios > 0 { format!(" y {} episodios registrados", p.episodios) } else { String::new() };
    let (np, ns) = (p.peliculas.len(), p.series.len());
    let mut hijos = vec![
        etiqueta(l, 0.0, "Frente a la pantalla").into_any_element(),
        cifra_horas.into_any_element(),
        l.aparece(0.24, l.texto(format!("Son {} días enteros de sofá{episodios}.", decimal(total as f64 / 1440.0, 1)), 14.0).color(blanco(0.7)))
            .into_any_element(),
        l.alto(22.0).into_any_element(),
        l.aparece(0.3, reparto(l, fraccion)).into_any_element(),
        div().flex_1().into_any_element(),
        barra(l, ("Películas", p.minutos_peliculas), format!("{np} {}", if np == 1 { "película" } else { "películas" }), AMARILLO, 0.36).into_any_element(),
        l.alto(10.0).into_any_element(),
        barra(l, ("Series", p.minutos_series), format!("{ns} {}", if ns == 1 { "temporada" } else { "temporadas" }), VERDE, 0.44).into_any_element(),
    ];
    if aprox {
        hijos.push(l.alto(10.0).into_any_element());
        hijos.push(l.aparece(0.52, l.texto("Calculado con la duración de cada ficha; donde falta, estimado.", 10.5).color(blanco(0.54))).into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Barra partida entre películas (amarillo) y series (verde).
fn reparto(l: &Lienzo, fraccion: f32) -> Div {
    div()
        .h(l.px(16.0))
        .w_full()
        .rounded(l.px(8.0))
        .overflow_hidden()
        .flex()
        .child(div().h_full().w(gpui_kit::relative(fraccion.max(0.001))).bg(color(AMARILLO)))
        .child(div().h_full().flex_1().bg(color(VERDE)))
}

/// Tarjeta de un tipo: su color, cuántas y el tiempo.
fn barra(l: &Lienzo, (titulo, minutos): (&str, i64), cuantas: String, c: u32, desde: f32) -> AnyElement {
    let caja = div()
        .p(l.px(14.0))
        .rounded(l.px(18.0))
        .bg(blanco(0.1))
        .border_1()
        .border_color(blanco(0.14))
        .flex()
        .items_center()
        .child(div().w(l.px(10.0)).h(l.px(44.0)).rounded(l.px(5.0)).bg(color(c)))
        .child(l.ancho(12.0))
        .child(div().flex_1().min_w_0().flex().flex_col().child(l.etiqueta(titulo, BLANCO).tam(9.5 * l.k)).child(l.alto(2.0)).child(l.titular(cuantas, 24.0)))
        .child(l.titular(corta(minutos), 22.0));
    l.aparece(desde, caja).into_any_element()
}

/// La más larga y la más corta.
fn extremos(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let Some(p) = de(r) else { return vacio() };
    let (Some(larga), Some(corta)) = (p.mas_larga, p.mas_corta) else { return vacio() };
    let (ml, mc) = (p.minutos_de(larga).minutos, p.minutos_de(corta).minutos.max(1));
    let fila = div()
        .flex()
        .items_end()
        .child(div().flex_1().child(extremo(l, 0.24, ("La más larga", duracion_larga(ml * 60)), larga, 132.0)))
        .child(l.ancho(14.0))
        .child(div().flex_1().child(extremo(l, 0.34, ("La más corta", duracion_larga(mc * 60)), corta, 96.0)));
    let hijos = vec![
        etiqueta(l, 0.0, "Palomitas para rato").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.04, &format!("De {} a {}", duracion_larga(mc * 60), duracion_larga(ml * 60)), 32.0).into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.14, l.serif(format!("La más larga dura {} veces lo que la más corta.", decimal(ml as f64 / mc as f64, 1)), 17.0).color(blanco(0.7)))
            .into_any_element(),
        div().flex_1().into_any_element(),
        fila.into_any_element(),
        div().flex_1().into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Tu maratón: el día con más títulos terminados.
fn maraton(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(p) = de(r) else { return vacio() };
    let Some(dia) = p.comun.dia_mas_terminados else { return vacio() };
    let obras: Vec<Obra<'_>> = p.comun.terminados_dia_record.iter().take(4).copied().collect();
    let minutos: i64 = obras.iter().map(|o| p.minutos.get(o.id.as_str()).map_or(0, |m| m.minutos)).sum();
    let fecha = capitalizar(&fecha_larga(dia, true));
    let nombres = l.texto(obras.iter().map(|o| o.titulo.as_str()).collect::<Vec<_>>().join(" · "), 13.0).centrado().max_lineas(3);
    let caja = ALTO_UTIL
        - ALTO_ETIQUETA
        - 10.0
        - alto_de(l, &l.titular(fecha.clone(), 30.0).alto(1.0), None, window)
        - 6.0
        - 22.0
        - alto_de(l, &nombres, None, window);
    let n = obras.len() as f32;
    let ancho = 150.0_f32.min(ANCHO_UTIL / (n * 0.62 + 0.4)).min(caja / 1.5 * 0.85);
    let mut abanico = div().relative().flex_1().min_h_0().w_full();
    for (i, o) in obras.iter().enumerate() {
        let rel = i as f32 - (n - 1.0) / 2.0;
        let v = l.tramo_con(0.2 + i as f32 * 0.08, 0.5 + i as f32 * 0.08, Curva::SalidaAtras);
        let (dx, dy) = (rel * ancho * 0.62 * v, rel.abs() * 14.0 + 3.0 * deriva(l.t, i as f32));
        let opacidad = l.tramo(0.18 + i as f32 * 0.08, 0.3 + i as f32 * 0.08);
        abanico = abanico.child(centrado(div().relative().left(l.px(dx)).top(l.px(dy)).opacity(opacidad).child(portada_obra(l, o, ancho, 6.0))));
    }
    let hijos = vec![
        etiqueta(l, 0.0, "Tu maratón").into_any_element(),
        l.alto(10.0).into_any_element(),
        l.revelado(&fecha, 0.04, 0.025, |s| l.titular(s, 30.0).alto(1.0)).justify_center().into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(
            0.12,
            l.serif(format!("{} títulos en un día · {}", p.comun.terminados_dia_record.len(), duracion_larga(minutos * 60)), 17.0).color(blanco(0.7)),
        )
        .into_any_element(),
        abanico.into_any_element(),
        l.aparece(0.5, nombres).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

/// Tu día de sofá: títulos terminados por día de la semana.
fn sofa(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(p) = de(r) else { return vacio() };
    let valores = p.terminados_por_dia_semana;
    let maximo = valores.iter().copied().max().unwrap_or(1).max(1) as f32;
    let mejor = (1..7).fold(0, |m, i| if valores[i] > valores[m] { i } else { m });
    let finde = valores[5] + valores[6];
    let total: usize = valores.iter().sum();
    let dia = nombre_dia(mejor);
    let plural = if dia.ends_with('s') { dia.to_owned() } else { format!("{dia}s") };
    let titulo = format!("Los {plural} son para ver algo");
    let texto = format!(
        "{} de tus {} títulos los terminaste en {dia}. {}",
        valores[mejor],
        p.comun.terminados.len(),
        if finde * 2 > total { "El fin de semana manda." } else { "Ni siquiera esperas al fin de semana." }
    );
    let texto = l.texto(texto, 14.0).color(blanco(0.7));
    let caja =
        ALTO_UTIL - ALTO_ETIQUETA - 6.0 - alto_de(l, &l.titular(titulo.clone(), 34.0).alto(1.0), None, window) - 6.0 - alto_de(l, &texto, None, window) - 22.0;
    let alto_max = 220.0_f32.min(caja - 50.0);
    let columnas = (0..7).map(|i| columna_dia(l, i, (valores[i], maximo), mejor, alto_max));
    let hijos = vec![
        etiqueta(l, 0.0, "Tu día de sofá").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.04, &titulo, 34.0).into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.14, texto).into_any_element(),
        l.alto(22.0).into_any_element(),
        div().flex_1().min_h_0().flex().items_end().gap(l.px(8.0)).children(columnas).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Columna de un día: cuántos, su barra y la inicial.
fn columna_dia(l: &Lienzo, i: usize, (valor, maximo): (usize, f32), mejor: usize, alto_max: f32) -> Div {
    let tinta = if i == mejor { BLANCO } else { blanco(0.54) };
    let v = l.tramo_con(0.2 + i as f32 * 0.04, 0.55 + i as f32 * 0.04, Curva::SalidaAtras);
    let alto = (alto_max * valor as f32 / maximo * v).max(6.0);
    div()
        .flex_1()
        .flex()
        .flex_col()
        .justify_end()
        .items_center()
        .child(l.texto(valor.to_string(), 12.0).peso(800).color(tinta))
        .child(l.alto(4.0))
        .child(div().w_full().h(l.px(alto)).rounded(l.px(10.0)).bg(if i == mejor { BLANCO } else { blanco(0.3) }))
        .child(l.alto(6.0))
        .child(l.texto(nombre_dia(i)[..1].to_uppercase(), 12.0).peso(800).color(tinta))
}

/// Vuelta al mundo: países de lo que viste.
fn paises(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(p) = de(r) else { return vacio() };
    let n = p.paises.len();
    let maximo = p.paises.first().map_or(1, |x| x.1).max(1) as f32;
    let mut hijos = vec![
        etiqueta(l, 0.0, "Vuelta al mundo").into_any_element(),
        cifra_con(l, (n as f64, 112.0, 200.0), (if n == 1 { "país" } else { "países" }, 32.0, 12.0), 0.18, window).into_any_element(),
        l.aparece(0.22, l.serif("detrás de lo que viste este año.", 18.0).color(blanco(0.7))).into_any_element(),
        l.alto(24.0).into_any_element(),
    ];
    let lateral = Mov { duracion: 0.16, dy: 0.0, dx: -30.0 };
    for (i, (pais, cuenta)) in p.paises.iter().take(6).enumerate() {
        let parte = (*cuenta as f32 / maximo * l.tramo(0.32 + i as f32 * 0.06, 0.62 + i as f32 * 0.06)).max(0.04);
        let fila = div()
            .flex()
            .items_center()
            .child(div().w(l.px(116.0)).child(l.texto(pais.clone(), 14.0).peso(800).una_linea()))
            .child(div().flex_1().child(div().h(l.px(14.0)).w(gpui_kit::relative(parte)).rounded(l.px(7.0)).bg(if i == 0 { BLANCO } else { blanco(0.45) })))
            .child(div().w(l.px(30.0)).child(l.texto(cuenta.to_string(), 13.0).peso(700).color(blanco(0.7)).a_la_derecha()));
        hijos.push(div().py(l.px(6.0)).child(l.aparece_con(0.28 + i as f32 * 0.06, lateral, fila)).into_any_element());
    }
    hijos.push(div().flex_1().into_any_element());
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Estrenos del año.
fn estrenos(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(p) = de(r) else { return vacio() };
    let obras: Vec<Obra<'_>> = p.estrenos.iter().rev().copied().collect();
    let frase = l.serif("Lo más nuevo no se te escapa.", 18.0).color(blanco(0.7));
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 112.0 * 0.9 - alto_de(l, &frase, None, window) - 16.0;
    let hijos = vec![
        etiqueta(l, 0.0, "Recién salidos del horno").into_any_element(),
        cifra_con(l, (p.estrenos.len() as f64, 112.0, 200.0), (&format!("estrenos de {}", p.comun.anio), 30.0, 12.0), 0.18, window).into_any_element(),
        l.aparece(0.22, frase).into_any_element(),
        l.alto(16.0).into_any_element(),
        div().flex_1().min_h_0().child(muro(l, &obras, 0.26, (ANCHO_UTIL, caja))).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

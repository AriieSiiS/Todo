//! El día récord y el reloj de lectura.

use super::*;

/// Un día récord: la fecha, la portada, una cifra y con qué fue.
pub(crate) struct Dia<'a> {
    pub rotulo: &'static str,
    pub dia: chrono::NaiveDate,
    pub obra: Obra<'a>,
    pub valor: f64,
    pub formato: fn(f64) -> String,
    pub frase: &'static str,
}

pub(crate) fn dia_destacado(r: &Resumen<'_>, l: &Lienzo, d: &Dia<'_>, window: &mut Window) -> AnyElement {
    let quieto = Mov { duracion: 0.16, dy: 0.0, dx: 0.0 };
    let final_ = encoger(l.titular((d.formato)(d.valor), 60.0), ANCHO_UTIL * l.k, 60.0 * l.k, window);
    let factor = final_.tamano() / (60.0 * l.k);
    let tiempo = l.contador(0.32, d.valor, d.formato, |s| l.titular(s, 60.0 * factor));
    let frase = div()
        .flex()
        .flex_wrap()
        .justify_center()
        .child(l.texto(format!("{}\u{a0}", d.frase), 14.0).color(blanco(0.7)))
        .child(l.serif(format!("«{}»", d.obra.titulo), 15.0));
    let hijos = vec![
        etiqueta(l, 0.0, d.rotulo).into_any_element(),
        l.alto(10.0).into_any_element(),
        l.revelado(&capitalizar(&fecha_larga(d.dia, true)), 0.05, 0.025, |s| l.titular(s, 30.0).alto(1.0)).justify_center().into_any_element(),
        l.alto(18.0).into_any_element(),
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .child(l.aparece_con(0.2, quieto, portada_obra(l, d.obra, 168.0, 8.0)))
            .into_any_element(),
        l.alto(18.0).into_any_element(),
        tiempo.into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.44, frase).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

/// Textos del reloj: etiqueta, bajo la hora punta y antes del día.
pub(crate) struct TextosReloj {
    pub etiqueta: &'static str,
    pub punta: &'static str,
    pub dia: &'static str,
}

pub(crate) fn reloj_de(
    r: &Resumen<'_>,
    l: &Lienzo,
    (horas, dias): ([f64; 24], [f64; 7]),
    (nombre, detalle, ic, textos): (&str, &str, char, &TextosReloj),
    window: &mut Window,
) -> AnyElement {
    let punta = (1..24).fold(0, |m, h| if horas[h] > horas[m] { h } else { m });
    let dia = (1..7).fold(0, |m, d| if dias[d] > dias[m] { d } else { m });
    let nombre_t = l.titular(nombre.to_owned(), 38.0).alto(1.0).centrado();
    let detalle = l.texto(format!("{detalle}, y {} {}.", textos.dia, nombre_dia(dia)), 14.0).color(blanco(0.7)).centrado();
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 8.0 - 10.0 - alto_de(l, &nombre_t, None, window) - 6.0 - alto_de(l, &detalle, None, window);
    let lado = ANCHO_UTIL.min(caja);
    let quieto = Mov { duracion: 0.16, dy: 0.0, dx: 0.0 };
    let centro = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(ic, BLANCO).tam(30.0 * l.k))
        .child(l.alto(4.0))
        .child(l.titular(format!("{punta:02}:00"), 34.0))
        .child(l.texto(textos.punta, 11.0).color(blanco(0.6)));
    let escena = div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .child(reloj(l, horas, lado))
        .child(super::super::comun::centrado(l.aparece_con(0.45, quieto, centro)));
    let hijos = vec![
        etiqueta(l, 0.0, textos.etiqueta).into_any_element(),
        l.alto(8.0).into_any_element(),
        escena.into_any_element(),
        l.alto(10.0).into_any_element(),
        l.revelado(nombre, 0.5, 0.025, |s| l.titular(s, 38.0).alto(1.0)).justify_center().into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.6, detalle).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

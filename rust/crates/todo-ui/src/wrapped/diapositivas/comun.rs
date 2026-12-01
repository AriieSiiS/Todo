//! Diapositivas comunes a todos los tipos (`wrapped_comun.dart`): portada,
//! terminados, resumen final y «sin datos». El resto está en `comun2`.

use gpui_kit::{div, prelude::*, AnyElement, Div, Window};
use todo_aplicacion::wrapped::obras::{Comun, Obra};
use todo_aplicacion::wrapped::Resumen;

use super::piezas::{alto_de, cifra, encoger, entero, etiqueta, marca_agua, marco, portada_obra, titular, Marca, ALTO_UTIL, ANCHO_UTIL, MOV_CORTO};
use super::{comun2, comun3, comun4, Lista, Pinta};
use crate::wrapped::lienzo::{blanco, Curva, Lienzo, Mov, BLANCO};
use crate::wrapped::piezas::{insignia, Paleta};
use todo_aplicacion::wrapped::cifras::perfil;

/// Paleta, dibujo y duración de una diapositiva común, si hay datos.
pub(super) fn elegir(d: &mut Lista<'_>, r: &Resumen<'_>, id: &str) -> Option<(Paleta, Pinta, f32)> {
    if !hay_datos(r, id) {
        return None;
    }
    let c = r.comun();
    Some(match id {
        "inicio" => (d.paleta(c.portada), inicio, 0.9),
        "terminados" => (d.paleta(c.terminados.last().copied()), terminados, 1.0),
        "meses" => (d.paleta(None), comun2::meses, 1.1),
        "creador" => (d.paleta(c.creadores[0].obras.last().copied()), comun2::autor, 1.0),
        "sagas" => (d.paleta(c.sagas[0].leidos.last().copied()), comun2::sagas, 1.15),
        "generos" => (d.paleta(None), comun3::generos, 1.0),
        "epocas" => (d.paleta(c.obra_mas_antigua), comun3::epocas, 1.0),
        "curiosidades" => (d.paleta(None), comun3::curiosidades, 1.1),
        "notas" => (Paleta::ORO, comun3::notas, 1.0),
        "propositos" => (d.paleta(None), comun3::propositos, 1.0),
        "destacado" => (d.paleta(c.destacado), comun4::destacado, 1.15),
        "perfil" => (d.paleta(None), comun4::perfil_, 1.0),
        "lo-que-viene" => (Paleta::AURORA, comun4::lo_que_viene, 1.1),
        _ => (d.paleta(c.portada), resumen, 1.4),
    })
}

/// Si una diapositiva común tiene datos suficientes para salir.
fn hay_datos(r: &Resumen<'_>, id: &str) -> bool {
    let c = r.comun();
    match id {
        "inicio" | "resumen" => true,
        "terminados" => !c.terminados.is_empty(),
        "meses" => hay_meses(c),
        "creador" => hay_creador(c),
        "sagas" => hay_sagas(c),
        "generos" => hay_generos(c),
        "epocas" => hay_epocas(r),
        "curiosidades" => r.curiosidades().len() >= 2,
        "notas" => c.valorados().len() >= 3,
        "propositos" => c.propositos >= 2,
        "destacado" => hay_destacado(c),
        "perfil" => perfil(r).1.len() >= 2,
        "lo-que-viene" => comun4::hay_futuro(r),
        _ => false,
    }
}

/// Al menos cuatro terminados repartidos en dos meses o más.
fn hay_meses(c: &Comun<'_>) -> bool {
    c.terminados.len() >= 4 && c.terminados_por_mes.iter().filter(|n| **n > 0).count() >= 2
}

/// El creador más repetido tiene al menos dos obras.
fn hay_creador(c: &Comun<'_>) -> bool {
    c.creadores.first().is_some_and(|a| a.obras.len() >= 2)
}

/// La saga principal tiene al menos dos obras terminadas.
fn hay_sagas(c: &Comun<'_>) -> bool {
    c.sagas.first().is_some_and(|s| s.leidos.len() >= 2)
}

/// Al menos tres géneros y el primero con dos obras.
fn hay_generos(c: &Comun<'_>) -> bool {
    c.generos.len() >= 3 && c.generos[0].1 >= 2
}

/// Hay destacado y, o más de un terminado, o tiene nota.
fn hay_destacado(c: &Comun<'_>) -> bool {
    c.destacado.is_some_and(|o| c.terminados.len() >= 2 || o.valoracion.is_some())
}

fn hay_epocas(r: &Resumen<'_>) -> bool {
    let c = r.comun();
    let con_anio = c.terminados.iter().filter(|o| o.ficha.anio_salida.unwrap_or(0) > 0).count();
    matches!((c.anio_mas_antiguo, c.anio_mas_reciente), (Some(a), Some(b)) if b - a >= 10) && con_anio >= 3
}

/// 1. Portada: la obra principal con otras en abanico, el año y el título.
fn inicio(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let Some(principal) = c.portada else { return sin_datos(r, l, window) };
    let otras: Vec<Obra<'_>> = r.destacables().into_iter().filter(|o| o.id != principal.id).take(4).collect();
    let titulo = c.ajustes.titulo.clone().unwrap_or_else(|| r.rotulos().titulo_inicio.to_owned());
    let zoom = (1.0 + 0.05 * l.t) * (0.82 + 0.18 * l.tramo_con(0.05, 0.35, Curva::SalidaAtras));
    let mut pila = div().relative().flex_1().min_h_0().w_full();
    for (i, o) in otras.iter().enumerate() {
        let (lado, fila) = (if i % 2 == 0 { -1.0 } else { 1.0 }, (i / 2) as f32);
        let avance = l.tramo(0.12 + i as f32 * 0.04, 0.5 + i as f32 * 0.04);
        let dx = lado * (92.0 + 26.0 * fila) * avance;
        let dy = 18.0 + 10.0 * fila + 4.0 * super::piezas::deriva(l.t, i as f32);
        let opacidad = 0.85 * l.tramo(0.1 + i as f32 * 0.04, 0.3 + i as f32 * 0.04);
        pila = pila.child(centrado(div().relative().left(l.px(dx)).top(l.px(dy)).opacity(opacidad).child(portada_obra(l, o, 120.0 - 12.0 * fila, 6.0))));
    }
    pila = pila.child(centrado(div().opacity(l.tramo(0.03, 0.18)).child(portada_obra(l, principal, 176.0 * zoom, 8.0))));
    let mut hijos =
        vec![etiqueta(l, 0.0, "Todo · Wrapped").into_any_element(), l.alto(6.0).into_any_element(), pila.into_any_element(), l.alto(18.0).into_any_element()];
    if let Some(nombre) = &c.ajustes.nombre {
        hijos.push(l.aparece(0.32, l.serif(format!("{nombre},"), 22.0).color(blanco(0.7))).into_any_element());
        hijos.push(l.alto(2.0).into_any_element());
    }
    let anio = l.titular(c.anio.to_string(), 116.0).alto(0.86).espaciado(-6.0 * l.k);
    hijos.push(l.aparece(0.36, encoger(anio, ANCHO_UTIL * l.k, 116.0 * l.k, window)).into_any_element());
    hijos.push(l.alto(6.0).into_any_element());
    hijos.push(titular(l, 0.46, &titulo, 30.0).into_any_element());
    hijos.push(l.alto(12.0).into_any_element());
    hijos.push(marca_agua(l, Marca::de(r)).into_any_element());
    marco(l, Marca::de(r), hijos, false).into_any_element()
}

/// Capa que centra a su hijo dentro de una pila.
pub fn centrado(hijo: impl IntoElement) -> Div {
    div().absolute().inset_0().flex().items_center().justify_center().child(hijo)
}

/// 2. Terminados: la cifra, la comparación con el año anterior y el muro.
fn terminados(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let n = c.terminados.len();
    let dif = n as i64 - c.terminados_anterior as i64;
    let k = r.rotulos();
    let comparacion = if c.terminados_anterior == 0 {
        "Tu primer año en Todo".to_owned()
    } else if dif == 0 {
        format!("Igual que en {}", c.anio - 1)
    } else {
        format!("{}{dif} respecto a {}", if dif > 0 { "+" } else { "" }, c.anio - 1)
    };
    let fila = div()
        .flex()
        .items_end()
        .child(cifra(l, 0.04, (n as f64, 132.0, 200.0), entero, window))
        .child(l.ancho(10.0))
        .child(div().pb(l.px(14.0)).child(l.aparece(0.2, l.titular(if n == 1 { k.uno } else { k.varios }, 34.0).una_linea())));
    let obras: Vec<Obra<'_>> = c.terminados.iter().rev().copied().collect();
    let hijos = vec![
        etiqueta(l, 0.0, k.terminaste).into_any_element(),
        fila.into_any_element(),
        l.aparece(0.26, div().flex().child(insignia(l, &comparacion, BLANCO, false))).into_any_element(),
        l.alto(16.0).into_any_element(),
        div().flex_1().min_h_0().child(muro(l, &obras, 0.3, (ANCHO_UTIL, 374.0))).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// `_Muro`: mosaico de portadas que llena el hueco y entra en cascada.
pub fn muro(l: &Lienzo, obras: &[Obra<'_>], desde: f32, (ancho_caja, alto_caja): (f32, f32)) -> Div {
    if obras.is_empty() {
        return div();
    }
    const HUECO: f32 = 6.0;
    let mut columnas = 1;
    let mut ancho = ancho_caja;
    for c in 1..=8 {
        let w = (ancho_caja - HUECO * (c as f32 - 1.0)) / c as f32;
        let filas = obras.len().div_ceil(c);
        columnas = c;
        ancho = w;
        if filas as f32 * (w * 1.5 + HUECO) - HUECO <= alto_caja {
            break;
        }
    }
    let caben = (((alto_caja + HUECO) / (ancho * 1.5 + HUECO)).floor() as usize).max(1) * columnas;
    let mostrados = &obras[..obras.len().min(caben)];
    let mov = Mov { duracion: 0.14, dy: 40.0, dx: 0.0 };
    let n = mostrados.len() as f32;
    // El medio píxel evita que el redondeo mande la última portada de cada fila a la siguiente.
    div()
        .flex()
        .flex_wrap()
        .gap(l.px(HUECO))
        .w(l.px(ancho_caja + 0.5))
        .children(mostrados.iter().enumerate().map(|(i, o)| l.aparece_con((desde + i as f32 * (0.3 / n)).min(0.7), mov, portada_obra(l, o, ancho, 4.0))))
}

/// Resumen final: el año, un muro de portadas, seis cifras y el mensaje.
fn resumen(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let c = r.comun();
    let datos: Vec<(String, String)> = r.datos_resumen().into_iter().take(6).collect();
    let mensaje = c.ajustes.mensaje_final.clone().unwrap_or_else(|| format!("Nos vemos en {}. Que sean aún más.", c.anio + 1));
    let cabeza = div()
        .flex()
        .items_end()
        .child(l.aparece(0.0, l.titular(c.anio.to_string(), 62.0).espaciado(-3.0 * l.k).una_linea()))
        .child(l.ancho(10.0))
        .child(div().pb(l.px(8.0)).child(l.aparece(0.05, encoger(l.serif(r.rotulos().en_resumen, 22.0), 200.0 * l.k, 22.0 * l.k, window))));
    let filas = datos.len().div_ceil(3) as f32;
    let alto_dato = (ANCHO_UTIL - 16.0) / 3.0 / 1.45;
    let texto_final = l.serif(mensaje, 16.0);
    let alto_rejilla = filas * alto_dato + (filas - 1.0).max(0.0) * 8.0;
    let alto_cabeza = alto_de(l, &l.titular(c.anio.to_string(), 62.0), None, window);
    let alto_muro = ALTO_UTIL - alto_cabeza - 12.0 - 14.0 - alto_rejilla - 12.0 - alto_de(l, &texto_final, None, window);
    let rejilla = div().flex().flex_wrap().gap(l.px(8.0)).children(datos.iter().enumerate().map(|(i, (valor, texto))| {
        let caja = div()
            .w(l.px((ANCHO_UTIL - 16.0) / 3.0))
            .h(l.px(alto_dato))
            .px(l.px(8.0))
            .py(l.px(6.0))
            .rounded(l.px(14.0))
            .bg(blanco(0.1))
            .flex()
            .flex_col()
            .justify_center()
            .child(encoger(l.titular(valor.clone(), 22.0), 80.0 * l.k, 22.0 * l.k, window))
            .child(l.texto(texto.clone(), 10.5).color(blanco(0.7)).max_lineas(2));
        l.aparece_con(0.4 + i as f32 * 0.04, MOV_CORTO, caja)
    }));
    let hijos = vec![
        cabeza.into_any_element(),
        l.alto(12.0).into_any_element(),
        div().flex_1().min_h_0().child(muro(l, &r.destacables(), 0.08, (ANCHO_UTIL, alto_muro))).into_any_element(),
        l.alto(14.0).into_any_element(),
        rejilla.into_any_element(),
        l.alto(12.0).into_any_element(),
        l.aparece(0.62, texto_final).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Sin nada que contar en el año.
pub(super) fn sin_datos(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let hijos = vec![
        div().flex_1().into_any_element(),
        l.aparece(0.0, l.titular(r.comun().anio.to_string(), 96.0)).into_any_element(),
        l.alto(12.0).into_any_element(),
        titular(l, 0.1, r.rotulos().sin_datos, 24.0).into_any_element(),
        div().flex_1().into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

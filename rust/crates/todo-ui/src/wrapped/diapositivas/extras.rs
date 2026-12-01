//! «¿A que no lo adivinas?» y «Frente al año anterior»
//! (`wrapped_extras.dart`).

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{div, point, prelude::*, px, AnyElement, BoxShadow, Div, MouseButton, Window};
use todo_aplicacion::wrapped::modelo::normalizar;
use todo_aplicacion::wrapped::obras::{dia_terminado, Obra};
use todo_aplicacion::wrapped::textos::{capitalizar, decimal, duracion_larga, fecha_larga, miles};
use todo_aplicacion::wrapped::Resumen;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;

use super::piezas::{deriva, etiqueta, marco, portada_obra, titular, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL};
use crate::wrapped::lienzo::{blanco, color, Lienzo, Mov, BLANCO};

/// Pregunta con tres portadas.
pub struct Pregunta<'a> {
    pub pregunta: String,
    pub opciones: Vec<Obra<'a>>,
    pub correcta: usize,
    pub detalle: String,
}

/// Orden estable de las opciones (siempre el mismo para el mismo año).
fn mezclar<'a>(mut obras: Vec<Obra<'a>>, semilla: u64) -> Vec<Obra<'a>> {
    let mut estado = semilla.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    for n in (1..obras.len()).rev() {
        estado = estado.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        obras.swap(n, (estado >> 33) as usize % (n + 1));
    }
    obras
}

pub fn pregunta<'a>(r: &Resumen<'a>) -> Option<Pregunta<'a>> {
    let (opciones, pregunta, detalle): (Vec<Obra<'a>>, String, String) = match r {
        Resumen::Libros(l) => {
            let mut orden = l.paginas_por_libro.clone();
            orden.sort_by_key(|(_, p)| std::cmp::Reverse(*p));
            let primero = orden.first()?.1;
            (orden.into_iter().take(3).map(|(o, _)| o).collect(), "¿Cuál fue tu libro más largo?".into(), format!("{} páginas", miles(primero)))
        }
        Resumen::Pantalla(p) => {
            let mut orden: Vec<Obra<'a>> = p.peliculas.iter().copied().filter(|o| p.minutos.get(o.id.as_str()).is_some_and(|m| !m.estimado)).collect();
            orden.sort_by_key(|o| std::cmp::Reverse(p.minutos_de(o).minutos));
            let minutos = p.minutos_de(orden.first()?).minutos;
            (orden.into_iter().take(3).collect(), "¿Cuál fue la película más larga que viste?".into(), duracion_larga(minutos * 60))
        }
        Resumen::Juegos(j) => (
            j.por_logros.iter().take(3).map(|e| e.juego).collect(),
            "¿Con qué juego conseguiste más logros?".into(),
            format!("{} logros este año", j.por_logros.first()?.del_anio),
        ),
        Resumen::General(g) => {
            let primero = *g.comun.terminados.first()?;
            let detalle = dia_terminado(primero).map(|d| format!("el {}", fecha_larga(d, false))).unwrap_or_default();
            (g.comun.terminados.iter().take(3).copied().collect(), format!("¿Qué fue lo primero que terminaste en {}?", g.comun.anio), detalle)
        }
    };
    if opciones.len() < 3 {
        return None;
    }
    let correcta = opciones[0];
    let n = opciones.len() as u64;
    let opciones = mezclar(opciones, (r.comun().anio as u64) * 31 + n);
    let correcta = opciones.iter().position(|o| o.id == correcta.id)?;
    Some(Pregunta { pregunta, opciones, correcta, detalle })
}

/// Se elige una portada y se revela la respuesta (sola, a mitad).
pub fn adivina(r: &Resumen<'_>, l: &Lienzo, window: &mut Window, elegida: &Rc<Cell<Option<usize>>>) -> AnyElement {
    let Some(p) = pregunta(r) else { return div().into_any_element() };
    let eleccion = elegida.get();
    let revelar = if eleccion.is_some() { 1.0 } else { l.tramo(0.62, 0.74) };
    let titulo = l.titular(p.pregunta.clone(), 30.0).alto(1.0).centrado();
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 8.0 - super::piezas::alto_de(l, &titulo, None, window) - 6.0 - 17.0 - 95.0;
    let ancho = ((ANCHO_UTIL - 24.0) / 3.0 - 6.0).min((caja - 46.0) / 1.5);
    let mov = Mov { duracion: 0.16, dy: 40.0, dx: 0.0 };
    let opciones = p.opciones.iter().enumerate().map(|(n, o)| {
        let opcion = opcion(l, o, ancho, (n, n == p.correcta, eleccion == Some(n)), revelar);
        let elegida = elegida.clone();
        let pulsable = div().on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            if elegida.get().is_none() {
                elegida.set(Some(n));
                window.refresh();
            }
        });
        l.aparece_con(0.16 + n as f32 * 0.06, mov, pulsable.child(opcion))
    });
    let pie = respuesta(l, &p, eleccion, revelar);
    let hijos = vec![
        etiqueta(l, 0.0, "¿A que no lo adivinas?").into_any_element(),
        l.alto(8.0).into_any_element(),
        l.revelado(&p.pregunta, 0.04, 0.025, |s| l.titular(s, 30.0).alto(1.0)).justify_center().into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.14, div().opacity(1.0 - revelar).child(l.texto("Toca una portada", 13.0).color(blanco(0.6)))).into_any_element(),
        div().flex_1().min_h_0().flex().items_center().justify_center().gap(l.px(12.0)).children(opciones).into_any_element(),
        pie.into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

/// La respuesta, que aparece al elegir (o sola a mitad): acierto, título y detalle.
fn respuesta(l: &Lienzo, p: &Pregunta<'_>, eleccion: Option<usize>, revelar: f32) -> Div {
    let correcta = p.opciones[p.correcta];
    let respuesta = match eleccion {
        None => "Era este",
        Some(e) if e == p.correcta => "¡Exacto!",
        Some(_) => "Casi, era este",
    };
    div()
        .relative()
        .top(l.px(20.0 * (1.0 - revelar)))
        .opacity(revelar)
        .flex()
        .flex_col()
        .items_center()
        .child(l.titular(respuesta, 30.0))
        .child(l.alto(4.0))
        .child(l.serif(format!("«{}»", correcta.titulo), 17.0).centrado().max_lineas(2))
        .child(l.texto(p.detalle.clone(), 13.0).color(blanco(0.7)))
}

/// `_OpcionAdivina`: la portada con su letra, que crece si es la buena.
fn opcion(l: &Lienzo, o: Obra<'_>, ancho: f32, (n, correcta, elegida): (usize, bool, bool), revelar: f32) -> Div {
    let escala = if correcta { 1.0 + 0.08 * revelar } else { 1.0 - 0.06 * revelar };
    let letra = (b'A' + n as u8) as char;
    let brillo = (correcta && revelar > 0.0).then(|| BoxShadow {
        color: blanco(0.5 * revelar).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: l.px(30.0),
        spread_radius: l.px(2.0),
        inset: false,
    });
    let acierto = correcta && revelar > 0.5;
    let chapa = div()
        .absolute()
        .left(l.px(-6.0))
        .top(l.px(-6.0))
        .size(l.px(26.0))
        .rounded_full()
        .bg(if acierto { color(0xFF06_D6A0) } else { BLANCO })
        .shadow(todo_ui_kit::sombra::sombras(&[(0x8A00_0000, 6.0 * l.k, 0.0)]))
        .flex()
        .items_center()
        .justify_center()
        .child(if acierto {
            Icono::new(i::CHECK_ROUNDED, color(0xFF00_0000)).tam(18.0 * l.k).into_any_element()
        } else {
            l.texto(letra.to_string(), 12.0).peso(800).color(color(0xFF00_0000)).into_any_element()
        });
    let marco_tapa = div()
        .relative()
        .rounded(l.px(8.0))
        .border(l.px(3.0))
        .border_color(if elegida { BLANCO } else { blanco(0.0) })
        .when_some(brillo, |d, b| d.shadow(vec![b]))
        .child(div().relative().top(l.px(3.0 * deriva(l.t, f32::from(letra as u8)))).child(portada_obra(l, o, ancho * escala, 6.0)))
        .child(chapa);
    div().opacity(if correcta { 1.0 } else { 1.0 - 0.6 * revelar }).child(marco_tapa)
}

/// Qué se mide, antes, ahora y cómo se escribe.
struct Fila {
    etiqueta: String,
    antes: f64,
    ahora: f64,
    formato: fn(f64) -> String,
}

fn entero(v: f64) -> String {
    miles(v.round() as i64)
}

fn nota(v: f64) -> String {
    format!("{} ★", decimal(v, 1))
}

fn fila(etiqueta: &str, antes: f64, ahora: f64) -> Fila {
    Fila { etiqueta: etiqueta.to_owned(), antes, ahora, formato: entero }
}

fn filas(r: &Resumen<'_>, a: &Resumen<'_>) -> Vec<Fila> {
    let (c, ca) = (r.comun(), a.comun());
    let mut filas = vec![fila(&capitalizar(r.rotulos().varios), ca.terminados.len() as f64, c.terminados.len() as f64)];
    match (r, a) {
        (Resumen::Libros(l), Resumen::Libros(la)) => {
            if l.paginas > 0 || la.paginas > 0 {
                filas.push(fila("Páginas", la.paginas as f64, l.paginas as f64));
            }
            if l.hay_kindle() || la.hay_kindle() {
                filas.push(fila("Horas en el Kindle", la.segundos as f64 / 3600.0, l.segundos as f64 / 3600.0));
            }
        }
        (Resumen::Pantalla(p), Resumen::Pantalla(pa)) => {
            filas.push(fila("Películas", pa.peliculas.len() as f64, p.peliculas.len() as f64));
            filas.push(fila("Series", pa.series.len() as f64, p.series.len() as f64));
            filas.push(fila("Horas de pantalla", pa.minutos_totales() as f64 / 60.0, p.minutos_totales() as f64 / 60.0));
        }
        (Resumen::Juegos(j), Resumen::Juegos(ja)) => filas.push(fila("Logros", ja.logros.len() as f64, j.logros.len() as f64)),
        (Resumen::General(g), Resumen::General(ga)) => {
            for (tipo, nombre) in [(TipoBiblioteca::Libro, "Libros"), (TipoBiblioteca::PeliSerie, "Series y pelis"), (TipoBiblioteca::Juego, "Juegos")] {
                filas.push(fila(nombre, ga.cuantos(tipo) as f64, g.cuantos(tipo) as f64));
            }
        }
        _ => {}
    }
    if let (Some(ahora), Some(antes)) = (c.nota_media, ca.nota_media) {
        filas.push(Fila { etiqueta: "Nota media".into(), antes, ahora, formato: nota });
    }
    filas.truncate(5);
    filas
}

/// Hay comparativa cuando el año anterior tiene datos de verdad.
pub fn hay_comparativa(anterior: &Resumen<'_>) -> bool {
    anterior.comun().terminados.len() >= 3
}

pub fn comparativa(r: &Resumen<'_>, a: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let (c, ca) = (r.comun(), a.comun());
    let k = r.rotulos();
    let dif = c.terminados.len() as i64 - ca.terminados.len() as i64;
    let titulo = if dif == 0 {
        format!("Igual que en {}", ca.anio)
    } else {
        let n = dif.unsigned_abs();
        format!("{n} {} {} que en {}", if n == 1 { k.uno } else { k.varios }, if dif > 0 { "más" } else { "menos" }, ca.anio)
    };
    let cabecera = div()
        .flex()
        .child(div().flex_1())
        .child(div().w(l.px(64.0)).flex().justify_end().child(l.etiqueta(&ca.anio.to_string(), blanco(0.54))))
        .child(div().w(l.px(92.0)).flex().justify_end().child(l.etiqueta(&c.anio.to_string(), BLANCO)));
    let mut hijos = vec![
        etiqueta(l, 0.0, &format!("Frente a {}", ca.anio)).into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.04, &titulo, 32.0).into_any_element(),
        l.alto(18.0).into_any_element(),
        l.aparece(0.12, cabecera).into_any_element(),
        l.alto(6.0).into_any_element(),
    ];
    let lateral = Mov { duracion: 0.16, dy: 0.0, dx: -30.0 };
    for (n, f) in filas(r, a).iter().enumerate() {
        hijos.push(l.aparece_con(0.16 + n as f32 * 0.07, lateral, fila_comparativa(l, f, 0.2 + n as f32 * 0.07)).into_any_element());
    }
    hijos.push(div().flex_1().into_any_element());
    let (antes, ahora) = (ca.generos.first().map(|g| g.0.clone()), c.generos.first().map(|g| g.0.clone()));
    if let (Some(antes), Some(ahora)) = (antes, ahora) {
        if normalizar(&antes) != normalizar(&ahora) {
            let fuerte = |s: String| l.texto(s, 13.0).peso(800);
            let suave = |s: &str| l.texto(s.to_owned(), 13.0).color(blanco(0.7));
            let frase = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_wrap()
                .child(suave("Cambiaste\u{a0}"))
                .child(fuerte(antes))
                .child(suave("\u{a0}por\u{a0}"))
                .child(fuerte(ahora))
                .child(suave("\u{a0}como género favorito."));
            let caja = div()
                .p(l.px(14.0))
                .rounded(l.px(18.0))
                .bg(blanco(0.1))
                .border_1()
                .border_color(blanco(0.24))
                .flex()
                .items_center()
                .child(Icono::new(i::SWAP_HORIZ_ROUNDED, BLANCO).tam(24.0 * l.k))
                .child(l.ancho(12.0))
                .child(frase);
            hijos.push(l.aparece(0.6, caja).into_any_element());
        }
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

fn fila_comparativa(l: &Lienzo, f: &Fila, desde: f32) -> Div {
    let sube = f.ahora > f.antes;
    let igual = (f.ahora - f.antes).abs() < 1e-9;
    let pct = (f.antes != 0.0).then(|| ((f.ahora - f.antes) / f.antes * 100.0).round() as i64);
    let tinta = if igual {
        blanco(0.54)
    } else if sube {
        color(0xFF06_D6A0)
    } else {
        color(0xFFFF_6B6B)
    };
    let mut nombre = div().flex_1().min_w_0().flex().flex_col().child(l.texto(f.etiqueta.clone(), 13.0).peso(800).una_linea());
    if let (false, Some(p)) = (igual, pct) {
        nombre = nombre.child(l.texto(format!("{}{p} %", if sube { "+" } else { "" }), 11.0).peso(800).color(tinta));
    }
    let flecha = if igual {
        i::REMOVE_ROUNDED
    } else if sube {
        i::NORTH_EAST_ROUNDED
    } else {
        i::SOUTH_EAST_ROUNDED
    };
    let formato = f.formato;
    div()
        .my(l.px(5.0))
        .px(l.px(14.0))
        .py(l.px(12.0))
        .rounded(l.px(16.0))
        .bg(blanco(0.08))
        .flex()
        .items_center()
        .child(nombre)
        .child(div().w(l.px(50.0)).flex().justify_end().child(l.texto(formato(f.antes), 15.0).color(blanco(0.54))))
        .child(div().w(l.px(28.0)).flex().justify_center().child(Icono::new(flecha, tinta).tam(16.0 * l.k)))
        .child(div().w(l.px(64.0)).flex().justify_end().child(l.contador(desde, f.ahora, formato, |s| l.titular(s, 22.0).una_linea())))
}

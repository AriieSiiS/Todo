//! Diapositivas comunes, cuarta parte: lo mejor del año, perfil y lo que
//! viene.

use gpui_kit::{canvas, div, linear_color_stop, linear_gradient, point, prelude::*, px, AnyElement, BoxShadow, Div, Hsla, PathBuilder, Window};
use todo_aplicacion::wrapped::cifras::perfil;
use todo_aplicacion::wrapped::obras::{Obra, Siguiente};
use todo_aplicacion::wrapped::textos::{porcentaje, Rotulos};
use todo_aplicacion::wrapped::Resumen;
use todo_dominio::enumerados::EstadoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;

use super::comun::centrado;
use super::comun2::{es_estreno, texto_salida};
use super::piezas::{alto_de, etiqueta, marco, portada_obra, titular, titulo_obra, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL};
use crate::wrapped::lienzo::{blanco, Curva, Lienzo, BLANCO};
use crate::wrapped::piezas::{color_de, estrellas, insignia, portada, portada_con, Estilo};

/// 18. Lo mejor del año: la portada con rayos y su halo de color.
pub(super) fn destacado(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let c = r.comun();
    let Some(obra) = c.destacado else { return div().into_any_element() };
    let halo: Hsla = color_de(obra.portada.as_deref()).unwrap_or(BLANCO).into();
    let escala = (0.6 + 0.4 * l.tramo_con(0.12, 0.42, Curva::SalidaAtras)) * (1.0 + 0.03 * l.t);
    let sombra = BoxShadow { color: Hsla { a: 0.7, ..halo }, offset: point(px(0.0), px(0.0)), blur_radius: l.px(60.0), spread_radius: l.px(4.0), inset: false };
    let tapa = div().opacity(l.tramo(0.1, 0.2)).rounded(l.px(10.0)).shadow(vec![sombra]).child(portada_obra(l, obra, 196.0 * escala, 8.0));
    let escena =
        div().relative().flex_1().min_h_0().w_full().child(div().absolute().inset_0().opacity(l.tramo(0.15, 0.4)).child(rayos(l.t))).child(centrado(tapa));
    let mut hijos = vec![
        etiqueta(l, 0.0, r.rotulos().destacado).into_any_element(),
        l.alto(8.0).into_any_element(),
        escena.into_any_element(),
        l.alto(14.0).into_any_element(),
    ];
    hijos.push(l.aparece(0.42, titulo_obra(l, &obra.titulo, 24.0, 3).centrado()).into_any_element());
    if let Some(autor) = &obra.ficha.author {
        hijos.push(l.aparece(0.46, l.texto(autor.clone(), 13.0).color(blanco(0.7))).into_any_element());
    }
    hijos.push(l.alto(10.0).into_any_element());
    if let Some(nota) = obra.valoracion {
        hijos.push(l.aparece(0.5, estrellas(l, nota, 24.0)).into_any_element());
    }
    hijos.push(l.alto(10.0).into_any_element());
    let chips = div().flex().flex_wrap().justify_center().gap(l.px(8.0)).children(r.chips(obra).iter().map(|d| insignia(l, d, BLANCO, false)));
    hijos.push(l.aparece(0.56, chips).into_any_element());
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

/// `_PintorRayos`: 18 rayos que giran despacio y se desvanecen al alejarse.
pub(super) fn rayos(t: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (cx, cy) = (f32::from(b.center().x), f32::from(b.center().y));
            let radio = f32::from(b.size.width).max(f32::from(b.size.height));
            const RAYOS: usize = 18;
            const BANDAS: usize = 6;
            let giro = t * 0.5;
            let ancho = std::f32::consts::PI / RAYOS as f32 * 0.5;
            for n in 0..RAYOS {
                let a = giro + n as f32 / RAYOS as f32 * std::f32::consts::TAU;
                for banda in 0..BANDAS {
                    let (r0, r1) = (radio * 0.6 * banda as f32 / BANDAS as f32, radio * 0.6 * (banda + 1) as f32 / BANDAS as f32);
                    let p = |r: f32, d: f32| point(px(cx + (a + d).cos() * r), px(cy + (a + d).sin() * r));
                    let mut trazo = PathBuilder::fill();
                    trazo.move_to(p(r0, -ancho));
                    trazo.line_to(p(r1, -ancho));
                    trazo.line_to(p(r1, ancho));
                    trazo.line_to(p(r0, ancho));
                    trazo.close();
                    if let Ok(camino) = trazo.build() {
                        window.paint_path(camino, blanco(0.18 * (1.0 - (banda as f32 + 0.5) / BANDAS as f32)));
                    }
                }
            }
        },
    )
    .size_full()
}

/// 19. Perfil: una tarjeta con portadas, el nombre y los rasgos.
pub(super) fn perfil_(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let (nombre, rasgos) = perfil(r);
    let obras: Vec<Obra<'_>> = r.destacables().into_iter().take(5).collect();
    const DENTRO: f32 = ANCHO_UTIL - 36.0;
    let alto_nombre = alto_de(l, &l.titular(nombre, 40.0).alto(0.98), Some(DENTRO), window);
    let alto_rasgos: f32 = rasgos.iter().map(|t| 8.0 + alto_de(l, &l.texto(t.clone(), 13.5).peso(600).alto(1.25), Some(DENTRO - 22.0), window)).sum();
    let tarjeta_alto = ALTO_UTIL - ALTO_ETIQUETA - 14.0;
    let caja = tarjeta_alto - 36.0 - ALTO_ETIQUETA - 4.0 - alto_nombre - 16.0 - alto_rasgos - 4.0;
    let alto = (caja - 12.0).clamp(0.0, 150.0);
    let n = obras.len().max(1) as f32;
    let ancho = (DENTRO - 6.0 * (n - 1.0)) / n;
    let tapas = obras.iter().enumerate().map(|(k, o)| {
        let tapa = portada_con(l, o.portada.as_deref(), &o.titulo, (ancho.min(alto / 1.5).max(1.0), alto), (4.0, Estilo { sombra: false, gris: false }));
        div().flex_1().flex().justify_center().child(l.aparece(0.14 + k as f32 * 0.04, tapa))
    });
    let mut tarjeta = cristal(l)
        .flex()
        .flex_col()
        .child(div().flex_1().min_h_0().child(div().h(l.px(alto)).flex().gap(l.px(6.0)).children(tapas)))
        .child(l.etiqueta("Eres", blanco(0.6)))
        .child(l.alto(4.0))
        .child(l.revelado(nombre, 0.24, 0.025, |p| l.titular(p, 40.0).alto(0.98)))
        .child(l.alto(16.0));
    for (k, rasgo) in rasgos.iter().enumerate() {
        tarjeta = tarjeta.child(l.aparece(0.36 + k as f32 * 0.06, rasgo_(l, rasgo)));
    }
    tarjeta = tarjeta.child(l.alto(4.0));
    let mov = crate::wrapped::lienzo::Mov { duracion: 0.16, dy: 40.0, dx: 0.0 };
    let hijos = vec![
        etiqueta(l, 0.0, "Tu perfil lector").into_any_element(),
        l.alto(14.0).into_any_element(),
        div().flex_1().min_h_0().w_full().child(l.aparece_con(0.04, mov, tarjeta).size_full()).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

/// Un rasgo del perfil con su destello.
fn rasgo_(l: &Lienzo, rasgo: &str) -> Div {
    div()
        .py(l.px(4.0))
        .flex()
        .items_start()
        .child(div().pt(l.px(3.0)).child(Icono::new(i::AUTO_AWESOME_ROUNDED, BLANCO).tam(14.0 * l.k)))
        .child(l.ancho(8.0))
        .child(div().flex_1().min_w_0().child(l.texto(rasgo.to_owned(), 13.5).peso(600).alto(1.25)))
}

/// Tarjeta de cristal del perfil: degradado blanco, borde y sombra.
fn cristal(l: &Lienzo) -> Div {
    div()
        .size_full()
        .p(l.px(18.0))
        .rounded(l.px(26.0))
        .bg(linear_gradient(135.0, linear_color_stop(blanco(0.24), 0.0), linear_color_stop(blanco(0.06), 1.0)))
        .border(l.px(1.2))
        .border_color(blanco(0.38))
        .shadow(todo_ui_kit::sombra::sombras(&[(0x6600_0000, 40.0 * l.k, 20.0 * l.k)]))
}

/// Hay algo a medias, pendiente o por estrenar.
pub(super) fn hay_futuro(r: &Resumen<'_>) -> bool {
    let c = r.comun();
    !c.en_curso.is_empty() || c.pendientes > 0 || c.sagas.iter().any(|s| s.siguiente.as_ref().is_some_and(|s| es_estreno(s, c.anio)))
}

/// 20. Lo que viene: lo que te llevas, los estrenos y lo pendiente.
pub(super) fn lo_que_viene(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let c = r.comun();
    let k = r.rotulos();
    let siguiente = c.anio + 1;
    let mut en_curso = c.en_curso.clone();
    en_curso.sort_by_key(|o| std::cmp::Reverse(porcentaje(o).unwrap_or(-1)));
    let estrenos: Vec<_> = c
        .sagas
        .iter()
        .filter_map(|s| {
            s.siguiente.as_ref().filter(|e| es_estreno(e, c.anio) && !e.libro.is_some_and(|l| l.estado == EstadoBiblioteca::EnCurso)).map(|e| (&s.nombre, e))
        })
        .take(2)
        .collect();
    let mut hijos = vec![
        etiqueta(l, 0.0, &format!("Prepárate para {siguiente}")).into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, "Esto no ha hecho más que empezar", 32.0).into_any_element(),
        l.alto(18.0).into_any_element(),
    ];
    if let Some(primero) = en_curso.first() {
        let datos = te_lo_llevas(l, primero, en_curso.len(), (siguiente, k));
        let fila = div().flex().items_center().child(portada_obra(l, primero, 74.0, 5.0)).child(l.ancho(14.0)).child(datos);
        hijos.push(l.aparece(0.14, fila).into_any_element());
    }
    hijos.push(l.alto(14.0).into_any_element());
    for (n, (saga, e)) in estrenos.iter().enumerate() {
        let caja = estreno(l, saga, e, c.anio);
        hijos.push(l.aparece(0.28 + n as f32 * 0.08, caja).into_any_element());
    }
    hijos.push(div().flex_1().into_any_element());
    if c.pendientes > 0 {
        let fila = pendientes(l, c.pendientes, k);
        hijos.push(l.aparece(0.45, fila).into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Lo que está a medias: título y avance (o cuántos más hay).
fn te_lo_llevas(l: &Lienzo, primero: &Obra<'_>, cuantos: usize, (siguiente, k): (i32, &Rotulos)) -> Div {
    let mut datos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(l.etiqueta(&format!("Te lo llevas a {siguiente}"), BLANCO).tam(9.5 * l.k))
        .child(l.alto(4.0))
        .child(titulo_obra(l, &primero.titulo, 16.0, 2));
    if let Some(p) = porcentaje(primero) {
        let lleno = p as f32 / 100.0 * l.tramo(0.2, 0.5);
        datos = datos
            .child(l.alto(8.0))
            .child(
                div()
                    .h(l.px(7.0))
                    .w_full()
                    .rounded(l.px(4.0))
                    .bg(blanco(0.12))
                    .child(div().h_full().w(gpui_kit::relative(lleno)).rounded(l.px(4.0)).bg(BLANCO)),
            )
            .child(l.alto(4.0))
            .child(l.texto(format!("{p} % {}", k.avance), 12.0).peso(700).color(blanco(0.7)));
    } else if cuantos > 1 {
        datos = datos.child(l.texto(format!("y {} más a medias", cuantos - 1), 12.0).peso(700).color(blanco(0.7)));
    }
    datos
}

/// Próxima entrega de una saga con su fecha de salida.
fn estreno(l: &Lienzo, saga: &str, e: &Siguiente<'_>, anio: i32) -> Div {
    let datos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(l.etiqueta(saga, BLANCO).tam(9.0 * l.k).una_linea())
        .child(l.serif_recta(e.titulo.clone(), 15.0).una_linea())
        .child(l.texto(texto_salida(e, anio), 12.0).peso(800));
    div()
        .mb(l.px(10.0))
        .p(l.px(10.0))
        .rounded(l.px(16.0))
        .bg(blanco(0.1))
        .border_1()
        .border_color(blanco(0.24))
        .flex()
        .items_center()
        .child(portada(l, e.portada.as_deref(), &e.titulo, (44.0, 66.0), 3.0))
        .child(l.ancho(12.0))
        .child(datos)
}

/// Cuántos quedan pendientes, en grande.
fn pendientes(l: &Lienzo, pendientes: usize, k: &Rotulos) -> Div {
    div()
        .flex()
        .items_end()
        .child(l.contador(0.45, pendientes as f64, super::piezas::entero, |s| l.titular(s, 72.0)))
        .child(l.ancho(10.0))
        .child(div().flex_1().pb(l.px(10.0)).child(l.serif(if pendientes == 1 { k.espera_uno } else { k.esperan_varios }, 18.0).color(blanco(0.7))))
}

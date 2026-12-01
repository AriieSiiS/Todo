//! Pestaña Resumen (`_MiniResumenTab`): el giro de 360° y, a la derecha, el
//! diagrama del proceso, la paleta y las notas de la caja.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, MouseButton, Rgba, SharedString};
use todo_dominio::miniaturas::CajaMiniaturas;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{borde_de_color, superficie};
use todo_ui_kit::tema::{con_alfa, velo};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::acciones::Confirmar;
use super::{Ficha, Pestana};
use crate::pantallas::miniaturas::comun::{color_hex, muestra, pintura_metalica, BLANCO, VERDE};

pub(super) fn vista(f: &Ficha, caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> AnyElement {
    let mut derecha = div()
        .id("resumen-derecha")
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(flujo(caja, tema, cx))
        .child(div().h(px(14.0)).flex_none())
        .child(paleta(caja, tema, cx));
    if !caja.nota.is_empty() {
        derecha = derecha.child(div().h(px(14.0)).flex_none()).child(notas(caja, tema));
    }
    div()
        .size_full()
        .flex()
        .child(div().flex_grow(11.0).flex_shrink(1.0).flex_basis(px(0.0)).min_w_0().child(f.giro_resumen.clone()))
        .child(div().w(px(18.0)).flex_none())
        .child(div().flex_grow(9.0).flex_shrink(1.0).flex_basis(px(0.0)).min_w_0().child(derecha))
        .into_any_element()
}

/// Fases de la guía (la fase o, si no tiene, el título) con sus pasos, en
/// el orden en que aparecen.
fn fases(caja: &CajaMiniaturas) -> Vec<(String, Vec<usize>)> {
    let mut fases: Vec<(String, Vec<usize>)> = Vec::new();
    for (n, paso) in caja.guia.iter().enumerate() {
        let nombre = if paso.fase.is_empty() { &paso.titulo } else { &paso.fase };
        match fases.iter_mut().find(|(f, _)| f == nombre) {
            Some((_, pasos)) => pasos.push(n),
            None => fases.push((nombre.clone(), vec![n])),
        }
    }
    fases
}

/// `_MiniFlujo`: una parada por fase, cuatro por fila.
fn flujo(caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let cabecera = div()
        .flex()
        .items_center()
        .child(Texto::titulo_medio("Diagrama del proceso", tema.texto_fuerte))
        .child(div().flex_1())
        .child(Texto::new(format!("{} de {} pasos", caja.guia_hecha(), caja.guia.len()), tema.texto_suave).una_linea());
    let tarjeta = superficie(tema).flex_none().pt(px(16.0)).px(px(18.0)).pb(px(18.0)).flex().flex_col().child(cabecera).child(div().h(px(16.0)));
    let fases = fases(caja);
    if fases.is_empty() {
        return tarjeta.child(Texto::new("Añade pasos en Pintura para ver el diagrama.", tema.texto_suave));
    }
    // El panel derecho mide más de 520 en las pantallas de Ale: 4 por fila.
    let por_fila = 4;
    let mut numero = 0;
    let filas: Vec<Div> = fases
        .chunks(por_fila)
        .map(|fila| {
            let mut d = div().pb(px(14.0)).flex().items_start();
            for j in 0..por_fila {
                let hueco = div().flex_1().min_w_0();
                d = d.child(match fila.get(j) {
                    Some((nombre, pasos)) => {
                        numero += 1;
                        hueco.child(nodo(caja, (numero, nombre), (pasos, j + 1 < fila.len()), tema, cx))
                    }
                    None => hueco,
                });
            }
            d
        })
        .collect();
    tarjeta.children(filas)
}

/// Hasta cuatro colores distintos de las zonas de los pasos de una fase.
fn colores_fase(caja: &CajaMiniaturas, pasos: &[usize]) -> Vec<String> {
    let mut colores: Vec<String> = Vec::new();
    for n in pasos {
        for v in caja.guia[*n].zonas.values().filter_map(|v| v.as_str()) {
            let v = v.replace('*', "");
            if !colores.contains(&v) && colores.len() < 4 {
                colores.push(v);
            }
        }
    }
    colores
}

/// Círculo de 46 con el número de la fase (o una marca si está completa).
fn circulo(numero: usize, (hechos, completa): (usize, bool), tono: Rgba, tema: &Tema) -> Div {
    div()
        .relative()
        .size(px(46.0))
        .flex_none()
        .rounded_full()
        .bg(if completa { tono } else { tema.panel_alt })
        .flex()
        .items_center()
        .justify_center()
        .child(div().absolute().top_0().left_0().size_full().rounded_full().border(px(2.5)).border_color(if hechos > 0 { tono } else { tema.borde_panel }))
        .child(if completa {
            Icono::new(i::CHECK_ROUNDED, BLANCO).into_any_element()
        } else {
            Texto::new(numero.to_string(), if hechos > 0 { tono } else { tema.texto_fuerte }).tam(16.0).peso(800).una_linea().into_any_element()
        })
}

/// `_MiniFaseNodo`: círculo con el número (o una marca), su conector, el
/// nombre, cuántos pasos lleva y sus colores.
fn nodo(caja: &CajaMiniaturas, (numero, nombre): (usize, &str), (pasos, conector): (&[usize], bool), tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let hechos = pasos.iter().filter(|n| caja.guia[**n].hecho).count();
    let completa = hechos == pasos.len();
    let tono = if completa { VERDE } else { tema.acento };
    let colores = colores_fase(caja, pasos);
    let circulo = circulo(numero, (hechos, completa), tono, tema);
    let linea = div()
        .flex_1()
        .h(px(46.0))
        .flex()
        .items_center()
        .when(conector, |d| d.child(div().ml(px(6.0)).flex_1().h(px(2.5)).bg(if completa { tono } else { tema.borde_panel })));
    let fila = div().h(px(46.0)).flex().items_center().child(div().flex_1()).child(circulo).child(linea);
    let mut columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(fila)
        .child(div().h(px(8.0)))
        .child(Texto::new(nombre.to_owned(), tema.texto_fuerte).tam(13.0).peso(700).max_lineas(2).centrado())
        .child(div().h(px(4.0)))
        .child(Texto::new(format!("{hechos}/{}", pasos.len()), tema.texto_suave).tam(12.0).una_linea());
    if !colores.is_empty() {
        let muestras = colores.iter().map(|c| div().px(px(2.0)).child(muestra(color_hex(c), 14.0, false)));
        columna = columna.child(div().h(px(6.0))).child(div().flex().justify_center().children(muestras));
    }
    let primero = pasos[0];
    let tinta = tema.texto_fuerte;
    div()
        .id(SharedString::from(format!("fase-{numero}")))
        .rounded(px(16.0))
        .cursor_pointer()
        .hover(move |s| s.bg(con_alfa(tinta, 0.04)))
        .child(columna)
        .on_click(cx.listener(move |f, _, _, cx| {
            f.paso_pintura = primero;
            f.ir(Pestana::Pintura, cx);
        }))
}

/// `_MiniPaleta`: los botes agrupados por tipo.
fn paleta(caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> Div {
    let tengo = caja.pinturas.iter().filter(|p| p.tengo).count();
    let mut cabecera = div().flex().items_center().child(Texto::titulo_medio("Paleta", tema.texto_fuerte)).child(div().w(px(10.0)));
    if !caja.pinturas.is_empty() {
        cabecera = cabecera.child(Texto::new(format!("Tienes {tengo} de {}", caja.pinturas.len()), tema.texto_suave).una_linea());
    }
    let anadir = boton::texto_con_icono("anadir-pintura", i::ADD_ROUNDED, "Añadir", tema).on_click(cx.listener(|f, _, window, cx| f.abrir_pintura(window, cx)));
    cabecera = cabecera.child(div().flex_1()).child(anadir);
    let mut grupos: Vec<(String, Vec<usize>)> = Vec::new();
    for (n, p) in caja.pinturas.iter().enumerate() {
        let tipo = if p.tipo.is_empty() { "Otras" } else { &p.tipo };
        match grupos.iter_mut().find(|(t, _)| t == tipo) {
            Some((_, lista)) => lista.push(n),
            None => grupos.push((tipo.to_owned(), vec![n])),
        }
    }
    let mut tarjeta = superficie(tema)
        .flex_none()
        .pt(px(16.0))
        .px(px(18.0))
        .pb(px(16.0))
        .flex()
        .flex_col()
        .child(cabecera)
        .child(Texto::new("Pulsa un bote para marcar que ya lo tienes.", tema.texto_suave).tam(12.5))
        .child(div().h(px(12.0)));
    for (tipo, indices) in grupos {
        let botes = indices.into_iter().map(|n| bote(caja, n, tema, cx));
        tarjeta = tarjeta
            .child(div().pt(px(4.0)).pb(px(6.0)).child(Texto::new(tipo.to_uppercase(), tema.texto_suave).tam(11.0).espaciado(1.1).peso(700)))
            .child(div().flex().flex_wrap().gap(px(8.0)).children(botes))
            .child(div().h(px(8.0)));
    }
    tarjeta
}

/// `_MiniPaintPot`: pulsar marca que se tiene; el botón derecho la quita.
fn bote(caja: &CajaMiniaturas, n: usize, tema: &Tema, cx: &mut Context<Ficha>) -> impl IntoElement {
    let p = &caja.pinturas[n];
    let fondo = if p.tengo { con_alfa(VERDE, 0.14) } else { tema.panel_alt };
    let borde = if p.tengo { con_alfa(VERDE, 0.55) } else { con_alfa(VERDE, 0.0) };
    let tinta = tema.texto_fuerte;
    let nombre = p.nombre.clone();
    div()
        .id(SharedString::from(format!("bote-{n}")))
        .relative()
        .flex()
        .items_center()
        // 5, 5, 12 y 5 de relleno más el borde, que ocupa sitio.
        .pl(px(6.0))
        .py(px(6.0))
        .pr(px(13.0))
        .rounded_full()
        .bg(fondo)
        .cursor_pointer()
        .hover(move |s| s.bg(velo(fondo, tinta)))
        .child(borde_de_color(borde, 999.0))
        .child(muestra(color_hex(&p.color), 24.0, pintura_metalica(&p.nombre)))
        .child(div().w(px(8.0)))
        .child(Texto::new(p.nombre.clone(), tema.texto_fuerte).peso(600).una_linea())
        .when(p.tengo, |d| d.child(div().w(px(6.0))).child(Icono::new(i::CHECK_CIRCLE_ROUNDED, VERDE).tam(16.0)))
        .on_click(cx.listener(move |f, _, _, cx| f.alternar_pintura(n, cx)))
        .on_mouse_down(MouseButton::Right, cx.listener(move |f, _, _, cx| f.confirmar(Confirmar::QuitarPintura(n, nombre.clone()), cx)))
}

/// «Sobre la caja» con el enlace a la tienda si tiene esquema.
fn notas(caja: &CajaMiniaturas, tema: &Tema) -> Div {
    let mut tarjeta = superficie(tema)
        .flex_none()
        .p(px(18.0))
        .flex()
        .flex_col()
        .child(Texto::titulo_medio("Sobre la caja", tema.texto_fuerte))
        .child(div().h(px(8.0)))
        .child(Texto::new(caja.nota.clone(), tema.texto_fuerte).alto(1.45));
    let enlace = caja.enlace.trim().to_owned();
    let tiene_esquema = enlace.split_once(':').is_some_and(|(e, _)| !e.is_empty() && e.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)));
    if tiene_esquema {
        let boton = boton::texto_con_icono("ver-tienda", i::OPEN_IN_NEW_ROUNDED, "Ver en la tienda", tema).on_click(move |_, _, cx| cx.open_url(&enlace));
        tarjeta = tarjeta.child(div().h(px(10.0))).child(div().flex().child(boton));
    }
    tarjeta
}

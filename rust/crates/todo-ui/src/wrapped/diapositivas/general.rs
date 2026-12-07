//! Diapositivas propias del Wrapped de toda la Biblioteca
//! (`wrapped_general.dart`): reparto, horas, mejores, días y universo.

use chrono::NaiveDate;
use gpui_kit::{div, prelude::*, AnyElement, Div, Window};
use todo_aplicacion::wrapped::general::ResumenGeneral;
use todo_aplicacion::wrapped::obras::Obra;
use todo_aplicacion::wrapped::textos::{capitalizar, decimal, duracion_larga, es_serie, fecha_larga, miles};
use todo_aplicacion::wrapped::Resumen;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;

use super::comun::muro;
use super::libros::{cifra_con, vacio};
use super::piezas::{alto_de, deriva, encoger, entero, etiqueta, marco, portada_obra, titular, titulo_obra, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL};
use super::Lista;
use crate::wrapped::lienzo::{blanco, color, Lienzo, Mov};
use crate::wrapped::piezas::{estrellas, insignia, portada, Paleta};

/// Orden de las diapositivas de Biblioteca.
pub(super) fn lista(d: &mut Lista<'_>, r: &Resumen<'_>) {
    let Resumen::General(g) = r else { return };
    d.comunes("inicio");
    d.comunes("terminados");
    d.comunes("adivina");
    if !g.comun.terminados.is_empty() {
        d.anadir("reparto", Paleta::AURORA, d.con(reparto), 1.1);
    }
    if g.minutos_historias() > 0 || g.juegos.hay_logros() {
        d.anadir("horas", Paleta::NOCHE, d.con(horas), 1.0);
    }
    if mejores(g).len() >= 2 {
        let p = d.paleta(g.comun.destacado);
        d.anadir("mejores", p, d.con(mejores_), 1.15);
    }
    d.comunes("meses");
    if g.comun.anadidos_dia_record >= 3 || g.comun.terminados_dia_record.len() >= 2 {
        let p = d.paleta(None);
        d.anadir("dias", p, d.con(dias), 1.0);
    }
    if g.universos.first().is_some_and(|u| u.obras.len() >= 2) {
        let p = d.paleta(g.universos[0].obras.first().copied());
        d.anadir("universo", p, d.con(universo), 1.0);
    }
    for id in ["generos", "creador", "sagas", "epocas", "curiosidades", "notas", "propositos", "destacado", "comparativa", "perfil", "lo-que-viene", "resumen"]
    {
        d.comunes(id);
    }
}

fn de<'r, 'a>(r: &'r Resumen<'a>) -> Option<&'r ResumenGeneral<'a>> {
    match r {
        Resumen::General(g) => Some(g),
        _ => None,
    }
}

/// Color e icono de cada tipo.
fn de_tipo(tipo: TipoBiblioteca) -> (gpui_kit::Rgba, char) {
    match tipo {
        TipoBiblioteca::Libro => (color(0xFFFF_8FAB), i::AUTO_STORIES_ROUNDED),
        TipoBiblioteca::PeliSerie => (color(0xFFFF_D166), i::MOVIE_ROUNDED),
        TipoBiblioteca::Juego => (color(0xFF06_D6A0), i::SPORTS_ESPORTS_ROUNDED),
    }
}

/// Así se repartió tu año: libros, pantalla y mando.
fn reparto(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let Some(g) = de(r) else { return vacio() };
    let filas: Vec<(TipoBiblioteca, &str, &[Obra<'_>])> = [
        (TipoBiblioteca::Libro, "lecturas", g.libros.comun.terminados.as_slice()),
        (TipoBiblioteca::PeliSerie, "series y pelis", g.pantalla.comun.terminados.as_slice()),
        (TipoBiblioteca::Juego, "juegos", g.juegos.comun.terminados.as_slice()),
    ]
    .into_iter()
    .filter(|f| !f.2.is_empty())
    .collect();
    let total = g.comun.terminados.len().max(1) as f32;
    let barra = div()
        .h(l.px(14.0))
        .w_full()
        .rounded(l.px(8.0))
        .overflow_hidden()
        .flex()
        .children(filas.iter().map(|f| div().h_full().w(gpui_kit::relative(f.2.len() as f32 / total)).bg(de_tipo(f.0).0)));
    let mut hijos = vec![
        etiqueta(l, 0.0, "Libros, pantalla y mando").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, "Así se repartió tu año", 32.0).into_any_element(),
        l.alto(14.0).into_any_element(),
        l.aparece(0.1, barra).into_any_element(),
        l.alto(14.0).into_any_element(),
    ];
    let alto_fila = (ALTO_UTIL - ALTO_ETIQUETA - 6.0 - 64.0 - 14.0 - 14.0 - 14.0) / filas.len().max(1) as f32 - 12.0;
    let lateral = Mov { duracion: 0.16, dy: 0.0, dx: 40.0 };
    for (n, (tipo, nombre, obras)) in filas.iter().enumerate() {
        let fila = fila_reparto(l, (*tipo, nombre, obras), n, alto_fila);
        hijos.push(div().flex_1().min_h_0().child(l.aparece_con(0.16 + n as f32 * 0.1, lateral, fila).size_full()).into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Un tipo de obra: su icono, cuántas y sus portadas en abanico.
fn fila_reparto(l: &Lienzo, (tipo, nombre, obras): (TipoBiblioteca, &str, &[Obra<'_>]), n: usize, alto_fila: f32) -> Div {
    let (c, ic) = de_tipo(tipo);
    let alto = alto_fila.min(150.0);
    let ancho = alto / 1.5;
    let hueco = ANCHO_UTIL - 26.0 - 10.0 - 92.0;
    let caben = (((hueco - ancho) / (ancho * 0.45)).floor() as usize + 1).max(1);
    let mostradas: Vec<Obra<'_>> = obras.iter().rev().take(caben).copied().collect();
    let mut pila = div().relative().flex_1().h(l.px(alto));
    for (j, o) in mostradas.iter().enumerate().rev() {
        let opacidad = l.tramo(0.24 + n as f32 * 0.1 + j as f32 * 0.02, 0.36 + n as f32 * 0.1 + j as f32 * 0.02);
        pila = pila.child(div().absolute().top_0().left(l.px(j as f32 * ancho * 0.45)).opacity(opacidad).child(portada(
            l,
            o.portada.as_deref(),
            &o.titulo,
            (ancho, alto),
            4.0,
        )));
    }
    let cuenta = div()
        .w(l.px(92.0))
        .flex()
        .flex_col()
        .justify_center()
        .child(l.contador(0.2 + n as f32 * 0.1, obras.len() as f64, entero, |s| l.titular(s, 46.0)))
        .child(l.texto(nombre, 12.0).peso(700).color(blanco(0.7)));
    div().size_full().py(l.px(6.0)).flex().items_center().child(Icono::new(ic, c).tam(26.0 * l.k)).child(l.ancho(10.0)).child(cuenta).child(pila)
}

/// Horas de historias: Kindle, pantalla y logros.
fn horas(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(g) = de(r) else { return vacio() };
    let minutos = g.minutos_historias();
    let datos = datos_horas(g);
    let mut hijos = vec![
        etiqueta(l, 0.0, "Horas de historias").into_any_element(),
        cifra_con(l, ((minutos as f64 / 60.0).round(), 132.0, 200.0), ("horas", 36.0, 16.0), 0.2, window).into_any_element(),
        l.aparece(
            0.24,
            l.texto(format!("leyendo y viendo historias, {} días seguidos sin parar. Y aún queda el mando.", decimal(minutos as f64 / 1440.0, 1)), 14.0)
                .color(blanco(0.7)),
        )
        .into_any_element(),
        div().flex_1().into_any_element(),
    ];
    for (n, (ic, c, valor, texto)) in datos.into_iter().enumerate() {
        let caja = caja_horas(l, (ic, c, valor, texto), window);
        hijos.push(l.aparece(0.32 + n as f32 * 0.08, caja).into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Icono, color, cifra y texto de una línea de «Horas de historias».
type Dato = (char, gpui_kit::Rgba, String, String);

/// Una línea por tipo con datos: icono, color, cifra y texto.
fn datos_horas(g: &ResumenGeneral<'_>) -> Vec<Dato> {
    let mut datos: Vec<Dato> = Vec::new();
    if g.libros.hay_kindle() {
        datos.push((
            i::AUTO_STORIES_ROUNDED,
            de_tipo(TipoBiblioteca::Libro).0,
            duracion_larga(g.libros.segundos),
            format!("leyendo en el Kindle · racha de {} días", g.libros.racha.dias),
        ));
    }
    if g.pantalla.minutos_totales() > 0 {
        let aprox = if g.pantalla.hay_estimaciones { "≈ " } else { "" };
        datos.push((
            i::MOVIE_ROUNDED,
            de_tipo(TipoBiblioteca::PeliSerie).0,
            format!("{aprox}{}", duracion_larga(g.pantalla.minutos_totales() * 60)),
            format!("frente a la pantalla con {} títulos", g.pantalla.comun.terminados.len()),
        ));
    }
    if g.juegos.hay_logros() {
        datos.push((
            i::EMOJI_EVENTS_ROUNDED,
            de_tipo(TipoBiblioteca::Juego).0,
            format!("{} logros", miles(g.juegos.logros.len() as i64)),
            format!("desbloqueados en {} juegos", g.juegos.por_logros.len()),
        ));
    }
    datos
}

/// Tarjeta de una línea de «Horas de historias».
fn caja_horas(l: &Lienzo, (ic, c, valor, texto): Dato, window: &mut Window) -> Div {
    div()
        .mb(l.px(10.0))
        .p(l.px(14.0))
        .rounded(l.px(18.0))
        .bg(blanco(0.1))
        .border_1()
        .border_color(blanco(0.14))
        .flex()
        .items_center()
        .child(Icono::new(ic, c).tam(28.0 * l.k))
        .child(l.ancho(14.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(encoger(l.titular(valor, 26.0), 220.0 * l.k, 26.0 * l.k, window))
                .child(l.texto(texto, 12.0).color(blanco(0.7))),
        )
}

/// Lo mejor de cada tipo.
fn mejores<'a>(g: &ResumenGeneral<'a>) -> Vec<(&'static str, Obra<'a>)> {
    let mut lista = Vec::new();
    if let Some(o) = g.libros.comun.destacado {
        lista.push(("Libro", o));
    }
    if let Some(o) = g.pantalla.comun.destacado {
        lista.push((if es_serie(o) { "Serie" } else { "Película" }, o));
    }
    if let Some(o) = g.juegos.comun.destacado {
        lista.push(("Juego", o));
    }
    lista
}

fn mejores_(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(g) = de(r) else { return vacio() };
    let lista = mejores(g);
    let n = lista.len().max(1) as f32;
    let titulo = l.titular("Tus imprescindibles del año", 30.0).alto(1.0).centrado();
    let caja = ALTO_UTIL - ALTO_ETIQUETA - 6.0 - alto_de(l, &titulo, None, window) - 20.0;
    let ancho = ((ANCHO_UTIL - (n - 1.0) * 12.0) / n).min((caja - 70.0) / 1.5);
    let mov = Mov { duracion: 0.16, dy: 40.0, dx: 0.0 };
    let columnas = lista.iter().enumerate().map(|(k, (nombre, o))| {
        let mut col = div()
            .w(l.px(ancho))
            .flex()
            .flex_col()
            .items_center()
            .child(insignia(l, &nombre.to_uppercase(), de_tipo(o.tipo).0, true))
            .child(l.alto(10.0))
            .child(div().relative().top(l.px(4.0 * deriva(l.t, k as f32 * 1.3))).child(portada_obra(l, o, ancho, 6.0)))
            .child(l.alto(10.0))
            .child(titulo_obra(l, &o.titulo, 13.0, 3).centrado());
        if let Some(nota) = o.valoracion {
            col = col.child(l.alto(4.0)).child(estrellas(l, nota, 12.0));
        }
        l.aparece_con(0.14 + k as f32 * 0.1, mov, col)
    });
    let hijos = vec![
        etiqueta(l, 0.0, "Lo mejor de cada mundo").into_any_element(),
        l.alto(6.0).into_any_element(),
        l.revelado("Tus imprescindibles del año", 0.03, 0.025, |s| l.titular(s, 30.0).alto(1.0)).justify_center().into_any_element(),
        l.alto(20.0).into_any_element(),
        div().flex_1().min_h_0().flex().justify_center().items_start().gap(l.px(12.0)).children(columnas).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).items_center().into_any_element()
}

/// Tarjeta de un día clave con hasta tres portadas en abanico.
fn tarjeta_dia(l: &Lienzo, (desde, rotulo, dia): (f32, &str, NaiveDate), (cifra, texto): (String, &str), obras: &[Obra<'_>], window: &mut Window) -> Div {
    let datos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(l.etiqueta(rotulo, gpui_kit::Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }).tam(9.5 * l.k))
        .child(l.alto(6.0))
        .child(encoger(l.titular(capitalizar(&fecha_larga(dia, true)), 22.0), 170.0 * l.k, 22.0 * l.k, window))
        .child(l.alto(6.0))
        .child(l.titular(cifra, 40.0))
        .child(l.texto(texto.to_owned(), 12.0).color(blanco(0.7)).max_lineas(2));
    let mut pila = div().relative().w(l.px(96.0)).h(l.px(120.0));
    for (k, o) in obras.iter().take(3).enumerate().rev() {
        pila = pila.child(div().absolute().left(l.px(k as f32 * 14.0)).top(l.px(k as f32 * 6.0)).child(portada_obra(l, o, 62.0, 4.0)));
    }
    let caja = div().p(l.px(16.0)).rounded(l.px(22.0)).bg(blanco(0.1)).border_1().border_color(blanco(0.16)).flex().items_center().child(datos).child(pila);
    l.aparece_con(desde, Mov { duracion: 0.16, dy: 40.0, dx: 0.0 }, caja)
}

/// Tus días clave: el día que más añadiste y el que más terminaste.
fn dias(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(g) = de(r) else { return vacio() };
    let c = &g.comun;
    let anadidos = c.dia_mas_anadidos.filter(|_| c.anadidos_dia_record >= 3);
    let terminados = c.dia_mas_terminados.filter(|_| c.terminados_dia_record.len() >= 2);
    let titulo = if anadidos.is_some() && terminados.is_some() { "Dos días que dicen mucho de ti" } else { "Un día que dice mucho de ti" };
    let mut hijos = vec![
        etiqueta(l, 0.0, "Tus días clave").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, titulo, 30.0).into_any_element(),
        div().flex_1().into_any_element(),
    ];
    if let Some(dia) = anadidos {
        let n = c.anadidos_dia_record;
        let texto = if n == 1 { "obra nueva en tu Biblioteca" } else { "obras nuevas en tu Biblioteca de golpe" };
        hijos.push(tarjeta_dia(l, (0.14, "El día que más añadiste", dia), (n.to_string(), texto), &[], window).into_any_element());
    }
    hijos.push(l.alto(14.0).into_any_element());
    if let Some(dia) = terminados {
        let n = c.terminados_dia_record.len();
        let texto = if n == 1 { "obra terminada" } else { "obras terminadas el mismo día" };
        hijos.push(tarjeta_dia(l, (0.26, "El día que más terminaste", dia), (n.to_string(), texto), &c.terminados_dia_record, window).into_any_element());
    }
    hijos.push(div().flex_1().into_any_element());
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Tu universo del año: una franquicia en varios formatos.
fn universo(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(g) = de(r) else { return vacio() };
    let Some(u) = g.universos.first() else { return vacio() };
    let obras: Vec<Obra<'_>> = u.obras.iter().take(6).copied().collect();
    let chapas = div().flex().flex_wrap().gap(l.px(8.0)).children(u.tipos().into_iter().map(|t| {
        let nombre = match t {
            TipoBiblioteca::Libro => "Libros",
            TipoBiblioteca::PeliSerie => "Pantalla",
            TipoBiblioteca::Juego => "Juegos",
        };
        insignia(l, nombre, de_tipo(t).0, false)
    }));
    let frase = l.serif("Lo leíste, lo viste o lo jugaste: no te bastó con un formato.", 17.0).color(blanco(0.7));
    let caja = ALTO_UTIL
        - ALTO_ETIQUETA
        - 6.0
        - alto_de(l, &l.titular(u.nombre.clone(), 38.0).alto(1.0), None, window)
        - 6.0
        - 26.0
        - 10.0
        - alto_de(l, &frase, None, window)
        - 16.0;
    let hijos = vec![
        etiqueta(l, 0.0, "Tu universo del año").into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, &u.nombre, 38.0).into_any_element(),
        l.alto(6.0).into_any_element(),
        l.aparece(0.12, chapas).into_any_element(),
        l.alto(10.0).into_any_element(),
        l.aparece(0.16, frase).into_any_element(),
        l.alto(16.0).into_any_element(),
        div().flex_1().min_h_0().child(muro(l, &obras, 0.22, (ANCHO_UTIL, caja))).into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

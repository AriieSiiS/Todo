//! Diapositivas propias del Wrapped de libros (`wrapped_libros.dart`):
//! páginas, Kindle, racha, día récord, reloj, top y cita.

use gpui_kit::{div, prelude::*, AnyElement, Div, Window};
use todo_aplicacion::wrapped::cifras::momento;
use todo_aplicacion::wrapped::libros::ResumenLibros;
use todo_aplicacion::wrapped::obras::Obra;
use todo_aplicacion::wrapped::textos::{capitalizar, decimal, duracion_larga, fecha_larga, miles, nombre_dia};
use todo_aplicacion::wrapped::Resumen;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;

use super::comun3::extremo;
use super::graficas::{calendario, ficha, reloj};
use super::piezas::{
    alto_de, cifra, encoger, entero, etiqueta, icono, marco, portada_obra, titular, titulo_obra, Marca, ALTO_ETIQUETA, ALTO_UTIL, ANCHO_UTIL, MOV_CORTO,
};
use super::Lista;
use crate::wrapped::lienzo::{blanco, Lienzo, Mov, BLANCO};
use crate::wrapped::piezas::{insignia, portada, Paleta};

/// Orden de las diapositivas de libros.
pub(super) fn lista(d: &mut Lista<'_>, r: &Resumen<'_>) {
    let Resumen::Libros(lr) = r else { return };
    d.comunes("inicio");
    d.comunes("terminados");
    d.comunes("adivina");
    if lr.paginas_por_libro.len() >= 2 {
        let p = d.paleta(None);
        d.anadir("paginas", p, d.con(paginas), 1.0);
    }
    if lr.hay_kindle() {
        let p = d.paleta(lr.por_tiempo.first().map(|e| e.libro));
        d.anadir("kindle", p, d.con(kindle), 1.0);
        let p = d.paleta(None);
        d.anadir("calendario", p, d.con(racha), 1.15);
        if lr.dia_record.is_some() {
            let p = d.paleta(lr.libro_dia_record);
            d.anadir("dia-record", p, d.con(dia_record), 1.0);
        }
        d.anadir("reloj", Paleta::NOCHE, d.con(cuando), 1.0);
    }
    d.comunes("meses");
    if lr.por_tiempo.iter().filter(|e| e.segundos >= 900).count() >= 2 {
        let p = d.paleta(lr.por_tiempo.first().map(|e| e.libro));
        d.anadir("top", p, d.con(top), 1.15);
    }
    for id in ["creador", "sagas", "generos", "epocas", "curiosidades", "notas", "propositos"] {
        d.comunes(id);
    }
    if let Some(cita) = &lr.cita_destacada {
        let p = d.paleta(Some(cita.libro));
        d.anadir("cita", p, d.con(cita_), 1.15);
    }
    for id in ["destacado", "comparativa", "perfil", "lo-que-viene", "resumen"] {
        d.comunes(id);
    }
}

fn libros<'r, 'a>(r: &'r Resumen<'a>) -> Option<&'r ResumenLibros<'a>> {
    match r {
        Resumen::Libros(l) => Some(l),
        _ => None,
    }
}

pub(super) fn vacio() -> AnyElement {
    div().into_any_element()
}

/// Cifra grande con su unidad al lado, alineadas abajo.
///
/// Como la `Row` de Flutter con dos `Flexible`: cada lado tiene como mucho la
/// mitad del ancho útil y se encoge (`FittedBox`) si no cabe.
pub(super) fn cifra_con(
    l: &Lienzo,
    (valor, tam, ancho): (f64, f32, f32),
    (unidad, tam_unidad, bajo): (&str, f32, f32),
    desde_unidad: f32,
    window: &mut Window,
) -> Div {
    let mitad = (ANCHO_UTIL - 8.0) / 2.0;
    let texto = l.titular(unidad.to_owned(), tam_unidad).una_linea();
    let natural = texto.ancho(None, window);
    let texto = if natural > mitad * l.k { texto.tam(tam_unidad * l.k * mitad * l.k / natural) } else { texto };
    div()
        .flex()
        .items_end()
        .child(cifra(l, 0.04, (valor, tam, ancho.min(mitad)), entero, window))
        .child(l.ancho(8.0))
        .child(div().pb(l.px(bajo)).child(l.aparece(desde_unidad, texto)))
}

/// 3. Páginas: el total, lo que medirían apiladas y los extremos.
fn paginas(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(lr) = libros(r) else { return vacio() };
    let mut con = lr.paginas_por_libro.clone();
    con.sort_by_key(|(_, p)| std::cmp::Reverse(*p));
    let (Some(largo), corto) = (con.first().copied(), (con.len() > 1).then(|| con[con.len() - 1])) else { return vacio() };
    let media = (lr.paginas as f64 / con.len() as f64).round() as i64;
    let mut texto = format!("Apiladas medirían {} cm. De media, {media} páginas por libro", decimal(lr.paginas as f64 / 200.0, 1));
    if lr.paginas_anterior > 0 {
        let mas = if lr.paginas >= lr.paginas_anterior { "más" } else { "menos" };
        texto.push_str(&format!(", y {} {mas} que en {}", miles((lr.paginas - lr.paginas_anterior).abs()), lr.comun.anio - 1));
    }
    texto.push('.');
    let mut extremos =
        div().flex().items_end().child(div().flex_1().child(extremo(l, 0.38, ("El más largo", format!("{} páginas", miles(largo.1))), largo.0, 128.0)));
    if let Some(corto) = corto {
        extremos =
            extremos.child(l.ancho(14.0)).child(div().flex_1().child(extremo(l, 0.48, ("El más corto", format!("{} páginas", miles(corto.1))), corto.0, 88.0)));
    }
    let hijos = vec![
        etiqueta(l, 0.0, "Pasaste").into_any_element(),
        cifra(l, 0.04, (lr.paginas as f64, 104.0, ANCHO_UTIL), entero, window).into_any_element(),
        l.aparece(0.18, l.titular("páginas", 34.0)).into_any_element(),
        l.alto(12.0).into_any_element(),
        l.aparece(0.26, l.texto(texto, 14.0).color(blanco(0.7))).into_any_element(),
        div().flex_1().into_any_element(),
        extremos.into_any_element(),
        div().flex_1().into_any_element(),
    ];
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// 4. Kindle: horas leídas y cuatro fichas.
fn kindle(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(lr) = libros(r) else { return vacio() };
    let horas = lr.segundos / 3600;
    let minutos = (lr.segundos % 3600) / 60;
    let datos = datos_kindle(lr);
    let resto = format!(
        "{}Son {} días enteros sin soltar el libro.",
        if minutos > 0 { format!("y {minutos} minutos. ") } else { String::new() },
        decimal(lr.segundos as f64 / 86400.0, 1)
    );
    let mut hijos = vec![
        etiqueta(l, 0.0, "En el Kindle leíste").into_any_element(),
        cifra_con(l, (horas as f64, 140.0, 200.0), (if horas == 1 { "hora" } else { "horas" }, 36.0, 16.0), 0.2, window).into_any_element(),
        l.aparece(0.24, l.texto(resto, 14.0).color(blanco(0.7))).into_any_element(),
    ];
    if lr.segundos_anterior > 0 {
        let signo = if lr.segundos >= lr.segundos_anterior { "+" } else { "−" };
        let texto = format!("{signo}{} que en {}", duracion_larga((lr.segundos - lr.segundos_anterior).abs()), lr.comun.anio - 1);
        hijos.push(l.alto(10.0).into_any_element());
        hijos.push(l.aparece(0.3, div().flex().child(insignia(l, &texto, BLANCO, false))).into_any_element());
    }
    hijos.push(div().flex_1().into_any_element());
    let lado = (ANCHO_UTIL - 10.0) / 2.0;
    let fichas = datos
        .iter()
        .take(4)
        .enumerate()
        .map(|(n, (v, t, ic))| l.aparece_con(0.34 + n as f32 * 0.06, MOV_CORTO, ficha(l, (v, t, *ic), (lado, lado / 1.25), window)));
    hijos.push(div().flex().flex_wrap().gap(l.px(10.0)).children(fichas.collect::<Vec<_>>()).into_any_element());
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Fichas del Kindle: días con lectura, media, páginas y ritmo.
fn datos_kindle(lr: &ResumenLibros<'_>) -> Vec<(String, String, char)> {
    let dias_lectura = lr.dias_con_lectura();
    let media = (lr.segundos as f64 / dias_lectura.max(1) as f64 / 60.0).round() as i64;
    let mut datos: Vec<(String, String, char)> = vec![
        (dias_lectura.to_string(), "días con lectura".into(), i::CALENDAR_MONTH_ROUNDED),
        (format!("{media} min"), "de media esos días".into(), i::TIMELAPSE_ROUNDED),
    ];
    if lr.paginas_kindle > 0 {
        datos.push((miles(lr.paginas_kindle), "páginas en el Kindle".into(), i::MENU_BOOK_ROUNDED));
    }
    if let Some(ph) = lr.paginas_por_hora() {
        datos.push((ph.to_string(), "páginas por hora".into(), i::SPEED_ROUNDED));
    }
    if lr.paginas_kindle == 0 {
        let n = lr.por_tiempo.len();
        datos.push((n.to_string(), if n == 1 { "libro con historial" } else { "libros con historial" }.into(), i::AUTO_STORIES_ROUNDED));
    }
    datos
}

/// 5. Calendario y racha.
fn racha(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(lr) = libros(r) else { return vacio() };
    let dias = lr.racha.dias;
    let rango = lr.racha.inicio.zip(lr.racha.fin);
    let mut hijos = vec![
        etiqueta(l, 0.0, "Tu racha más larga").into_any_element(),
        cifra_con(l, (dias as f64, 112.0, 200.0), (if dias == 1 { "día" } else { "días seguidos" }, 28.0, 12.0), 0.16, window).into_any_element(),
    ];
    let mut alto_texto = 0.0;
    if let Some((inicio, fin)) = rango {
        let texto = if dias == 1 {
            format!("El {}.", fecha_larga(inicio, false))
        } else {
            format!("Del {} al {}, sin fallar ni un día.", fecha_larga(inicio, false), fecha_larga(fin, false))
        };
        let texto = l.texto(texto, 14.0).color(blanco(0.7));
        alto_texto = alto_de(l, &texto, None, window);
        hijos.push(l.aparece(0.22, texto).into_any_element());
    }
    hijos.push(l.alto(16.0).into_any_element());
    let alto = ALTO_UTIL - ALTO_ETIQUETA - 112.0 * 0.9 - alto_texto - 16.0;
    let valores = lr.segundos_por_dia.iter().map(|(d, s)| (*d, *s as f64)).collect();
    hijos.push(calendario(l, valores, lr.comun.anio, rango, (ANCHO_UTIL, alto)).into_any_element());
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// 6. Tu día más lector.
fn dia_record(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(lr) = libros(r) else { return vacio() };
    let (Some(dia), Some(libro)) = (lr.dia_record, lr.libro_dia_record) else { return vacio() };
    let dia = Dia {
        rotulo: "Tu día más lector",
        dia,
        obra: libro,
        valor: lr.segundos_dia_record as f64,
        formato: |v| duracion_larga(v.round() as i64),
        frase: "sin despegarte de",
    };
    dia_destacado(r, l, &dia, window)
}

/// Un día récord: la fecha, la portada, una cifra y con qué fue.
pub(super) struct Dia<'a> {
    pub rotulo: &'static str,
    pub dia: chrono::NaiveDate,
    pub obra: Obra<'a>,
    pub valor: f64,
    pub formato: fn(f64) -> String,
    pub frase: &'static str,
}

pub(super) fn dia_destacado(r: &Resumen<'_>, l: &Lienzo, d: &Dia<'_>, window: &mut Window) -> AnyElement {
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
pub(super) struct TextosReloj {
    pub etiqueta: &'static str,
    pub punta: &'static str,
    pub dia: &'static str,
}

pub(super) fn reloj_de(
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
        .child(super::comun::centrado(l.aparece_con(0.45, quieto, centro)));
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

/// 7. Cuándo lees.
fn cuando(r: &Resumen<'_>, l: &Lienzo, window: &mut Window) -> AnyElement {
    let Some(lr) = libros(r) else { return vacio() };
    let (nombre, detalle, ic) = momento(&lr.segundos_por_hora);
    let horas = lr.segundos_por_hora.map(|s| s as f64);
    let dias = lr.segundos_por_dia_semana.map(|s| s as f64);
    let textos = TextosReloj { etiqueta: "Cuándo lees", punta: "tu hora punta", dia: "tu día favorito es el" };
    reloj_de(r, l, (horas, dias), (nombre, detalle, icono(ic), &textos), window)
}

/// 9. Los que más horas te robaron.
fn top(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let Some(lr) = libros(r) else { return vacio() };
    let top: Vec<_> = lr.por_tiempo.iter().filter(|e| e.segundos >= 900).take(5).collect();
    let maximo = top.first().map_or(1, |e| e.segundos).max(1) as f32;
    let filas = top
        .iter()
        .map(|e| (e.libro, e.segundos as f32 / maximo, format!("{} · {} {}", duracion_larga(e.segundos), e.dias, if e.dias == 1 { "día" } else { "días" })))
        .collect();
    ranking(r, l, ("Los que más horas te robaron", "Tu top en el Kindle"), filas)
}

/// Un top de cinco con puesto, portada, barra y detalle.
pub(super) fn ranking(r: &Resumen<'_>, l: &Lienzo, (rotulo, titulo): (&str, &str), filas: Vec<(Obra<'_>, f32, String)>) -> AnyElement {
    let mut hijos = vec![
        etiqueta(l, 0.0, rotulo).into_any_element(),
        l.alto(6.0).into_any_element(),
        titular(l, 0.03, titulo, 32.0).into_any_element(),
        l.alto(18.0).into_any_element(),
    ];
    let fila_alto = (ALTO_UTIL - ALTO_ETIQUETA - 6.0 - 32.0 - 18.0) / 5.0 - 10.0;
    let lateral = Mov { duracion: 0.16, dy: 0.0, dx: 40.0 };
    let n_filas = filas.len();
    for (n, (obra, parte, detalle)) in filas.into_iter().enumerate() {
        let fila = fila_ranking(l, n, (obra, parte, detalle), fila_alto);
        hijos.push(div().flex_1().min_h_0().child(l.aparece_con(0.12 + n as f32 * 0.07, lateral, fila).size_full()).into_any_element());
    }
    for _ in n_filas..5 {
        hijos.push(div().flex_1().into_any_element());
    }
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

/// Una fila del top: puesto, portada, título, barra y detalle.
fn fila_ranking(l: &Lienzo, n: usize, (obra, parte, detalle): (Obra<'_>, f32, String), fila_alto: f32) -> Div {
    let lleno = parte * l.tramo(0.25 + n as f32 * 0.07, 0.6 + n as f32 * 0.07);
    let datos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .child(titulo_obra(l, &obra.titulo, 14.0, 2))
        .child(l.alto(6.0))
        .child(div().h(l.px(5.0)).w_full().rounded(l.px(3.0)).bg(blanco(0.12)).child(div().h_full().w(gpui_kit::relative(lleno)).rounded(l.px(3.0)).bg(BLANCO)))
        .child(l.alto(4.0))
        .child(l.texto(detalle, 11.0).peso(700).color(blanco(0.7)));
    div()
        .size_full()
        .py(l.px(5.0))
        .flex()
        .items_center()
        .child(div().w(l.px(30.0)).child(l.titular((n + 1).to_string(), if n == 0 { 34.0 } else { 26.0 }).color(if n == 0 { BLANCO } else { blanco(0.54) })))
        .child(portada(l, obra.portada.as_deref(), &obra.titulo, (fila_alto / 1.5, fila_alto), 4.0))
        .child(l.ancho(12.0))
        .child(datos)
}

/// 17. La cita del año.
fn cita_(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
    let Some(lr) = libros(r) else { return vacio() };
    let Some(cita) = &lr.cita_destacada else { return vacio() };
    let largo = cita.texto.chars().count();
    let tam = if largo < 90 {
        26.0
    } else if largo < 170 {
        22.0
    } else if largo < 260 {
        19.0
    } else {
        16.0
    };
    let palabras = cita.texto.split(' ').count().max(1);
    let paso = 0.012_f32.min(0.35 / palabras as f32);
    let mut hijos = vec![
        etiqueta(l, 0.0, "Una frase que te guardaste").into_any_element(),
        l.alto(4.0).into_any_element(),
        l.aparece(0.04, l.serif_recta("“", 120.0).peso(500).alto(0.9).color(blanco(0.38))).into_any_element(),
        div().flex_1().min_h_0().child(l.revelado(&cita.texto, 0.08, paso, |s| l.serif(s, tam).alto(1.3))).into_any_element(),
    ];
    if let Some(nota) = &cita.nota {
        hijos.push(l.aparece(0.55, l.texto(format!("Tu nota: «{nota}»"), 13.0).color(blanco(0.7))).into_any_element());
        hijos.push(l.alto(12.0).into_any_element());
    }
    let mut datos = div().flex_1().min_w_0().flex().flex_col().child(titulo_obra(l, &cita.libro.titulo, 14.0, 1));
    if let Some(autor) = &cita.libro.ficha.author {
        datos = datos.child(l.texto(autor.clone(), 12.0).color(blanco(0.6)));
    }
    hijos.push(l.aparece(0.5, div().flex().items_center().child(portada_obra(l, cita.libro, 40.0, 3.0)).child(l.ancho(12.0)).child(datos)).into_any_element());
    hijos.push(l.alto(10.0).into_any_element());
    let total =
        if lr.citas.len() == 1 { "Fue tu única cita del año.".to_owned() } else { format!("Una de las {} citas que guardaste este año.", lr.citas.len()) };
    hijos.push(l.aparece(0.58, l.texto(total, 12.0).color(blanco(0.54))).into_any_element());
    marco(l, Marca::de(r), hijos, true).into_any_element()
}

//! Rankings de libros y la cita del año.

use super::*;

/// Un top de cinco con puesto, portada, barra y detalle.
pub(crate) fn ranking(r: &Resumen<'_>, l: &Lienzo, (rotulo, titulo): (&str, &str), filas: Vec<(Obra<'_>, f32, String)>) -> AnyElement {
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
pub(super) fn fila_ranking(l: &Lienzo, n: usize, (obra, parte, detalle): (Obra<'_>, f32, String), fila_alto: f32) -> Div {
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
pub(super) fn cita_(r: &Resumen<'_>, l: &Lienzo, _: &mut Window) -> AnyElement {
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

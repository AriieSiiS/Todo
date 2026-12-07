//! Fila de pestañas por expansión, cada una con su progreso.

use super::*;

/// Una pestaña por expansión: nombre, «hechos de total» y barra fina.
pub(super) fn fila(estado: &EstadoLogros, nombres: &[String], elegida: usize, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let todos = estado.datos.as_ref().map_or(&[][..], |d| d.lista.as_slice());
    let pestanas = nombres.iter().enumerate().map(|(n, nombre)| {
        let miembros: Vec<&Logro> = todos.iter().filter(|l| estado.grupo_de(l) == nombre).collect();
        pestana((n, nombre), &miembros, n == elegida, tema, cx)
    });
    div().flex().flex_wrap().gap(px(8.0)).children(pestanas)
}

fn pestana((n, nombre): (usize, &str), miembros: &[&Logro], activa: bool, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let hechos = miembros.iter().filter(|l| l.desbloqueado == Some(true)).count();
    let fraccion = if miembros.is_empty() { 0.0 } else { hechos as f32 / miembros.len() as f32 };
    let color = if activa { tema.acento } else { tema.texto_suave };
    let barra = div()
        .h(px(4.0))
        .rounded(px(3.0))
        .overflow_hidden()
        .bg(con_alfa(tema.texto_suave, 0.22))
        .child(div().h_full().w(gpui_kit::relative(fraccion.clamp(0.0, 1.0))).bg(tema.m3_primario));
    let titulo = div()
        .flex()
        .items_baseline()
        .gap(px(8.0))
        .child(Texto::new(nombre.to_owned(), color).tam(14.0).peso(700).una_linea())
        .child(Texto::new(format!("{hechos} de {}", miembros.len()), tema.m3_variante).tam(12.0).una_linea());
    div()
        .id(SharedString::from(format!("pestana-logros-{n}")))
        .min_w(px(150.0))
        .px(px(14.0))
        .py(px(8.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .rounded(px(10.0))
        .cursor_pointer()
        .bg(if activa { superficie(tema) } else { con_alfa(tema.acento, 0.06) })
        .child(titulo)
        .child(barra)
        .on_click(cx.listener(move |p, _, _, cx| p.con_logros(cx, |l| l.pestana = n)))
}

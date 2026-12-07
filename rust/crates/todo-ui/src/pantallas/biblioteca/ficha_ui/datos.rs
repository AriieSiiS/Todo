//! La portada y los datos de la ficha: líneas, notas largas y el selector de estado.

use super::*;

/// Portada de 244 × 416 con sombra y, en libros, el % leído.
pub(super) fn portada(e: &ElementoBiblioteca, tema: &Tema) -> Div {
    let sombra = BoxShadow { color: hsla(argb(0x260F_1B0C)), offset: point(px(0.0), px(8.0)), blur_radius: px(18.0), spread_radius: px(0.0), inset: false };
    let leido = (e.tipo == TipoBiblioteca::Libro && (e.reading.is_some() || e.estado == EstadoBiblioteca::Completado)).then(|| {
        let texto = Texto::new(format!("{}%", ficha::porcentaje_leido(e)), argb(0xFFFF_FFFF)).tam(10.0).peso(800);
        let circulo = div().relative().size(px(28.0)).flex().items_center().justify_center().rounded_full().bg(argb(0xD920_2732));
        div()
            .absolute()
            .top(px(12.0))
            .right(px(12.0))
            .child(circulo.child(div().absolute().inset_0().rounded_full().border_1().border_color(con_alfa(argb(0xFFFF_FFFF), 0.18))).child(texto))
    });
    let dentro = div().absolute().inset_0().rounded(px(10.0)).overflow_hidden().child(comun::portada(e, 34.0, 10.0));
    div()
        .relative()
        .w(px(244.0))
        .h(px(416.0))
        .flex_none()
        .rounded(px(10.0))
        .bg(tema.panel)
        .shadow(vec![sombra])
        .child(dentro)
        .children(leido)
        .child(borde(tema, 10.0))
}

/// Fila de la ficha (`_LibraryDetailLine`): icono, etiqueta y valor.
pub(super) fn linea(etiqueta: &'static str, valor: String, estado: EstadoBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let largo = etiqueta == "Notas" && (valor.chars().count() > 120 || valor.contains('\n'));
    let valor: AnyElement = match etiqueta {
        "Estado" => selector_estado(estado, cx).into_any_element(),
        "Notas" if largo => notas_largas(valor, tema, cx).into_any_element(),
        _ => Texto::new(if valor.is_empty() { "-".into() } else { valor }, tema.texto_fuerte)
            .tam(14.0)
            .peso(700)
            .max_lineas(2)
            .seleccionable(etiqueta)
            .into_any_element(),
    };
    linea_con(etiqueta, valor, tema)
}

/// La fila con su icono y etiqueta, y el valor ya hecho.
pub(crate) fn linea_con(etiqueta: &'static str, valor: AnyElement, tema: &Tema) -> Div {
    div()
        .relative()
        .px(px(10.0))
        .py(px(8.0))
        .flex()
        .items_start()
        .rounded(px(8.0))
        .bg(tema.panel)
        .child(borde(tema, 8.0))
        .child(Icono::new(comun::icono_campo(etiqueta), tema.acento).tam(17.0))
        .child(div().w(px(10.0)).flex_none())
        .child(comun::flexible(1.0).child(Texto::new(etiqueta, tema.texto_suave).tam(13.0).peso(700)))
        .child(div().w(px(14.0)).flex_none())
        .child(comun::flexible(2.0).child(valor))
}

/// Las notas largas: tres líneas y «Leer notas completas».
pub(super) fn notas_largas(valor: String, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let enlace = Texto::new("Leer notas completas", tema.acento).tam(13.0).peso(700).subrayado();
    div()
        .id("leer-notas")
        .flex()
        .flex_col()
        .cursor_pointer()
        .child(Texto::new(valor, tema.texto_fuerte).tam(14.0).peso(700).max_lineas(3).seleccionable("notas-resumidas"))
        .child(div().h(px(5.0)))
        .child(enlace)
        .on_click(cx.listener(|p, _, _, cx| p.ver_notas_ficha(true, cx)))
}

/// Pastilla del estado con la flecha, que abre el menú de estados.
pub(super) fn selector_estado(estado: EstadoBiblioteca, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let (fondo, tinta) = match estado {
        EstadoBiblioteca::Pendiente => (0xFFEC_EFF3, 0xFF68_7384),
        EstadoBiblioteca::EnCurso => (0xFFE4_EFDF, 0xFF52_6A45),
        EstadoBiblioteca::Completado => (0xFFDC_ECCF, 0xFF4E_703B),
    };
    let medida = todo_ui_kit::menu::Medida::default();
    let capa = medida.capa();
    let pastilla = div()
        .id("estado-ficha")
        .relative()
        .px(px(10.0))
        .py(px(1.0))
        .flex()
        .items_center()
        .rounded_full()
        .bg(argb(fondo))
        .cursor_pointer()
        .child(Texto::new(textos::estado_singular(Some(estado)), argb(tinta)).tam(13.0).alto(1.2).peso(700))
        .child(div().w(px(4.0)))
        .child(Icono::new(i::KEYBOARD_ARROW_DOWN_ROUNDED, argb(tinta)).tam(16.0))
        .child(capa)
        .on_click(cx.listener(move |p, _, _, cx| p.abrir_menu_estado(medida.ancla(), cx)));
    div().flex().child(pastilla)
}

//! La tarjeta de un logro: icono, textos y pie.

use super::*;

/// Icono del logro (gris si falta) a 64 de lado.
pub(super) fn icono_logro(l: &Logro, hecho: bool, tema: &Tema) -> Div {
    let reserva = {
        let tema = *tema;
        move || {
            div().size_full().bg(tema.m3_contenedor_maximo).flex().items_center().justify_center().child(Icono::new(i::EMOJI_EVENTS_OUTLINED, tema.m3_variante))
        }
    };
    let imagen: AnyElement = match &l.icono {
        Some(r) => nitida(r.clone()).object_fit(ObjectFit::Cover).with_fallback(move || reserva().into_any_element()).into_any_element(),
        None => div()
            .size_full()
            .bg(tema.m3_contenedor_maximo)
            .flex()
            .items_center()
            .justify_center()
            .child(Icono::new(if hecho { i::EMOJI_EVENTS } else { i::LOCK_OUTLINE }, tema.m3_variante))
            .into_any_element(),
    };
    div().size(px(64.0)).flex_none().rounded(px(8.0)).overflow_hidden().opacity(if hecho { 1.0 } else { 0.6 }).child(imagen)
}

/// Nombre, descripción (dos líneas) y pie.
pub(super) fn textos_logro(l: &Logro, hecho: bool, tema: &Tema) -> Div {
    let descripcion = if !l.descripcion.is_empty() {
        l.descripcion.clone()
    } else if l.oculto {
        "Logro oculto".to_owned()
    } else {
        "Sin descripción".to_owned()
    };
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(Texto::new(l.nombre.clone(), tema.texto_fuerte).tam(14.5).peso(700).una_linea())
        .child(div().h(px(2.0)))
        .child(div().flex_1().min_h_0().child(Texto::new(descripcion, tema.m3_variante).tam(12.5).max_lineas(2)))
        .child(Texto::new(pie(l), if hecho { argb(VERDE) } else { tema.m3_variante }).tam(11.0).peso(600).una_linea())
}

/// `_AchievementTile` con el menú del botón derecho (grupos).
pub(super) fn tarjeta(l: &Logro, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let id = l.id.clone();
    tarjeta_logro(l, tema).on_mouse_down(
        MouseButton::Right,
        cx.listener(move |p, ev: &MouseDownEvent, _, cx| {
            let menu = (id.clone(), Ancla::Raton(ev.position));
            p.con_logros(cx, move |l| l.menu = Some(menu));
        }),
    )
}

/// `_AchievementTile`.
pub(crate) fn tarjeta_logro(l: &Logro, tema: &Tema) -> Div {
    let hecho = l.desbloqueado == Some(true);
    let verde = argb(VERDE);
    let (icono, textos) = (icono_logro(l, hecho, tema), textos_logro(l, hecho, tema));
    let borde = if hecho { borde_de_color(verde, 12.0).border(px(1.6)) } else { borde_de_color(tema.m3_divisor, 12.0) };
    div()
        .relative()
        .h(px(112.0))
        .p(px(10.0))
        .flex()
        .items_center()
        .rounded(px(12.0))
        .bg(superficie(tema))
        .child(borde)
        .child(icono)
        .child(div().w(px(12.0)).flex_none())
        .child(textos)
}

/// Fecha, «Estado no disponible» y rareza.
pub(super) fn pie(l: &Logro) -> String {
    let mut partes = Vec::new();
    if l.desbloqueado == Some(true) && l.momento > 0 {
        if let Some(fecha) = chrono::DateTime::from_timestamp(l.momento, 0) {
            let local = fecha.with_timezone(&chrono::Local);
            partes.push(local.format("%-d/%-m/%Y").to_string());
        }
    } else if l.desbloqueado.is_none() {
        partes.push("Estado no disponible".to_owned());
    }
    partes.extend(l.rareza.map(|r| format!("{} %", decimal(r))));
    partes.join("  ·  ")
}

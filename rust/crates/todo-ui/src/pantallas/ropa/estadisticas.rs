//! Pestaña Estadísticas (`_WardrobeStatsTab`).

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::PantallaRopa;

pub(super) fn vista(p: &PantallaRopa, tema: &Tema, cx: &Context<PantallaRopa>) -> AnyElement {
    let cifras = p.datos.read(cx).espacio.cifras_ropa();
    let metricas = div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .child(metrica("Prendas", cifras.prendas.to_string(), i::CHECKROOM_ROUNDED, tema))
        .child(metrica("Usos registrados", cifras.usos.to_string(), i::EVENT_AVAILABLE_ROUNDED, tema))
        .child(metrica("Sin estrenar", cifras.sin_estrenar.to_string(), i::NEW_RELEASES_OUTLINED, tema))
        .child(metrica("Favoritas", cifras.favoritas.to_string(), i::FAVORITE_ROUNDED, tema));
    let categorias = cifras.por_categoria.into_iter().map(|(nombre, n)| Fila::new(nombre).fin(Texto::cuerpo(n.to_string(), tema.m3_variante)).dibujar(tema));
    div()
        .id("estadisticas-ropa")
        .size_full()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .child(metricas)
                .child(div().h(px(20.0)))
                .child(Texto::titulo_grande("Por categoría", tema.m3_sobre_menu))
                .child(div().h(px(8.0)))
                .children(categorias),
        )
        .into_any_element()
}

/// `_WardrobeMetric`: tarjeta de 210 con el icono, el número y la etiqueta.
fn metrica(etiqueta: &'static str, valor: String, icono: char, tema: &Tema) -> Div {
    let textos = div().flex().flex_col().child(Texto::titular_pequeno(valor, tema.m3_sobre_menu)).child(Texto::cuerpo(etiqueta, tema.texto_fuerte));
    div()
        .relative()
        .w(px(210.0))
        .p(px(18.0))
        .flex()
        .items_center()
        .bg(tema.panel)
        .rounded(px(18.0))
        .child(Icono::new(icono, tema.m3_icono))
        .child(div().w(px(12.0)))
        .child(textos)
        .child(borde_de_color(tema.borde_panel, 18.0))
}

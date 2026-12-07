//! Acciones de la ficha, incluidos los tomos de un manga con colección.

use gpui_kit::{div, prelude::*, px, Context, Div, MouseButton, SharedString, Stateful};
use todo_aplicacion::biblioteca::ficha;
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde;
use todo_ui_kit::tema::{argb, con_alfa, mezclar};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::ficha_ui::Ficha;
use super::PantallaBiblioteca;

/// Icono y su tamaño.
type ConIcono = Option<(char, f32)>;

pub fn pie(f: &Ficha, e: &ElementoBiblioteca, espacio: &Espacio, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let mut fila = div().pl(px(28.0)).pr(px(28.0)).pt(px(16.0)).pb(px(18.0)).flex().flex_wrap().items_center().gap(px(10.0));
    fila = fila.child(secundario("ficha-cerrar", (None, None), "Cerrar", tema).on_click(cx.listener(|p, _, _, cx| p.cerrar_ficha(cx))));
    fila = fila.children(consultas(f, e, espacio, tema, cx)).child(div().flex_1());
    if f.indice > 0 {
        let anterior = secundario("ficha-anterior", (Some((i::CHEVRON_LEFT_ROUNDED, 20.0)), None), "Anterior", tema);
        fila = fila.child(anterior.px(px(24.0)).on_click(cx.listener(|p, _, _, cx| p.mover_ficha(-1, false, cx))));
    }
    if f.indice + 1 < f.ids.len() {
        let siguiente = secundario("ficha-siguiente", (None, Some((i::CHEVRON_RIGHT_ROUNDED, 20.0))), "Siguiente", tema);
        fila = fila.child(siguiente.px(px(24.0)).on_click(cx.listener(|p, _, _, cx| p.mover_ficha(1, false, cx))));
    }
    if e.tipo != TipoBiblioteca::Libro || f.pestana != 1 {
        let id = e.id.clone();
        fila = fila.child(editar().on_click(cx.listener(move |p, _, window, cx| {
            p.cerrar_ficha(cx);
            p.editar_obra(&id, false, window, cx);
        })));
    }
    fila
}

/// Wiki, tomos, temporadas, el enlace externo y la guía, si los hay.
fn consultas(f: &Ficha, e: &ElementoBiblioteca, espacio: &Espacio, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Vec<Stateful<Div>> {
    // Clic: abre la wiki (o deja elegirla); botón derecho: cambiarla.
    let wiki = secundario("ficha-wiki", (Some((i::AUTO_STORIES_OUTLINED, 18.0)), None), "Wiki", tema)
        .on_click(cx.listener(|p, _, window, cx| p.wiki(false, window, cx)))
        .on_mouse_down(MouseButton::Right, cx.listener(|p, _, window, cx| p.wiki(true, window, cx)));
    let mut botones = vec![wiki];
    if let Some(coleccion) = super::colecciones::catalogo().coleccion_de_tomos(espacio, e) {
        let nombre = coleccion.nombre.clone();
        botones.push(
            secundario("ficha-tomos", (Some((i::MENU_BOOK_OUTLINED, 18.0)), None), "Ver tomos", tema)
                .on_click(cx.listener(move |p, _, _, cx| p.abrir_coleccion_de(&nombre, cx))),
        );
    }
    if e.temporada.is_some() {
        let id = e.id.clone();
        botones.push(
            secundario("ficha-temporadas", (Some((i::MOVIE_CREATION_OUTLINED, 18.0)), None), "Ver temporadas", tema)
                .on_click(cx.listener(move |p, _, _, cx| p.abrir_temporadas(&id, cx))),
        );
    }
    if let Some(enlace) = ficha::enlace_externo(e.enlace.as_deref()) {
        let texto = format!("Abrir en {}", ficha::nombre_ficha_externa(e.tipo));
        botones.push(secundario("ficha-enlace", (Some((i::OPEN_IN_NEW_ROUNDED, 18.0)), None), texto, tema).on_click(move |_, _, cx| cx.open_url(&enlace)));
    }
    if let Some(guia) = f.guia.clone() {
        botones
            .push(secundario("ficha-guia", (Some((i::EMOJI_EVENTS_OUTLINED, 18.0)), None), "Guía", tema).on_click(move |_, _, cx| cx.open_with_system(&guia)));
    }
    botones
}

/// Los botones piden 48 de alto, pero en escritorio Flutter usa densidad
/// compacta: 8 menos de alto y de ancho mínimo.
const DENSIDAD: f32 = 8.0;
const ALTO: f32 = 48.0 - DENSIDAD;

/// `_libraryDetailSecondaryButtonStyle`: 40 de alto, 92 de ancho mínimo,
/// fondo del panel, borde fino y radio 8. Con icono delante, 16 y 24 a los
/// lados (`OutlinedButton.icon`); si no, 24.
pub(super) fn secundario(id: &'static str, (antes, despues): (ConIcono, ConIcono), texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    let tinta = tema.texto_fuerte;
    let encima = mezclar(con_alfa(tinta, 0.08), tema.panel);
    let icono = |(c, t): (char, f32)| Icono::new(c, tinta).tam(t);
    let izquierda = if antes.is_some() && despues.is_none() { 16.0 } else { 24.0 };
    div()
        .id(id)
        .relative()
        .flex_none()
        .h(px(ALTO))
        .min_w(px(100.0 - DENSIDAD))
        .pl(px(izquierda))
        .pr(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(if antes.is_some() && despues.is_none() { 8.0 } else { 6.0 }))
        .rounded(px(8.0))
        .bg(tema.panel)
        .cursor_pointer()
        .hover(move |s| s.bg(encima))
        .child(borde(tema, 8.0))
        .children(antes.map(icono))
        .child(Texto::boton(texto, tinta).una_linea())
        .children(despues.map(icono))
}

/// Editar: verde, texto blanco, 116 × 40 y radio 8.
fn editar() -> Stateful<Div> {
    verde("ficha-editar", i::EDIT_OUTLINED, "Editar")
}

/// `FilledButton.icon` verde de la ficha: texto blanco, 116 × 40 y radio 8.
pub(super) fn verde(id: &'static str, icono: char, texto: &'static str) -> Stateful<Div> {
    let blanco = argb(0xFFFF_FFFF);
    div()
        .id(id)
        .flex_none()
        .h(px(ALTO))
        .min_w(px(124.0 - DENSIDAD))
        .pl(px(16.0))
        .pr(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .rounded(px(8.0))
        .bg(argb(0xFF60_7A4D))
        .cursor_pointer()
        .child(Icono::new(icono, blanco).tam(18.0))
        .child(Texto::boton(texto, blanco).una_linea())
}

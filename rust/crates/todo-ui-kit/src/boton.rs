//! Botones con el aspecto de los de Flutter (relleno, contorno, texto e icono).
//!
//! En escritorio Flutter usa densidad compacta: los botones con texto miden
//! 32 px de alto. Los de icono mantienen 40 px.

use gpui_kit::{div, prelude::*, px, Div, ElementId, Rgba, SharedString, Stateful};

use crate::icono::Icono;
use crate::tema::con_alfa;
use crate::texto::Texto;
use crate::Tema;

fn base(id: impl Into<SharedString>) -> Stateful<Div> {
    div().id(ElementId::Name(id.into())).flex().flex_none().items_center().justify_center().cursor_pointer()
}

/// Etiqueta de botón (`labelLarge`: 14 px, peso 500).
pub fn etiqueta(texto: impl Into<SharedString>, color: Rgba) -> Texto {
    Texto::boton(texto, color).una_linea()
}

/// Botón con contorno (`OutlinedButton` del tema): borde fino, radio 16.
pub fn contorno(id: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    let tinta = tema.texto_fuerte;
    base(id)
        .h(px(32.0))
        // 18 del tema; aquí el borde de 1 sí ocupa sitio.
        .px(px(17.0))
        .border_1()
        .border_color(tema.borde_panel)
        .rounded(px(16.0))
        .hover(move |s| s.bg(con_alfa(tinta, 0.08)))
}

/// `OutlinedButton.icon`: icono de 18 en el color primario, 8 de separación
/// y el texto.
pub fn contorno_con_icono(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    contorno(id, tema).pl(px(15.0)).child(Icono::new(icono, tema.m3_primario).tam(18.0)).child(div().w(px(8.0))).child(etiqueta(texto, tema.texto_fuerte))
}

/// `OutlinedButton.icon` del tema de Todo: el icono va en la tinta del
/// texto (`foregroundColor: ink`), como en las fechas de los diálogos.
pub fn contorno_icono_tinta(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    let tinta = tema.texto_fuerte;
    contorno(id, tema).child(Icono::new(icono, tinta).tam(18.0)).child(div().w(px(8.0))).child(etiqueta(texto, tinta))
}

/// Botón relleno (`FilledButton` del tema): fondo musgo, radio 16.
pub fn relleno(id: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    base(id).h(px(32.0)).px(px(14.0)).bg(tema.acento).rounded(px(16.0))
}

/// `FilledButton` con color propio (p. ej. el rojo de «Borrar»): 18 a los lados.
pub fn relleno_de_color(id: impl Into<SharedString>, texto: impl Into<SharedString>, fondo: Rgba, tinta: Rgba) -> Stateful<Div> {
    base(id).h(px(32.0)).px(px(18.0)).bg(fondo).rounded(px(16.0)).child(etiqueta(texto, tinta))
}

/// `FilledButton.icon` (y `.tonalIcon`, que el tema pinta igual):
/// fondo musgo, 18 a los lados, icono de 18 y 8 de separación.
/// Tinta de los botones rellenos sobre el acento (`onPrimary` del tema).
pub fn tinta_relleno(tema: &Tema) -> Rgba {
    if tema.oscuro {
        tema.m3_sobre_primario
    } else {
        crate::tema::argb(0xFFFF_FFFF)
    }
}

pub fn relleno_con_icono(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    let tinta = tinta_relleno(tema);
    let fondo = tema.acento;
    base(id)
        .h(px(32.0))
        .px(px(18.0))
        .bg(fondo)
        .rounded(px(16.0))
        .hover(move |s| s.bg(crate::tema::velo(fondo, tinta)))
        .child(Icono::new(icono, tinta).tam(18.0))
        .child(div().w(px(8.0)))
        .child(etiqueta(texto, tinta))
}

/// Botón tonal con fondo propio (`FilledButton.tonal`).
pub fn tonal(id: impl Into<SharedString>, fondo: Rgba) -> Stateful<Div> {
    base(id).h(px(32.0)).px(px(14.0)).bg(fondo).rounded(px(16.0))
}

/// `TextButton.icon`: icono de 18 y texto en el color primario.
pub fn texto_con_icono(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    let color = tema.m3_primario;
    base(id)
        .h(px(32.0))
        .pl(px(12.0))
        .pr(px(16.0))
        .rounded_full()
        .hover(move |s| s.bg(con_alfa(color, 0.08)))
        .child(Icono::new(icono, color).tam(18.0))
        .child(div().w(px(8.0)))
        .child(etiqueta(texto, color))
}

/// `TextButton` solo con texto.
pub fn texto(id: impl Into<SharedString>, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    texto_de_color(id, texto, tema.m3_primario)
}

/// `TextButton` con un color propio (p. ej. la acción de un aviso).
pub fn texto_de_color(id: impl Into<SharedString>, texto: impl Into<SharedString>, color: Rgba) -> Stateful<Div> {
    base(id).h(px(32.0)).px(px(12.0)).rounded_full().hover(move |s| s.bg(con_alfa(color, 0.08))).child(etiqueta(texto, color))
}

/// `IconButton`: 40 × 40 con icono de 24.
pub fn de_icono(id: impl Into<SharedString>, icono: char, color: Rgba) -> Stateful<Div> {
    de_icono_tam(id, icono, color, 24.0)
}

/// `IconButton` de 40 × 40 con un icono de otro tamaño.
pub fn de_icono_tam(id: impl Into<SharedString>, icono: char, color: Rgba, tam: f32) -> Stateful<Div> {
    base(id).size(px(40.0)).rounded_full().hover(move |s| s.bg(con_alfa(color, 0.08))).child(Icono::new(icono, color).tam(tam))
}

/// Botón principal de la cabecera de una página (`_HeaderActionButton`):
/// tonal verde oscuro, 48 de alto, 154 de ancho mínimo, texto de 15 en negrita.
pub fn accion_cabecera(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>) -> Stateful<Div> {
    let fondo = crate::tema::argb(0xFF26_3625);
    let tinta = crate::tema::argb(0xFFFF_FCF8);
    base(id)
        .h(px(48.0))
        .min_w(px(154.0))
        .px(px(18.0))
        .bg(fondo)
        .rounded_full()
        .hover(move |s| s.bg(crate::tema::velo(fondo, tinta)))
        .child(Icono::new(icono, tinta).tam(18.0))
        .child(div().w(px(8.0)))
        .child(Texto::new(texto, tinta).tam(15.0).peso(700).alto(20.0 / 15.0).espaciado(0.1).una_linea())
}

/// Botón secundario de la cabecera (`_HeaderSecondaryButton`): contorno sobre
/// el panel, 48 de alto, 154 de ancho mínimo y texto de 15 en negrita. El
/// borde de `OutlinedButton` no ocupa sitio.
pub fn secundario_cabecera(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    let (fondo, tinta) = (tema.panel, tema.texto_fuerte);
    base(id)
        .relative()
        .h(px(48.0))
        .min_w(px(154.0))
        .px(px(18.0))
        .bg(fondo)
        .rounded_full()
        .hover(move |s| s.bg(crate::tema::velo(fondo, tinta)))
        .child(crate::superficie::borde_de_color(tema.borde_panel, 24.0))
        .child(Icono::new(icono, tinta).tam(18.0))
        .child(div().w(px(8.0)))
        .child(Texto::new(texto, tinta).tam(15.0).peso(700).alto(20.0 / 15.0).espaciado(0.1).una_linea())
}

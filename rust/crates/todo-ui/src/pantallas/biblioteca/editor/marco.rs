//! Marco del editor: cabecera, «Tipo de contenido», portada y pie.

use gpui_kit::{div, point, prelude::*, px, AnyElement, App, BoxShadow, Context, Div, KeyDownEvent, MouseButton, Stateful, Window};
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{borde, borde_de_color, divisor};
use todo_ui_kit::tema::{argb, con_alfa, hsla};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use todo_ui_kit::aviso::Aviso as AvisoKit;
use todo_ui_kit::dialogo;

use super::{lineas, proposito, EditorObra, Modo, ANCHO, PRIORIDAD};
use crate::pantallas::biblioteca::comun;

impl Render for EditorObra {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let alto = f32::from(window.viewport_size().height) - 60.0;
        let contenido = panel(self, &tema, window, cx);
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        div()
            .child(dialogo::libre("editor-biblioteca", (ANCHO, alto, 18.0), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(lineas::menu(self, cx))
            .children(self.selector.clone())
            .children(self.aviso.as_ref().map(|(t, _)| AvisoKit::new(t.clone())))
    }
}

/// Verde del botón de guardar.
const VERDE: u32 = 0xFF60_7A4D;

pub(super) fn panel(e: &EditorObra, tema: &Tema, window: &Window, cx: &Context<EditorObra>) -> Div {
    let cuerpo = div()
        .id("cuerpo-editor-biblioteca")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&e.desplazamiento)
        .pt(px(24.0))
        .px(px(28.0))
        .pb(px(28.0))
        .flex()
        .flex_col()
        .children((!e.editando()).then(|| tipos(e, tema, cx)))
        .child(contenido(e, tema, window, cx));
    div().size_full().flex().flex_col().child(cabecera(e, tema, cx)).child(divisor(tema)).child(cuerpo).child(divisor(tema)).child(pie(e, tema, cx))
}

/// Icono del tipo, título, subtítulo y la cruz.
fn cabecera(e: &EditorObra, tema: &Tema, cx: &Context<EditorObra>) -> Div {
    let (titulo, subtitulo) = match &e.modo {
        Modo::Obra(Some(_)) | Modo::Catalogo { .. } => (e.titulo.clone(), format!("{} · Edición", e.tipo_obra)),
        Modo::Obra(None) => ("Añadir a la biblioteca".to_owned(), "Guarda algo pendiente, en curso o completado.".to_owned()),
        Modo::Proposito => ("Añadir propósito".to_owned(), "Registra algo que quieres completar este año.".to_owned()),
    };
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(titulo, tema.texto_fuerte).tam(23.0).peso(800).una_linea())
        .child(div().h(px(3.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-editor-biblioteca", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    div()
        .flex_none()
        .flex()
        .items_center()
        .pt(px(22.0))
        .pl(px(28.0))
        .pr(px(24.0))
        .pb(px(18.0))
        .child(Icono::new(comun::icono(e.d.tipo), comun::color(e.d.tipo)).tam(30.0))
        .child(div().w(px(14.0)).flex_none())
        .child(textos)
        .child(cerrar)
}

/// «Tipo de contenido» y los tres botones (solo al añadir).
fn tipos(e: &EditorObra, tema: &Tema, cx: &Context<EditorObra>) -> Div {
    let boton = |tipo: TipoBiblioteca, texto: &'static str| {
        let activo = e.d.tipo == tipo;
        let color = if activo { tema.acento } else { tema.texto_fuerte };
        let sombra = activo.then(|| BoxShadow {
            color: hsla(con_alfa(tema.acento, 0.08)),
            offset: point(px(0.0), px(6.0)),
            blur_radius: px(16.0),
            spread_radius: px(0.0),
            inset: false,
        });
        let marco = if activo { borde_de_color(tema.acento, 8.0).border(px(1.4)) } else { borde(tema, 8.0) };
        div()
            .id(texto)
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(68.0))
            .px(px(18.0))
            .flex()
            .items_center()
            .rounded(px(8.0))
            .bg(tema.panel)
            .shadow(sombra.into_iter().collect())
            .cursor_pointer()
            .child(marco)
            .child(Icono::new(comun::icono(tipo), color))
            .child(div().w(px(12.0)).flex_none())
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(texto, color).peso(if activo { 700 } else { 600 }).una_linea()))
            .on_click(cx.listener(move |e, _, _, cx| e.poner_tipo(tipo, cx)))
    };
    let fila = div()
        .flex()
        .gap(px(12.0))
        .child(boton(TipoBiblioteca::Juego, "Juego"))
        .child(boton(TipoBiblioteca::Libro, "Libro / Manga"))
        .child(boton(TipoBiblioteca::PeliSerie, "Película / Serie / Anime"));
    div().flex().flex_col().child(Texto::cuerpo("Tipo de contenido", tema.texto_fuerte).peso(700)).child(div().h(px(12.0))).child(fila).child(div().h(px(26.0)))
}

/// Portada a la izquierda y campos a la derecha.
fn contenido(e: &EditorObra, tema: &Tema, window: &Window, cx: &Context<EditorObra>) -> AnyElement {
    let fila = div().flex().child(portada(e, tema, cx)).child(div().w(px(30.0)).flex_none());
    if e.modo == Modo::Proposito {
        return fila.items_center().child(proposito::campos(e, tema, window, cx)).into_any_element();
    }
    let ficha = div().flex_1().min_w_0().child(lineas::campos(e, tema, window, cx));
    fila.items_start().child(ficha).into_any_element()
}

fn etiqueta_imagen(tipo: TipoBiblioteca) -> &'static str {
    match tipo {
        TipoBiblioteca::Juego => "Carátula",
        TipoBiblioteca::Libro => "Portada",
        TipoBiblioteca::PeliSerie => "Póster",
    }
}

/// `_LibraryImageDropField`: 244 × 416, clic para elegir, Ctrl+V para pegar
/// y «Pegar imagen» debajo.
fn portada(e: &EditorObra, tema: &Tema, cx: &Context<EditorObra>) -> Div {
    let vista = if e.d.portada.trim().is_empty() {
        vacia(e.d.tipo, tema).into_any_element()
    } else {
        div().size_full().rounded(px(8.0)).overflow_hidden().child(comun::portada_de(Some(&e.d.portada), e.d.tipo, 34.0, 8.0)).into_any_element()
    };
    let zona: Stateful<Div> = div()
        .id("portada-editor-biblioteca")
        .track_focus(&e.foco_portada)
        .relative()
        .h(px(416.0))
        .rounded(px(8.0))
        .bg(tema.panel)
        .shadow(vec![BoxShadow {
            color: hsla(argb(0x260F_1B0C)),
            offset: point(px(0.0), px(8.0)),
            blur_radius: px(18.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .cursor_pointer()
        .child(borde(tema, 8.0))
        .child(vista)
        .on_mouse_down(MouseButton::Left, cx.listener(|e, _, window, cx| window.focus(&e.foco_portada, cx)))
        .on_click(cx.listener(|e, _, _, cx| e.elegir_portada(cx)))
        .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key == "v" && ev.keystroke.modifiers.control {
                cx.stop_propagation();
                e.pegar_portada(cx);
            }
        }));
    let pegar = boton::contorno_con_icono("pegar-portada", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema)
        .w_full()
        .justify_center()
        .on_click(cx.listener(|e, _, _, cx| e.pegar_portada(cx)));
    div().w(px(244.0)).flex_none().flex().flex_col().child(zona).child(div().h(px(10.0))).child(pegar)
}

/// `_LibraryImagePlaceholder`.
fn vacia(tipo: TipoBiblioteca, tema: &Tema) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(Icono::new(comun::icono(tipo), tema.texto_fuerte).tam(34.0))
        .child(div().h(px(18.0)))
        .child(Texto::cuerpo(etiqueta_imagen(tipo), tema.texto_fuerte).peso(600))
        .child(div().h(px(18.0)))
        .child(div().px(px(18.0)).child(Texto::cuerpo("Haz clic para seleccionar una imagen", tema.texto_suave).alto(1.35).centrado()))
        .child(div().h(px(18.0)))
        .child(Texto::new("JPG, PNG · Máx. 5MB", tema.texto_suave).tam(12.0))
}

/// «Cancelar» a la izquierda y «Guardar» o «Añadir» a la derecha (48 de alto).
fn pie(e: &EditorObra, tema: &Tema, cx: &Context<EditorObra>) -> Div {
    let cancelar = div()
        .id("cancelar-editor-biblioteca")
        .relative()
        .h(px(48.0))
        .min_w(px(100.0))
        .px(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(borde(tema, 8.0))
        .child(boton::etiqueta("Cancelar", tema.m3_primario))
        .on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let blanco = argb(0xFFFF_FFFF);
    let texto = if e.editando() { "Guardar" } else { "Añadir" };
    let guardar = div()
        .id("guardar-editor-biblioteca")
        .h(px(48.0))
        .min_w(px(132.0))
        .pl(px(16.0))
        .pr(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(argb(VERDE))
        .cursor_pointer()
        .hover(move |s| s.bg(con_alfa(argb(VERDE), 0.92)))
        .child(Icono::new(i::CHECK_ROUNDED, blanco).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta(texto, blanco))
        .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
    div().flex_none().flex().items_center().pt(px(16.0)).px(px(28.0)).pb(px(18.0)).child(cancelar).child(div().flex_1()).child(guardar)
}

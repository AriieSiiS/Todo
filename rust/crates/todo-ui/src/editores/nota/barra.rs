//! Barra de formato (`_NoteFormattingToolbar`) y menús del editor: emoji,
//! estilo de texto y plantillas.

use gpui_kit::{div, prelude::*, px, App, Context, Div, Stateful, Window};
use todo_ui_kit::bloques::markdown::Tipo;
use todo_ui_kit::campo::marcas::{CURSIVA, NEGRITA};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Medida, Menu, Opcion};
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::{iconos as i, Tema};

use super::{plantillas, EditorNota, Forma, MenuNota};

const EMOJIS: [&str; 12] = ["💡", "📌", "📝", "🎯", "✨", "❤️", "🏠", "🎬", "📚", "💻", "🛒", "🌱"];

/// Botón de la barra: `IconButton` con icono de 20 y fondo musgo al 16 % si
/// el formato está puesto.
fn boton(id: &'static str, icono: char, activo: bool, tema: &Tema) -> Stateful<Div> {
    let tinta = tema.texto_fuerte;
    div()
        .id(id)
        .size(px(40.0))
        .flex_none()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(activo, |d| d.bg(con_alfa(tema.acento, 0.16)))
        .hover(move |s| s.bg(con_alfa(tinta, 0.08)))
        .child(Icono::new(icono, tinta).tam(20.0))
}

/// Envuelve un botón para colgar de él un menú del editor.
pub(super) fn con_menu(boton: Stateful<Div>, menu: MenuNota, cx: &Context<EditorNota>) -> Div {
    let medida = Medida::default();
    let capa = medida.capa();
    let abrir = cx.listener(move |e, _, _, cx| e.abrir_menu(menu, medida.ancla(), cx));
    div().relative().flex_none().child(boton.on_click(abrir)).child(capa)
}

pub(super) fn barra(e: &EditorNota, tema: &Tema, cx: &Context<EditorNota>) -> impl IntoElement {
    let cuerpo = e.cuerpo.read(cx);
    let (negrita, cursiva) = (cuerpo.formato_activo(NEGRITA, cx), cuerpo.formato_activo(CURSIVA, cx));
    let formato = |bit: u8| cx.listener(move |e: &mut EditorNota, _, window, cx| e.cuerpo.update(cx, |c, cx| c.alternar_formato(bit, window, cx)));
    let tipo = |tipo: Tipo| cx.listener(move |e: &mut EditorNota, _, window, cx| e.cuerpo.update(cx, |c, cx| c.alternar_tipo(tipo.clone(), window, cx)));
    let separador = div().w(px(16.0)).h_full().py(px(9.0)).flex().justify_center().child(div().w(px(1.0)).h_full().bg(tema.m3_divisor));
    let estilo = div()
        .id("estilo-texto")
        .size(px(40.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(Icono::new(i::TITLE_ROUNDED, tema.m3_variante));
    div()
        .h(px(46.0))
        .flex_none()
        .px(px(6.0))
        .flex()
        .items_center()
        .bg(tema.panel_alt)
        .rounded(px(14.0))
        .child(boton("negrita", i::FORMAT_BOLD_ROUNDED, negrita, tema).on_click(formato(NEGRITA)))
        .child(boton("cursiva", i::FORMAT_ITALIC_ROUNDED, cursiva, tema).on_click(formato(CURSIVA)))
        .child(separador)
        .child(con_menu(estilo, MenuNota::Estilo, cx))
        .child(boton("lista-tareas", i::CHECK_BOX_OUTLINED, false, tema).on_click(tipo(Tipo::Tarea(false))))
        .child(boton("lista-vinetas", i::FORMAT_LIST_BULLETED_ROUNDED, false, tema).on_click(tipo(Tipo::Vineta)))
        .child(boton("lista-numerada", i::FORMAT_LIST_NUMBERED_ROUNDED, false, tema).on_click(tipo(Tipo::Numerada(1))))
}

type Accion = Box<dyn Fn(&mut EditorNota, &mut Window, &mut Context<EditorNota>)>;

/// El menú abierto, si hay.
pub(super) fn menu(e: &EditorNota, cx: &Context<EditorNota>) -> Option<Menu> {
    let (cual, ancla) = e.menu?;
    let accion = |f: Accion| {
        let yo = cx.weak_entity();
        move |w: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| f(e, w, cx));
        }
    };
    let opciones: Vec<Opcion> = match cual {
        MenuNota::Emoji => std::iter::once(Opcion::new("Sin emoji", accion(Box::new(|e, _, cx| poner_emoji(e, "", cx)))))
            .chain(EMOJIS.iter().map(|&emoji| Opcion::new(emoji, accion(Box::new(move |e, _, cx| poner_emoji(e, emoji, cx)))).tam(24.0)))
            .collect(),
        MenuNota::Estilo => ["Texto normal", "Título grande", "Título mediano", "Título pequeño"]
            .iter()
            .enumerate()
            .map(|(n, texto)| Opcion::new(*texto, accion(Box::new(move |e, w, cx| e.cuerpo.update(cx, |c, cx| c.poner_titulo(n as u8, w, cx))))))
            .collect(),
        MenuNota::Plantillas => {
            plantillas::TIPOS.iter().map(|&(tipo, texto)| Opcion::new(texto, accion(Box::new(move |e, w, cx| e.elegir_plantilla(tipo, w, cx))))).collect()
        }
    };
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| e.cerrar_menu(cx));
    };
    let menu = Menu::new(opciones, ancla, cerrar);
    Some(if e.forma == Forma::Dialogo { menu.sobre(10) } else { menu })
}

fn poner_emoji(e: &mut EditorNota, emoji: &str, cx: &mut Context<EditorNota>) {
    e.emoji = emoji.to_owned();
    cx.notify();
}

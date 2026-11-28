//! Panel «Nota rápida» de Hoy (`_ReferenceInboxPanel`).

use gpui_kit::{div, prelude::*, px, Context, SharedString};
use todo_aplicacion::{formato, notas};
use todo_dominio::enumerados::Seccion;
use todo_dominio::organizacion::Nota;
use todo_ui_kit::boton;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::velo;
use todo_ui_kit::texto::Texto;

use super::menus::{self, MenuHoy};
use super::{PantallaHoy, Vista};

pub fn panel(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let notas = v.espacio.notas_bandeja();
    let total = notas.len();
    let visibles: Vec<&Nota> = notas.into_iter().take(3).collect();
    let mut tarjeta = superficie(&v.tema).flex().flex_col().child(cabecera(v, cx)).child(apunte(v, cx)).child(divisor(&v.tema));
    if visibles.is_empty() {
        tarjeta = tarjeta.child(div().px(px(16.0)).py(px(12.0)).child(Texto::cuerpo("No tienes notas guardadas.", v.tema.texto_suave)));
    }
    let cuantas = visibles.len();
    for (indice, nota) in visibles.into_iter().enumerate() {
        tarjeta = tarjeta.child(fila(v, nota, cx));
        if indice + 1 != cuantas {
            tarjeta = tarjeta.child(divisor(&v.tema));
        }
    }
    tarjeta.child(pie(v, total, cx))
}

fn cabecera(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .pt(px(14.0))
        .px(px(16.0))
        .pb(px(8.0))
        .child(Icono::new(i::EDIT_NOTE_ROUNDED, v.tema.acento))
        .child(div().w(px(10.0)))
        .child(div().flex_1().child(Texto::titulo_medio("Nota rápida", v.tema.texto_fuerte)))
        .child(boton::de_icono("abrir-nota-rapida", i::OPEN_IN_NEW_ROUNDED, v.tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.pedir_nota(None, cx))))
}

/// `_QuickCaptureBar(compact: true)`.
fn apunte(v: &Vista, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let escribir = boton::tonal("escribir-nota", v.tema.panel_alt)
        .w_full()
        .child(Icono::new(i::EDIT_NOTE_ROUNDED, v.tema.texto_fuerte).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta("Escribir nota", v.tema.texto_fuerte))
        .on_click(cx.listener(|p, _, _, cx| p.pedir_nota(None, cx)));
    div()
        .px(px(16.0))
        .pb(px(10.0))
        .flex()
        .flex_col()
        .child(Texto::cuerpo("Apunta algo rápido y lo revisas después.", v.tema.texto_suave).alto(1.35))
        .child(div().h(px(12.0)))
        .child(escribir)
}

fn fila(v: &Vista, nota: &Nota, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let (titulo, _) = notas::partes(&nota.contenido);
    let emoji = nota.emoji.as_deref().unwrap_or_default();
    let texto = format!("{emoji} {titulo}").trim().to_owned();
    let meta = match &nota.programada {
        Some(fecha) => format!("Con fecha · {}", formato::fecha_corta(fecha.dia())),
        None => "Sin fecha".to_owned(),
    };
    div()
        .flex()
        .items_start()
        .px(px(18.0))
        .py(px(14.0))
        .child(Icono::new(i::NOTE_ALT_OUTLINED, v.tema.m3_icono).tam(18.0))
        .child(div().w(px(12.0)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::cuerpo(SharedString::from(texto), v.tema.texto_fuerte).max_lineas(2))
                .child(div().h(px(6.0)))
                .child(Texto::new(meta, v.tema.texto_suave).tam(12.6).alto(1.5)),
        )
        .child(menus::boton(
            boton::de_icono(SharedString::from(format!("menu-nota-{}", nota.id)), i::MORE_HORIZ_ROUNDED, v.tema.m3_icono),
            MenuHoy::Nota(nota.id.clone()),
            cx,
        ))
}

fn pie(v: &Vista, total: usize, cx: &Context<PantallaHoy>) -> impl IntoElement {
    let (panel, tinta) = (v.tema.panel, v.tema.texto_fuerte);
    div()
        .id("ver-todas-las-notas")
        .flex()
        .items_center()
        .px(px(16.0))
        .py(px(12.0))
        .rounded_b(px(26.0))
        .cursor_pointer()
        .hover(move |s| s.bg(velo(panel, tinta)))
        .on_click(cx.listener(|p, _, _, cx| p.cambiar(cx, |e| e.poner_seccion(Seccion::Notas))))
        .child(div().flex_1().child(Texto::cuerpo(format!("Ver todas las notas ({total})"), v.tema.texto_suave)))
        .child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, v.tema.m3_icono))
}

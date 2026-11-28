//! Secciones Hoy, Esta semana y Más antiguas (`_CompletedSectionCard`).

use gpui_kit::{div, prelude::*, px, Context, Div, SharedString};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::vista::{Fila, Vista};
use super::{tarjeta as panel, PantallaCompletadas};

const POR_PAGINA: usize = 10;
const TITULOS: [&str; 3] = ["Hoy", "Esta semana", "Más antiguas"];
/// Verde del círculo de «Reabrir tarea».
pub const VERDE: u32 = 0xFF6F_8D5E;

pub fn tarjeta(p: &PantallaCompletadas, v: &Vista, seccion: usize, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let indices = &v.secciones[seccion];
    let paginas = indices.len().div_ceil(POR_PAGINA).max(1);
    let pagina = p.paginas[seccion].min(paginas - 1);
    let mut tarjeta = panel(tema, false)
        .pt(px(14.0))
        .px(px(18.0))
        .pb(px(8.0))
        .flex()
        .flex_col()
        .child(cabecera(v, seccion, tema))
        .child(div().h(px(10.0)))
        .child(divisor(tema));
    if indices.is_empty() {
        let vacio = Texto::new("No hay tareas completadas en este periodo.", tema.texto_suave).tam(13.0);
        tarjeta = tarjeta.child(div().py(px(13.0)).child(vacio));
    }
    let visibles: Vec<&Fila> = indices.iter().skip(pagina * POR_PAGINA).take(POR_PAGINA).map(|&n| &v.todas[n]).collect();
    for (n, f) in visibles.iter().enumerate() {
        if n > 0 {
            tarjeta = tarjeta.child(div().h(px(1.0)).flex_none().bg(con_alfa(tema.borde_panel, 0.72)));
        }
        tarjeta = tarjeta.child(fila(p, f, tema, cx));
    }
    if paginas > 1 {
        tarjeta = tarjeta.child(divisor(tema)).child(paginador(seccion, pagina, paginas, tema, cx));
    }
    tarjeta
}

/// Título de 23, contador y, a media fila, la fecha.
fn cabecera(v: &Vista, seccion: usize, tema: &Tema) -> Div {
    let cuenta = chip::insignia(v.secciones[seccion].len().to_string(), argb(0xFFF1_ECE4), argb(0xFF66_5E54), tema);
    let subtitulo = &v.subtitulos[seccion];
    div()
        .flex()
        .items_center()
        .child(Texto::titular(TITULOS[seccion], tema.texto_fuerte).tam(23.0).una_linea())
        .child(div().w(px(9.0)).flex_none())
        .child(cuenta)
        .when(!subtitulo.is_empty(), |d| {
            d.child(div().flex_1()).child(div().flex_1().min_w_0().child(Texto::new(subtitulo.clone(), tema.texto_suave).tam(13.0).una_linea()))
        })
}

/// `_CompletedTaskRow`: 50 de alto.
fn fila(p: &PantallaCompletadas, f: &Fila, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let id = f.id.clone();
    let reabrir = div()
        .id(SharedString::from(format!("reabrir-{}", f.id)))
        .size(px(26.0)) // 34 menos los 8 de la densidad compacta
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|s| s.bg(con_alfa(argb(VERDE), 0.08)))
        .child(Icono::new(i::CHECK_CIRCLE_ROUNDED, argb(VERDE)).tam(22.0))
        .on_click(cx.listener(move |p, _, _, cx| p.reabrir(id.clone(), cx)));
    let titulo = Texto::new(f.titulo.clone(), tema.texto_suave).tam(15.0).tachado(true).una_linea();
    let hora = div().min_w(px(70.0)).flex().justify_end().child(Texto::new(f.hora.clone(), tema.texto_suave).tam(13.0).una_linea());
    div()
        .h(px(50.0))
        .flex()
        .items_center()
        .child(reabrir)
        .child(div().w(px(10.0)).flex_none())
        .child(div().flex_1().min_w_0().child(titulo))
        .when_some(f.categoria.clone(), |d, (nombre, color)| d.child(div().w(px(12.0)).flex_none()).child(chip::suave(nombre, None, Some(argb(color)), tema)))
        .when_some(f.proyecto.clone(), |d, nombre| d.child(div().w(px(10.0)).flex_none()).child(chip::suave(nombre, None, None, tema)))
        .child(div().w(px(14.0)).flex_none())
        .child(hora)
        .child(div().w(px(4.0)).flex_none())
        .child(mas(p, &f.id, tema, cx))
}

/// Botón «⋮» (`PopupMenuButton` con icono de 20).
fn mas(p: &PantallaCompletadas, id: &str, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let medida = p.botones.borrow_mut().entry(id.to_owned()).or_default().clone();
    let id = id.to_owned();
    let boton =
        boton::de_icono_tam(SharedString::from(format!("mas-{id}")), i::MORE_VERT, tema.texto_fuerte, 20.0).on_click(cx.listener(move |p, _, _, cx| {
            p.menu = Some(id.clone());
            cx.notify();
        }));
    div().relative().flex_none().child(medida.capa()).child(boton)
}

/// «Página x de n» con las flechas.
fn paginador(seccion: usize, pagina: usize, paginas: usize, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Div {
    let flecha = |icono: char, nombre: &str, activa: bool, destino: usize, cx: &mut Context<PantallaCompletadas>| {
        let color = if activa { tema.m3_variante } else { con_alfa(tema.texto_fuerte, 0.38) };
        let boton = boton::de_icono(SharedString::from(format!("{nombre}-{seccion}")), icono, color);
        if activa {
            boton.on_click(cx.listener(move |p, _, _, cx| {
                p.paginas[seccion] = destino;
                cx.notify();
            }))
        } else {
            boton.cursor_default()
        }
    };
    let anterior = flecha(i::CHEVRON_LEFT_ROUNDED, "anterior", pagina > 0, pagina.saturating_sub(1), cx);
    let siguiente = flecha(i::CHEVRON_RIGHT_ROUNDED, "siguiente", pagina + 1 < paginas, pagina + 1, cx);
    let texto = Texto::new(format!("Página {} de {paginas}", pagina + 1), tema.texto_suave).tam(13.0).una_linea();
    div().py(px(4.0)).flex().items_center().justify_center().child(anterior).child(texto).child(siguiente)
}

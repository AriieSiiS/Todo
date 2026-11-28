//! Diálogos de Completadas y el menú «⋮» de cada fila.

use chrono::Duration;
use gpui_kit::{div, prelude::*, px, AnyElement, App, ClipboardItem, Context, Div, SharedString, Stateful, Window};
use todo_ui_kit::dialogo::Dialogo as Panel;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::menu::{Menu, Opcion};
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::secciones::VERDE;
use super::vista::Vista;
use super::{estadisticas, Dialogo, PantallaCompletadas};

/// Envuelve un cambio de la pantalla para un botón de un menú o diálogo.
fn accion(
    cx: &Context<PantallaCompletadas>,
    f: impl Fn(&mut PantallaCompletadas, &mut Context<PantallaCompletadas>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let pantalla = cx.weak_entity();
    move |_, cx| {
        let _ = pantalla.update(cx, |p, cx| f(p, cx));
    }
}

/// Menú «⋮» con «Recuperar tarea».
pub fn menu(p: &PantallaCompletadas, cx: &Context<PantallaCompletadas>) -> Option<AnyElement> {
    let id = p.menu.clone()?;
    let ancla = p.botones.borrow().get(&id)?.ancla();
    let opciones = vec![Opcion::new("Recuperar tarea", accion(cx, move |p, cx| p.reabrir(id.clone(), cx)))];
    Some(Menu::new(opciones, ancla, accion(cx, |p, cx| p.cerrar(cx))).into_any_element())
}

pub fn dialogo(p: &PantallaCompletadas, v: &Vista, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Option<AnyElement> {
    let panel = match p.dialogo.clone()? {
        Dialogo::Estadisticas => estadisticas_rapidas(v, tema, cx),
        Dialogo::Recuperar => recuperar(v, tema, cx),
        Dialogo::Resumen { semanas_atras, copiado } => resumen_semanal(p, semanas_atras, copiado, tema, cx),
    };
    Some(panel.into_any_element())
}

fn estadisticas_rapidas(v: &Vista, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Panel {
    let cerrar = boton::texto("cerrar-estadisticas", "Cerrar", tema).on_click(cx.listener(|p, _, _, cx| p.cerrar(cx)));
    Panel::new("Estadísticas rápidas", div().w(px(420.0)).child(estadisticas::cuerpo(v, tema)), accion(cx, |p, cx| p.cerrar(cx))).accion(cerrar)
}

/// `_showCompletedRecoveryDialog`: lista de todas; al pulsar una, se reabre.
fn recuperar(v: &Vista, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Panel {
    let mut lista = div().id("recuperar-lista").size_full().overflow_y_scroll().flex().flex_col();
    for (n, f) in v.todas.iter().enumerate() {
        if n > 0 {
            lista = lista.child(divisor(tema));
        }
        let id = f.id.clone();
        let fila = Fila::new(f.titulo.clone())
            .subtitulo(f.hora.clone())
            .inicio(Icono::new(i::CHECK_CIRCLE_ROUNDED, argb(VERDE)))
            .fin(Icono::new(i::RESTORE_ROUNDED, tema.m3_variante))
            .sin_margen()
            .dibujar(tema)
            .px(px(4.0));
        let fila =
            div().id(SharedString::from(format!("recuperar-{n}"))).cursor_pointer().hover(|s| s.bg(con_alfa(tema.texto_fuerte, 0.08))).child(fila).on_click(
                cx.listener(move |p, _, _, cx| {
                    p.dialogo = None;
                    p.reabrir(id.clone(), cx);
                }),
            );
        lista = lista.child(fila);
    }
    let alto = (68.0 * v.todas.len() as f32).min(420.0);
    let cancelar = boton::texto("cancelar-recuperar", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| p.cerrar(cx)));
    Panel::new("Recuperar una tarea", div().w(px(480.0)).h(px(alto)).child(lista), accion(cx, |p, cx| p.cerrar(cx))).accion(cancelar)
}

/// `_WeeklySummaryDialog`: texto de la semana con flechas y «Copiar».
fn resumen_semanal(p: &PantallaCompletadas, semanas_atras: i64, copiado: bool, tema: &Tema, cx: &mut Context<PantallaCompletadas>) -> Panel {
    let espacio = &p.datos.read(cx).espacio;
    let texto = espacio.resumen_semanal(espacio.inicio_semana() - Duration::days(7 * semanas_atras));
    let ir = move |semanas: i64| {
        move |p: &mut PantallaCompletadas, _: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut Context<PantallaCompletadas>| {
            p.dialogo = Some(Dialogo::Resumen { semanas_atras: semanas, copiado: false });
            cx.notify();
        }
    };
    let anterior = boton::de_icono("resumen-anterior", i::CHEVRON_LEFT_ROUNDED, tema.m3_variante).on_click(cx.listener(ir(semanas_atras + 1)));
    let siguiente = if semanas_atras == 0 {
        boton::de_icono("resumen-siguiente", i::CHEVRON_RIGHT_ROUNDED, con_alfa(tema.texto_fuerte, 0.38)).cursor_default()
    } else {
        boton::de_icono("resumen-siguiente", i::CHEVRON_RIGHT_ROUNDED, tema.m3_variante).on_click(cx.listener(ir(semanas_atras - 1)))
    };
    let para_copiar = texto.clone();
    let (icono, etiqueta) = if copiado { (i::CHECK_ROUNDED, "Copiado") } else { (i::COPY_ROUNDED, "Copiar") };
    let copiar = boton::texto_con_icono("resumen-copiar", icono, etiqueta, tema).on_click(cx.listener(move |p, _, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(para_copiar.clone()));
        p.dialogo = Some(Dialogo::Resumen { semanas_atras, copiado: true });
        cx.notify();
    }));
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let cerrar = boton::relleno_de_color("resumen-cerrar", "Cerrar", tema.acento, tinta).on_click(cx.listener(|p, _, _, cx| p.cerrar(cx)));
    Panel::new("Resumen semanal", div().w(px(560.0)).child(lineas(&texto, tema)), accion(cx, |p, cx| p.cerrar(cx)))
        .sin_ancho_maximo()
        .junto_al_titulo(div().flex().child(anterior).child(siguiente))
        .accion(copiar)
        .accion(cerrar)
}

/// El texto línea a línea, con altura 1,4 (las vacías dejan su hueco).
fn lineas(texto: &str, tema: &Tema) -> Stateful<Div> {
    let filas =
        texto.lines().map(|l| if l.is_empty() { div().h(px(15.0 * 1.4)) } else { div().child(Texto::cuerpo(l.to_owned(), tema.m3_variante).alto(1.4)) });
    div().id("resumen-texto").max_h(px(560.0)).overflow_y_scroll().flex().flex_col().children(filas)
}

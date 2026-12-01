//! Cuerpo de Viajes: próximos por fecha de ida y, debajo, «Pasados».

use chrono::NaiveDate;
use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Rgba, SharedString};
use todo_aplicacion::viajes::{cuenta_atras, en_curso, rango};
use todo_dominio::viajes::Viaje;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{chip, iconos as i, Tema};

use super::PantallaViajes;

pub fn vista(p: &PantallaViajes, tema: &Tema, cx: &mut Context<PantallaViajes>) -> Div {
    let espacio = &p.datos.read(cx).espacio;
    let hoy = espacio.dia_logico();
    let (proximos, pasados) = espacio.viajes_listados(p.archivados);
    let (proximos, pasados): (Vec<Viaje>, Vec<Viaje>) = (proximos.into_iter().cloned().collect(), pasados.into_iter().cloned().collect());
    if proximos.is_empty() && pasados.is_empty() {
        return div().flex_1().min_h_0().child(vacio(p.archivados, tema));
    }
    let mut hijos: Vec<AnyElement> = Vec::new();
    for v in &proximos {
        hijos.push(tarjeta(v, hoy, tema, cx).into_any_element());
        hijos.push(div().h(px(12.0)).into_any_element());
    }
    if !pasados.is_empty() {
        hijos.push(div().pt(px(6.0)).pb(px(10.0)).child(Texto::titulo_medio("Pasados", tema.texto_fuerte)).into_any_element());
        for v in &pasados {
            hijos.push(tarjeta(v, hoy, tema, cx).into_any_element());
            hijos.push(div().h(px(12.0)).into_any_element());
        }
    }
    let lista = div().id("viajes-lista").absolute().top_0().left_0().size_full().overflow_y_scroll().flex().flex_col();
    div().flex_1().min_h_0().relative().child(lista.children(hijos.into_iter().map(|h| div().flex_none().child(h))))
}

/// `_TripsEmpty`.
fn vacio(archivados: bool, tema: &Tema) -> Div {
    let titulo = if archivados { "No hay viajes archivados" } else { "Aún no hay viajes" };
    let mut columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(i::LUGGAGE_ROUNDED, tema.texto_suave).tam(46.0))
        .child(div().h(px(12.0)))
        .child(Texto::titulo_medio(titulo, tema.texto_fuerte));
    if !archivados {
        columna = columna.child(div().h(px(6.0))).child(Texto::cuerpo("Crea uno con sus fechas, reservas, documentos y maleta.", tema.texto_suave));
    }
    div().size_full().flex().items_center().justify_center().child(columna)
}

/// `_TripCard`: icono, nombre, destino y fechas, y la cuenta atrás.
fn tarjeta(v: &Viaje, hoy: NaiveDate, tema: &Tema, cx: &mut Context<PantallaViajes>) -> impl IntoElement {
    let ahora = en_curso(v, hoy);
    let icono = div()
        .size(px(52.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(16.0))
        .bg(con_alfa(tema.acento, 0.16))
        .child(Icono::new(if ahora { i::FLIGHT_ROUNDED } else { i::LUGGAGE_ROUNDED }, tema.acento));
    let linea = if v.destino.is_empty() { rango(v) } else { format!("{} · {}", v.destino, rango(v)) };
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::titulo_medio(v.nombre.clone(), tema.texto_fuerte).una_linea())
        .child(div().h(px(3.0)))
        .child(Texto::cuerpo(linea, tema.texto_suave).una_linea());
    let cuenta = chip::suave(cuenta_atras(v, hoy), Some(i::SCHEDULE_ROUNDED), ahora.then_some(tema.exito), tema);
    let (id, fondo_encima) = (v.id.clone(), encima(tema));
    div()
        .id(SharedString::from(format!("viaje-{}", v.id)))
        .p(px(18.0))
        .flex()
        .items_center()
        .bg(tema.panel)
        .rounded(px(24.0))
        .cursor_pointer()
        .hover(move |s| s.bg(fondo_encima))
        .on_click(cx.listener(move |p, _, _, cx| p.abrir(id.clone(), cx)))
        .child(icono)
        .child(div().w(px(16.0)).flex_none())
        .child(textos)
        .child(div().w(px(12.0)).flex_none())
        .child(cuenta)
}

/// El panel con el velo de «ratón encima» de `InkWell` ya mezclado.
fn encima(tema: &Tema) -> Rgba {
    let (panel, v) = (tema.panel, tema.velo_raton());
    let mezcla = |a: f32, b: f32| a * (1.0 - v.a) + b * v.a;
    Rgba { r: mezcla(panel.r, v.r), g: mezcla(panel.g, v.g), b: mezcla(panel.b, v.b), a: panel.a }
}

//! Pestaña Estadísticas de un libro (`BookStatisticsPanel`): cuatro cifras,
//! el selector de gráficas (calendario de calor, por días, por hora y por
//! meses) y cuatro notas.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div};
use todo_aplicacion::biblioteca::estadisticas::Estadisticas;
use todo_aplicacion::biblioteca::{colecciones::es_tomo, progreso};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::graficas::{self, Cifra, DatosCalor};
use super::PantallaBiblioteca;

const VISTAS: [&str; 4] = ["Calendario de calor", "Por días", "Por hora", "Por meses"];
const ICONOS: [char; 4] = [i::SCHEDULE_ROUNDED, i::AUTO_STORIES_OUTLINED, i::CALENDAR_TODAY_OUTLINED, i::LOCAL_FIRE_DEPARTMENT_OUTLINED];
/// Alturas fijas: cifras (con su borde), notas y selector con su hueco.
const ALTO_CIFRAS: f32 = 15.0 + 13.0 * 1.45 + 10.0 + 32.0 + 15.0;
const ALTO_NOTAS: f32 = 13.0 * 1.45 + 4.0 + 15.0 * 1.5;
const ALTO_SELECTOR: f32 = 3.0 + 6.0 + 12.0 * 1.5 + 6.0 + 3.0 + 14.0;

pub fn panel(e: &ElementoBiblioteca, (vista, hoy): (usize, chrono::NaiveDate), (ancho, alto): (f32, f32), cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    if es_tomo(e) && e.lectura().is_none() {
        return capitulos(e, &tema).into_any_element();
    }
    let datos = Estadisticas::de(e, hoy);
    let compacto = alto < 380.0;
    let (hueco_arriba, hueco_abajo) = if compacto { (12.0, 10.0) } else { (24.0, 20.0) };
    let alto_grafica = (alto - ALTO_CIFRAS - hueco_arriba - hueco_abajo - ALTO_NOTAS - ALTO_SELECTOR).max(0.0);
    let grafica = match vista {
        1 => graficas::barras(&datos.por_dias(hoy), alto_grafica, &tema),
        2 => graficas::barras(&datos.por_hora(), alto_grafica, &tema),
        3 => graficas::meses_libro(&datos, alto_grafica, &tema),
        _ => {
            let calor = DatosCalor { diarios: &datos.resumen.diarios, paginas: &datos.paginas_diarias, unidad: datos.unidad, hoy, hitos: datos.hitos() };
            graficas::calor(&calor, (ancho, alto_grafica), None, &tema)
        }
    };
    let mut cifras: Vec<_> = datos.cifras().into_iter().zip(ICONOS).map(|((etiqueta, valor), icono)| Cifra { icono, etiqueta, valor, comparacion: None }).collect();
    if es_tomo(e) {
        let total = e.progreso_total.filter(|&n| n > 0).map_or_else(|| "—".into(), |n| n.to_string());
        cifras.push(Cifra { icono: i::MENU_BOOK_OUTLINED, etiqueta: "Capítulos del tomo".into(), valor: total, comparacion: None });
    }
    let elegir = Rc::new(|p: &mut PantallaBiblioteca, n: usize, cx: &mut Context<PantallaBiblioteca>| p.con_ficha(cx, |f| f.vista_estadisticas = n));
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(graficas::cifras(cifras, &tema))
        .child(div().h(px(hueco_arriba)))
        .child(graficas::pestanas(("vista-lectura", &VISTAS), vista, elegir, &tema, cx))
        .child(div().h(px(14.0)))
        .child(div().h(px(alto_grafica)).child(grafica))
        .child(div().h(px(hueco_abajo)))
        .child(notas(&datos, &tema))
        .into_any_element()
}

fn capitulos(e: &ElementoBiblioteca, tema: &Tema) -> Div {
    let total = e.progreso_total.filter(|&n| n > 0);
    let leidos = match e.estado {
        EstadoBiblioteca::Completado => total.or(e.progreso_actual),
        EstadoBiblioteca::EnCurso => Some(progreso::actual_efectivo(e)),
        EstadoBiblioteca::Pendiente => Some(0),
    };
    let cifras = [("Capítulos leídos", leidos), ("Capítulos del tomo", total)].into_iter().map(|(etiqueta, n)| Cifra {
        icono: i::MENU_BOOK_OUTLINED,
        etiqueta: etiqueta.into(),
        valor: n.map_or_else(|| "—".into(), |n| n.to_string()),
        comparacion: None,
    }).collect();
    graficas::cifras(cifras, tema)
}

/// `_ReadingNote` de dos en dos líneas, 28 entre ellas.
fn notas(datos: &Estadisticas, tema: &Tema) -> Div {
    let nota = |(etiqueta, valor): (&'static str, String)| {
        div()
            .flex()
            .flex_col()
            .child(Texto::pequeno(etiqueta, tema.m3_variante))
            .child(div().h(px(4.0)))
            .child(Texto::cuerpo(valor, tema.m3_sobre_menu).peso(600))
    };
    div().flex().flex_wrap().gap_x(px(28.0)).gap_y(px(8.0)).children(datos.notas().into_iter().map(nota))
}

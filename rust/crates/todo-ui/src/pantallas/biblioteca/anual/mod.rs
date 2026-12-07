//! «Tu año de lectura» (`AnnualReadingStatisticsDialog`): cifras del año con
//! la comparación con el anterior, el propósito y tres pestañas (Actividad,
//! Estantería y Récords y hábitos), cada una con sus vistas.

mod acumulado;
mod estanteria;
mod habitos;
mod ritmo;

use std::rc::Rc;

use chrono::{Datelike, NaiveDate};
use gpui_kit::{div, prelude::*, px, relative, AnyElement, App, Context, Div, Window};
use todo_aplicacion::biblioteca::anual::{self, Anual};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Medida, Menu, Opcion};
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, iconos as i, Tema};

use super::graficas::{self, Cifra, DatosCalor};
use super::PantallaBiblioteca;

const PRIORIDAD: usize = 8;
const ICONOS: [char; 4] = [i::SCHEDULE_ROUNDED, i::CALENDAR_TODAY_OUTLINED, i::AUTO_STORIES_OUTLINED, i::TASK_ALT_ROUNDED];
const PESTANAS: [&str; 3] = ["Actividad", "Estantería", "Récords y hábitos"];
const VISTAS: [&[&str]; 3] = [&["Mes a mes", "Calendario", "Ritmo", "Acumulado"], &["Resumen", "Ritmo por libro"], &["Resumen", "Mapa de hábitos"]];

/// El diálogo abierto.
pub struct EstadoAnual {
    anio: i32,
    pestana: usize,
    /// Vista elegida en cada pestaña.
    vistas: [usize; 3],
    /// Día marcado con el ratón en «Acumulado».
    dia: Option<usize>,
    menu_anio: bool,
    medida_anio: Medida,
    /// Hueco de la vista y de la gráfica que se dibuja a mano.
    medida_cuerpo: Medida,
    medida_grafica: Medida,
}

impl PantallaBiblioteca {
    pub(super) fn abrir_anual(&mut self, cx: &mut Context<Self>) {
        let anio = self.datos.read(cx).espacio.ahora().year();
        self.anual = Some(EstadoAnual {
            anio,
            pestana: 0,
            vistas: [0; 3],
            dia: None,
            menu_anio: false,
            medida_anio: Medida::default(),
            medida_cuerpo: Medida::default(),
            medida_grafica: Medida::default(),
        });
        cx.notify();
    }

    fn con_anual(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut EstadoAnual)) {
        if let Some(a) = &mut self.anual {
            cambio(a);
        }
        cx.notify();
    }

    /// Abre la ficha de un libro encima (sola, sin Anterior ni Siguiente).
    fn abrir_libro_anual(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Rc<[String]> = Rc::from(vec![id.to_owned()]);
        self.abrir_ficha(id, ids, window, cx);
    }
}

/// Libros de la biblioteca.
fn libros(obras: &[ElementoBiblioteca]) -> Vec<&ElementoBiblioteca> {
    obras.iter().filter(|e| e.tipo == TipoBiblioteca::Libro).collect()
}

pub fn capas(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(a) = &p.anual else { return Vec::new() };
    let tema = Tema::actual(cx);
    let espacio = &p.datos.read(cx).espacio;
    let hoy = espacio.ahora().date();
    let lista = libros(&espacio.estado.biblioteca);
    let datos = Anual::new(&lista, a.anio, hoy);
    let (titulo, parte, estado) = anual::proposito(&espacio.estado.propositos, a.anio, hoy);
    let cifras =
        datos.cifras().into_iter().zip(ICONOS).map(|((etiqueta, valor, cmp), icono)| Cifra { icono, etiqueta, valor, comparacion: Some(cmp) }).collect();
    let cuerpo = div().relative().flex_1().min_h_0().child(a.medida_cuerpo.capa_viva()).child(cuerpo(a, (&lista, &datos, hoy), &tema, window, cx));
    let contenido = div()
        .size_full()
        .pl(px(28.0))
        .pr(px(24.0))
        .pt(px(20.0))
        .pb(px(24.0))
        .flex()
        .flex_col()
        .child(cabecera(a, &tema, cx))
        .child(div().h(px(18.0)))
        .child(graficas::cifras(cifras, &tema))
        .child(div().h(px(14.0)))
        .child(proposito((titulo, parte, estado), &tema))
        .child(div().h(px(16.0)))
        .child(selectores(a, &tema, cx))
        .child(div().h(px(14.0)))
        .child(cuerpo);
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| {
            p.anual = None;
            cx.notify();
        });
    });
    let ventana = window.viewport_size();
    let hueco = dialogo::Hueco::con_margen(f32::from(ventana.width), f32::from(ventana.height), 18.0, (20.0, 20.0));
    let mut capas = vec![dialogo::libre("anual-lectura", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx)];
    capas.extend(a.menu_anio.then(|| menu_anio(a, &datos.anios, cx)));
    capas
}

/// Icono, «Tu año de lectura», el año (desplegable) y cerrar.
fn cabecera(a: &EstadoAnual, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let anio = div()
        .id("anio-lectura")
        .relative()
        .w(px(92.0))
        .flex_none()
        .p(px(10.0))
        .flex()
        .items_center()
        .rounded(px(4.0))
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(a.medida_anio.capa())
        .child(div().flex_1().child(Texto::new(a.anio.to_string(), tema.m3_sobre_menu).tam(14.0).peso(700)))
        .child(Icono::new(i::EXPAND_MORE_ROUNDED, tema.m3_variante).tam(20.0))
        .on_click(cx.listener(|p, _, _, cx| p.con_anual(cx, |a| a.menu_anio = true)));
    let cerrar = boton::de_icono("cerrar-anual", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| {
        p.anual = None;
        cx.notify();
    }));
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::INSIGHTS_ROUNDED, tema.m3_primario).tam(28.0))
        .child(div().w(px(14.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::titulo_grande("Tu año de lectura", tema.m3_sobre_menu).peso(800)))
        .child(anio)
        .child(cerrar)
}

fn menu_anio(a: &EstadoAnual, anios: &[i32], cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let yo = cx.weak_entity();
    let opciones = anios
        .iter()
        .map(|&anio| {
            let yo = yo.clone();
            Opcion::new(anio.to_string(), move |_, cx: &mut App| {
                let _ = yo.update(cx, |p, cx| {
                    p.con_anual(cx, |a| {
                        a.anio = anio;
                        a.menu_anio = false;
                        a.dia = None;
                    })
                });
            })
            .marcada(anio == a.anio)
        })
        .collect();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.con_anual(cx, |a| a.menu_anio = false));
    };
    Menu::new(opciones, a.medida_anio.ancla(), cerrar).sobre(PRIORIDAD + 1).into_any_element()
}

/// `_ReadingGoalProgress`: bandera, «Propósito: 3 de 12 libros», la barra y
/// cómo vas.
fn proposito((titulo, parte, estado): (String, f32, String), tema: &Tema) -> Div {
    let barra = div()
        .flex_1()
        .h(px(8.0))
        .rounded(px(4.0))
        .overflow_hidden()
        .bg(con_alfa(tema.m3_sobre_menu, 0.07))
        .child(div().h_full().w(relative(parte)).bg(tema.m3_primario));
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::FLAG_OUTLINED, tema.m3_primario).tam(18.0))
        .child(div().w(px(8.0)).flex_none())
        .child(Texto::cuerpo(titulo, tema.m3_sobre_menu).peso(700).una_linea())
        .child(div().w(px(14.0)).flex_none())
        .child(barra)
        .child(div().w(px(14.0)).flex_none())
        .child(div().max_w(relative(0.56)).child(Texto::pequeno(estado, tema.m3_variante).a_la_derecha()))
}

/// Las tres pestañas a la izquierda y las vistas de la elegida a la derecha.
fn selectores(a: &EstadoAnual, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let pestana = Rc::new(|p: &mut PantallaBiblioteca, n: usize, cx: &mut Context<PantallaBiblioteca>| p.con_anual(cx, |a| a.pestana = n));
    let vista = Rc::new(|p: &mut PantallaBiblioteca, n: usize, cx: &mut Context<PantallaBiblioteca>| {
        p.con_anual(cx, |a| {
            a.vistas[a.pestana] = n;
            a.dia = None;
        })
    });
    let ids = ["vista-actividad", "vista-estanteria", "vista-habitos"];
    div()
        .flex()
        .flex_wrap()
        .justify_between()
        .gap_x(px(12.0))
        .gap_y(px(8.0))
        .child(graficas::pestanas(("pestana-anual", &PESTANAS), a.pestana, pestana, tema, cx))
        .child(graficas::pestanas((ids[a.pestana], VISTAS[a.pestana]), a.vistas[a.pestana], vista, tema, cx))
}

/// Lo de la pestaña y vista elegidas.
fn cuerpo(
    a: &EstadoAnual,
    (lista, datos, hoy): (&[&ElementoBiblioteca], &Anual, NaiveDate),
    tema: &Tema,
    window: &mut Window,
    cx: &Context<PantallaBiblioteca>,
) -> AnyElement {
    let tam = a.medida_cuerpo.limites().size;
    let hueco = (f32::from(tam.width), f32::from(tam.height));
    match (a.pestana, a.vistas[a.pestana]) {
        (1, 1) => estanteria::ritmos(&anual::Detalles::new(lista, a.anio, hoy), tema, cx),
        (1, _) => estanteria::estanteria(datos, hueco.0, tema, cx),
        (2, 1) => habitos::mapa(&anual::Detalles::new(lista, a.anio, hoy).habitos, hueco, tema),
        (2, _) => habitos::records(datos, hueco.1, tema, cx),
        (_, 1) => {
            let calor = DatosCalor { diarios: &datos.resumen.diarios, paginas: &datos.paginas_diarias, unidad: datos.unidad, hoy, hitos: Default::default() };
            let anio = |m, d| NaiveDate::from_ymd_opt(a.anio, m, d).unwrap_or(hoy);
            graficas::calor(&calor, hueco, Some((anio(1, 1), anio(12, 31))), tema)
        }
        (_, 2) => ritmo::grafica(&anual::Ritmo::new(lista, a.anio, hoy), (hueco, &a.medida_grafica), tema, window),
        (_, 3) => acumulado::grafica(&anual::Detalles::new(lista, a.anio, hoy), (a.dia, &a.medida_grafica), tema, window, cx),
        _ => graficas::meses(&datos.resumen.mensuales, "Mes a mes", hueco.1, tema),
    }
}

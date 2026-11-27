//! Pestaña Planificador (`_WardrobePlannerTab`): los siete días de esta
//! semana y el diálogo «Planificar d/m».

use std::rc::Rc;

use chrono::{Datelike, NaiveDate};
use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Window};
use todo_dominio::ropa::{Clima, DiaPlanificado};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::PantallaRopa;

const DIAS: [&str; 7] = ["Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado", "Domingo"];

/// Diálogo abierto para un día.
pub(super) struct Planificar {
    dia: NaiveDate,
    conjunto: Option<String>,
    clima: Clima,
    menu: Option<Lista>,
    medida_conjunto: Medida,
    medida_clima: Medida,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lista {
    Conjunto,
    Clima,
}

pub(super) fn vista(p: &PantallaRopa, tema: &Tema, cx: &Context<PantallaRopa>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let sin_prendas = espacio.estado.prendas.is_empty();
    let filas = espacio.semana_ropa(espacio.ahora().date()).into_iter().map(|(dia, plan)| fila(dia, plan, sin_prendas, tema, cx));
    div().id("planificador-ropa").size_full().overflow_y_scroll().child(div().flex().flex_col().gap(px(8.0)).children(filas)).into_any_element()
}

fn fila(dia: NaiveDate, plan: Option<&DiaPlanificado>, sin_prendas: bool, tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let subtitulo = plan.map_or_else(
        || "Sin conjunto planificado".to_owned(),
        |p| {
            let base = format!("{} · {} prendas", p.clima.etiqueta(), p.prendas.len());
            if p.ocasion.is_empty() {
                base
            } else {
                format!("{base} · {}", p.ocasion)
            }
        },
    );
    let avatar = div()
        .size(px(40.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(tema.m3_contenedor_primario)
        .child(Texto::new(dia.day().to_string(), tema.m3_sobre_contenedor_primario).tam(16.0).peso(500));
    let boton = boton::de_icono(format!("planificar-{dia}"), i::EDIT_CALENDAR_ROUNDED, tema.m3_variante)
        .when(sin_prendas, |b| b.opacity(0.38))
        .when(!sin_prendas, |b| b.on_click(cx.listener(move |p, _, _, cx| p.abrir_planificar(dia, cx))));
    let dia_semana = DIAS[dia.weekday().num_days_from_monday() as usize];
    Fila::new(dia_semana).subtitulo(subtitulo).inicio(avatar).fin(boton).dibujar(tema).bg(tema.panel).rounded(px(14.0))
}

impl PantallaRopa {
    fn abrir_planificar(&mut self, dia: NaiveDate, cx: &mut Context<Self>) {
        let conjunto = self.datos.read(cx).espacio.estado.conjuntos.first().map(|c| c.id.clone());
        self.planificar =
            Some(Planificar { dia, conjunto, clima: Clima::Templado, menu: None, medida_conjunto: Medida::default(), medida_clima: Medida::default() });
        cx.notify();
    }

    fn con_planificar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Planificar)) {
        if let Some(p) = &mut self.planificar {
            cambio(p);
        }
        cx.notify();
    }

    fn guardar_plan(&mut self, cx: &mut Context<Self>) {
        let Some(plan) = self.planificar.take() else { return };
        if let Some(conjunto) = plan.conjunto {
            self.cambiar(cx, |e| e.planificar(plan.dia, &conjunto, plan.clima));
        }
        cx.notify();
    }
}

/// «Planificar d/m»: conjunto y clima.
pub(super) fn dialogo(p: &PantallaRopa, tema: &Tema, cx: &Context<PantallaRopa>) -> Option<Div> {
    let plan = p.planificar.as_ref()?;
    let espacio = &p.datos.read(cx).espacio;
    let nombre = plan.conjunto.as_ref().and_then(|id| espacio.estado.conjuntos.iter().find(|c| c.id == *id)).map(|c| c.nombre.clone()).unwrap_or_default();
    let abrir = |lista: Lista| cx.listener(move |p, _, _, cx| p.con_planificar(cx, |pl| pl.menu = Some(lista)));
    let conjunto = desplegable::campo("plan-conjunto", &Opcion::texto(nombre), None, &plan.medida_conjunto, tema).on_click(abrir(Lista::Conjunto));
    let clima = desplegable::campo("plan-clima", &Opcion::texto(plan.clima.etiqueta()), None, &plan.medida_clima, tema).on_click(abrir(Lista::Clima));
    let contenido =
        div().w(px(420.0)).flex().flex_col().child(con_etiqueta(conjunto, "Conjunto", tema)).child(div().h(px(10.0))).child(con_etiqueta(clima, "Clima", tema));
    let cerrar = {
        let yo = cx.weak_entity();
        move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| {
                p.planificar = None;
                cx.notify();
            });
        }
    };
    let cancelar = boton::texto("cancelar-plan", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| {
        p.planificar = None;
        cx.notify();
    }));
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let guardar = boton::relleno_de_color("guardar-plan", "Guardar", tema.acento, tinta)
        .when(plan.conjunto.is_none(), |b| b.opacity(0.38))
        .on_click(cx.listener(|p, _, _, cx| p.guardar_plan(cx)));
    let titulo = format!("Planificar {}/{}", plan.dia.day(), plan.dia.month());
    let marco_ = Dialogo::new(titulo, contenido, cerrar).accion(cancelar).accion(guardar);
    Some(div().child(marco_).children(menu(p, plan, cx)))
}

fn con_etiqueta(campo: impl IntoElement, etiqueta: &'static str, tema: &Tema) -> Div {
    div().relative().w_full().child(campo).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.m3_dialogo, 17.0))
}

fn menu(p: &PantallaRopa, plan: &Planificar, cx: &Context<PantallaRopa>) -> Option<desplegable::Menu> {
    let lista = plan.menu?;
    let conjuntos: Vec<(String, String)> = p.datos.read(cx).espacio.estado.conjuntos.iter().map(|c| (c.id.clone(), c.nombre.clone())).collect();
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| p.con_planificar(cx, |pl| pl.menu = None));
        })
    };
    let (opciones, elegida, medida) = match lista {
        Lista::Conjunto => {
            let elegida = conjuntos.iter().position(|(id, _)| Some(id) == plan.conjunto.as_ref()).unwrap_or(0);
            (conjuntos.iter().map(|(_, n)| Opcion::texto(n.clone())).collect(), elegida, &plan.medida_conjunto)
        }
        Lista::Clima => (
            Clima::TODOS.iter().map(|c| Opcion::texto(c.etiqueta())).collect(),
            Clima::TODOS.iter().position(|c| *c == plan.clima).unwrap_or(0),
            &plan.medida_clima,
        ),
    };
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let conjunto = conjuntos.get(n).map(|(id, _)| id.clone());
        let _ = yo.update(cx, |p, cx| {
            p.con_planificar(cx, |pl| {
                match lista {
                    Lista::Conjunto => pl.conjunto = conjunto.or(pl.conjunto.take()),
                    Lista::Clima => pl.clima = Clima::TODOS.get(n).copied().unwrap_or(pl.clima),
                }
                pl.menu = None;
            })
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, medida.limites(), al_elegir, cerrar).prioridad(12))
}

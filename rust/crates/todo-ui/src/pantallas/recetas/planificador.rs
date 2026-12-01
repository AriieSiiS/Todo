//! «Editar planificación semanal» (`_showWeeklyMenuPlannerEditor`): cada día
//! se despliega con sus cuatro comidas; al pulsar una se elige la receta
//! (`_pickWeeklyMenuRecipe`).

use gpui_kit::{
    div, prelude::*, px, uniform_list, AnyElement, AppContext, Context, Div, Entity, EventEmitter, SharedString, Stateful, UniformListScrollHandle, Window,
};
use todo_aplicacion::recetas::{comidas_planificadas, duracion, encaja_en, nombre_comida, nombre_dia};
use todo_dominio::recetas::{DiaMenu, Receta, TipoComida};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::PRIORIDAD;
use crate::datos::Datos;
use crate::editores::Cerrar;

/// El diálogo no pasa de 560 de ancho: quedan 512 para el contenido.
const ANCHO: f32 = 512.0;

/// `_weeklyMealIcon`.
pub fn icono_comida(c: TipoComida) -> char {
    match c {
        TipoComida::Desayuno => i::FREE_BREAKFAST_ROUNDED,
        TipoComida::Comida => i::LUNCH_DINING_ROUNDED,
        TipoComida::Merienda => i::COOKIE_OUTLINED,
        TipoComida::Cena => i::DINNER_DINING_ROUNDED,
    }
}

/// La comida que se está eligiendo y la búsqueda.
struct Eleccion {
    dia: DiaMenu,
    comida: TipoComida,
    busqueda: Entity<Campo>,
    lista: UniformListScrollHandle,
}

pub struct Planificador {
    datos: Entity<Datos>,
    menu: String,
    /// Días desplegados (al abrir, el lunes).
    abiertos: Vec<DiaMenu>,
    eleccion: Option<Eleccion>,
}

impl EventEmitter<Cerrar> for Planificador {}

impl Planificador {
    pub fn new(datos: Entity<Datos>, menu: String) -> Self {
        Self { datos, menu, abiertos: vec![DiaMenu::Lunes], eleccion: None }
    }

    fn alternar_dia(&mut self, dia: DiaMenu, cx: &mut Context<Self>) {
        if let Some(n) = self.abiertos.iter().position(|d| *d == dia) {
            self.abiertos.remove(n);
        } else {
            self.abiertos.push(dia);
        }
        cx.notify();
    }

    fn poner(&mut self, dia: DiaMenu, comida: TipoComida, receta: Option<String>, cx: &mut Context<Self>) {
        let menu = self.menu.clone();
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.poner_comida(&menu, dia, comida, receta.as_deref())));
        self.eleccion = None;
        cx.notify();
    }

    fn elegir(&mut self, dia: DiaMenu, comida: TipoComida, window: &mut Window, cx: &mut Context<Self>) {
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar receta"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        busqueda.update(cx, |c, cx| c.enfocar(window, cx));
        self.eleccion = Some(Eleccion { dia, comida, busqueda, lista: UniformListScrollHandle::new() });
        cx.notify();
    }
}

impl Render for Planificador {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let intro = Texto::cuerpo("Asigna una receta a cada momento del día. Puedes dejar huecos sin planificar.", tema.texto_suave);
        let dias = DiaMenu::TODOS.iter().map(|&dia| tarjeta_dia(self, dia, &tema, cx));
        let lista = div()
            .id("planificador")
            .w(px(ANCHO))
            .h(px(650.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(intro)
            .child(div().flex_none().h(px(12.0)))
            .children(dias);
        let listo = boton::relleno("planificador-listo", &tema)
            .child(boton::etiqueta("Listo", boton::tinta_relleno(&tema)))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        };
        let dialogo = Dialogo::new("Editar planificación semanal", lista, cerrar).accion(listo).prioridad(PRIORIDAD + 4);
        div().child(dialogo).children(eleccion(self, &tema, window, cx))
    }
}

/// `ExpansionTile` de un día en su tarjeta.
fn tarjeta_dia(p: &Planificador, dia: DiaMenu, tema: &Tema, cx: &Context<Planificador>) -> Div {
    let espacio = &p.datos.read(cx).espacio;
    let entradas = espacio.menu_semanal(&p.menu).map(|m| m.entradas()).unwrap_or_default();
    let abierto = p.abiertos.contains(&dia);
    let cuantas = entradas.iter().filter(|e| e.dia == dia).count();
    let flecha = Icono::new(if abierto { i::EXPAND_LESS } else { i::EXPAND_MORE }, if abierto { tema.m3_primario } else { tema.m3_variante }).tam(24.0);
    let cabeza = Fila::new(nombre_dia(dia)).subtitulo(comidas_planificadas(cuantas)).fin(flecha).dibujar(tema);
    let cabeza = div()
        .id(SharedString::from(format!("dia-{}", dia.texto())))
        .cursor_pointer()
        .child(cabeza)
        .on_click(cx.listener(move |p, _, _, cx| p.alternar_dia(dia, cx)));
    let comidas = abierto.then(|| {
        TipoComida::TODOS.iter().map(|&comida| {
            let receta = entradas.iter().find(|e| e.dia == dia && e.comida == comida).and_then(|e| espacio.receta(&e.receta)).map(|r| r.titulo.clone());
            fila_comida(dia, comida, receta, tema, cx)
        })
    });
    let tarjeta = div()
        .relative()
        .bg(tema.panel)
        .rounded(px(18.0))
        .flex()
        .flex_col()
        .child(cabeza)
        .children(comidas.into_iter().flatten())
        .child(borde_de_color(tema.borde_panel, 18.0));
    div().flex_none().pb(px(10.0)).child(tarjeta)
}

/// Una comida: su icono, la receta (o «Sin receta asignada»), quitar y la flecha.
fn fila_comida(dia: DiaMenu, comida: TipoComida, receta: Option<String>, tema: &Tema, cx: &Context<Planificador>) -> Stateful<Div> {
    let clave = format!("{}-{}", dia.texto(), comida.texto());
    let quitar = receta.is_some().then(|| {
        boton::de_icono(SharedString::from(format!("quitar-{clave}")), i::CLEAR_ROUNDED, tema.m3_variante).on_click(cx.listener(move |p, _, _, cx| {
            cx.stop_propagation();
            p.poner(dia, comida, None, cx);
        }))
    });
    let fin = div().flex().items_center().children(quitar).child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.m3_variante).tam(24.0));
    let subtitulo = receta.unwrap_or_else(|| "Sin receta asignada".to_owned());
    let fila =
        Fila::new(nombre_comida(comida)).subtitulo(subtitulo).inicio(Icono::new(icono_comida(comida), tema.m3_variante).tam(24.0)).fin(fin).dibujar(tema);
    div()
        .id(SharedString::from(format!("comida-{clave}")))
        .cursor_pointer()
        .child(fila)
        .on_click(cx.listener(move |p, _, window, cx| p.elegir(dia, comida, window, cx)))
}

/// «Elegir …»: la búsqueda y las recetas, primero las que encajan.
fn eleccion(p: &Planificador, tema: &Tema, window: &mut Window, cx: &mut Context<Planificador>) -> Option<AnyElement> {
    let e = p.eleccion.as_ref()?;
    let total = recetas(p, cx).len();
    let lista = uniform_list(
        "recetas-para-elegir",
        total,
        cx.processor(|p: &mut Planificador, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let Some(comida) = p.eleccion.as_ref().map(|e| e.comida) else { return Vec::new() };
            let lista = recetas(p, cx);
            rango.filter_map(|n| lista.get(n)).map(|r| opcion(r, comida, &tema, cx)).collect()
        }),
    )
    .track_scroll(&e.lista)
    .flex_1();
    let contenido = div()
        .w(px(ANCHO))
        .h(px(560.0))
        .flex()
        .flex_col()
        .child(marco::con_etiqueta(tema, &e.busqueda, Some(i::SEARCH_ROUNDED), window, cx))
        .child(div().h(px(10.0)))
        .child(lista);
    let cancelar = boton::texto("cancelar-eleccion", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| {
        p.eleccion = None;
        cx.notify();
    }));
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
        let _ = yo.update(cx, |p, cx| {
            p.eleccion = None;
            cx.notify();
        });
    };
    let titulo = format!("Elegir {}", nombre_comida(e.comida).to_lowercase());
    Some(Dialogo::new(titulo, contenido, cerrar).accion(cancelar).prioridad(PRIORIDAD + 6).into_any_element())
}

fn recetas(p: &Planificador, cx: &gpui_kit::App) -> Vec<Receta> {
    let Some(e) = p.eleccion.as_ref() else { return Vec::new() };
    let consulta = e.busqueda.read(cx).texto().to_owned();
    p.datos.read(cx).espacio.recetas_para_comida(&consulta, e.comida).into_iter().cloned().collect()
}

fn opcion(r: &Receta, comida: TipoComida, tema: &Tema, cx: &Context<Planificador>) -> Stateful<Div> {
    let icono = if encaja_en(r, comida) { i::AUTO_AWESOME_ROUNDED } else { i::RESTAURANT_MENU_ROUNDED };
    let fila =
        Fila::new(r.titulo.clone()).subtitulo(format!("{} · {}", r.categoria, duracion(r))).inicio(Icono::new(icono, tema.m3_variante).tam(24.0)).dibujar(tema);
    let id = r.id.clone();
    let velo = tema.velo_raton();
    div().id(SharedString::from(format!("elegir-{}", r.id))).cursor_pointer().hover(move |s| s.bg(velo)).child(fila).on_click(cx.listener(
        move |p, _, _, cx| {
            let Some((dia, comida)) = p.eleccion.as_ref().map(|e| (e.dia, e.comida)) else { return };
            p.poner(dia, comida, Some(id.clone()), cx);
        },
    ))
}

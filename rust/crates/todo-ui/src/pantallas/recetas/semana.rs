//! El menú semanal abierto (`_showWeeklyMenuDetail`): qué comidas se van a
//! comprar, por días y por comidas, y la lista que sale de ellas.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, SharedString, Window};
use todo_aplicacion::recetas::{comidas_planificadas, euros, nombre_comida, nombre_dia};
use todo_dominio::recetas::{ArticuloMenu, DiaMenu, EntradaMenu, MenuSemanal, TipoComida};
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::dialogo::{self, Accion, Hueco};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::superficie::{borde_de_color, divisor};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::ficha::titulo_seccion;
use super::planificador::{icono_comida, Planificador};
use super::{imagen, PRIORIDAD};
use crate::datos::Datos;
use crate::editores::Cerrar;

const ANCHO: f32 = 1180.0;
const ALTO: f32 = 860.0;

pub enum EventoSemana {
    Cerrar,
    /// Cierra el menú y abre la receta.
    AbrirReceta(String),
    /// Cierra el menú y crea la compra de estas comidas.
    Comprar(String, Vec<String>),
}

pub struct DetalleMenu {
    datos: Entity<Datos>,
    id: String,
    /// Comidas marcadas (al abrir, todas).
    elegidas: Vec<String>,
    planificador: Option<Entity<Planificador>>,
}

impl EventEmitter<EventoSemana> for DetalleMenu {}

impl DetalleMenu {
    /// Al abrirse, todas las comidas van marcadas.
    pub fn new(datos: Entity<Datos>, id: String, cx: &App) -> Self {
        let elegidas = datos.read(cx).espacio.menu_semanal(&id).map(|m| m.entradas().into_iter().map(|e| e.id).collect()).unwrap_or_default();
        Self { datos, id, elegidas, planificador: None }
    }

    /// Marca todas (o, si ya lo estaban, desmarca todas) las comidas dadas.
    fn alternar(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if !ids.is_empty() && ids.iter().all(|id| self.elegidas.contains(id)) {
            self.elegidas.retain(|id| !ids.contains(id));
        } else {
            for id in ids {
                if !self.elegidas.contains(&id) {
                    self.elegidas.push(id);
                }
            }
        }
        cx.notify();
    }

    fn abrir_planificador(&mut self, cx: &mut Context<Self>) {
        let (datos, id) = (self.datos.clone(), self.id.clone());
        let planificador = cx.new(|_| Planificador::new(datos, id));
        cx.subscribe(&planificador, |d, _, _: &Cerrar, cx| {
            d.planificador = None;
            let menu = d.datos.read(cx).espacio.menu_semanal(&d.id).cloned();
            d.elegidas = menu.map(|m| m.entradas().into_iter().map(|e| e.id).collect()).unwrap_or_default();
            cx.notify();
        })
        .detach();
        self.planificador = Some(planificador);
        cx.notify();
    }
}

/// Lo que se calcula al dibujar.
struct Vista {
    menu: MenuSemanal,
    entradas: Vec<EntradaMenu>,
    completa: bool,
    articulos: Vec<ArticuloMenu>,
    de_la_lista: bool,
}

impl Render for DetalleMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let menu = self.datos.read(cx).espacio.menu_semanal(&self.id).cloned();
        let Some(menu) = menu else {
            cx.emit(EventoSemana::Cerrar);
            return div();
        };
        let entradas = self.datos.read(cx).espacio.entradas_disponibles(&menu);
        self.elegidas.retain(|id| entradas.iter().any(|e| &e.id == id));
        let (articulos, de_la_lista) = self.datos.read(cx).espacio.articulos_de_seleccion(&menu, &self.elegidas);
        let completa = !entradas.is_empty() && self.elegidas.len() == entradas.len();
        let v = Vista { menu, entradas, completa, articulos, de_la_lista };
        let portada = div()
            .relative()
            .flex_grow(4.0)
            .flex_shrink(1.0)
            .flex_basis(px(0.0))
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .child(imagen::cubierta(&v.menu.imagen, &tema))
            .child(div().absolute().top(px(14.0)).left(px(14.0)).child(imagen::insignia("Menú semanal")));
        let contenido = div().size_full().flex().child(portada).child(panel(self, &v, &tema, cx));
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoSemana::Cerrar));
        });
        div()
            .child(dialogo::libre("detalle-menu", Hueco::from((ANCHO, ALTO)), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(self.planificador.clone())
    }
}

fn panel(d: &DetalleMenu, v: &Vista, tema: &Tema, cx: &Context<DetalleMenu>) -> Div {
    let cerrar = boton::de_icono("cerrar-detalle-menu", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoSemana::Cerrar)));
    let arriba = div().flex().items_center().child(div().flex_1().child(Texto::cuerpo("Planificación semanal", tema.texto_suave))).child(cerrar);
    let cuerpo = div().id("cuerpo-detalle-menu").flex_1().min_h_0().overflow_y_scroll().child(cuerpo(d, v, tema, cx));
    div()
        .flex_grow(6.0)
        .flex_shrink(1.0)
        .flex_basis(px(0.0))
        .min_w_0()
        .h_full()
        .bg(tema.panel)
        .pt(px(20.0))
        .px(px(24.0))
        .pb(px(18.0))
        .flex()
        .flex_col()
        .child(arriba)
        .child(Texto::titular_pequeno(v.menu.titulo.clone(), tema.texto_fuerte))
        .child(div().h(px(10.0)).flex_none())
        .child(chips(v, tema))
        .child(div().h(px(14.0)).flex_none())
        .child(cuerpo)
        .child(divisor(tema))
        .child(div().h(px(14.0)).flex_none())
        .child(div().flex().child(comprar(d, v, tema, cx)))
}

fn chips(v: &Vista, tema: &Tema) -> Div {
    let personas = format!("{} {}", v.menu.personas, if v.menu.personas == 1 { "persona" } else { "personas" });
    let precio = (v.menu.centimos > 0).then(|| chip::suave(format!("Semana completa: {}", euros(v.menu.centimos)), Some(i::EURO_ROUNDED), None, tema));
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .child(chip::suave(comidas_planificadas(v.entradas.len()), Some(i::RESTAURANT_MENU_ROUNDED), None, tema))
        .child(chip::suave(personas, Some(i::PEOPLE_ALT_OUTLINED), None, tema))
        .children(precio)
}

fn cuerpo(d: &DetalleMenu, v: &Vista, tema: &Tema, cx: &Context<DetalleMenu>) -> Div {
    let mut c = div().flex().flex_col();
    if !v.menu.descripcion.is_empty() {
        c = c.child(Texto::cuerpo(v.menu.descripcion.clone(), tema.texto_fuerte).alto(1.45)).child(div().h(px(18.0)));
    }
    let editar = boton::contorno_icono_tinta("editar-semana", i::EDIT_CALENDAR_ROUNDED, "Editar semana", tema)
        .on_click(cx.listener(|d, _, _, cx| d.abrir_planificador(cx)));
    let elige = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(titulo_seccion(i::CALENDAR_VIEW_WEEK_ROUNDED, "Elige qué vas a comprar", None, tema)))
        .child(editar);
    c.child(elige)
        .child(div().h(px(10.0)))
        .child(filtros_dias(d, v, tema, cx))
        .child(div().h(px(8.0)))
        .child(filtros_comidas(d, v, tema, cx))
        .child(div().h(px(10.0)))
        .children(DiaMenu::TODOS.iter().filter_map(|&dia| dia_con_comidas(d, v, dia, tema, cx)))
        .child(div().h(px(18.0)))
        .child(lista_compra(v, tema))
}

/// «Toda la semana» y un chip por cada día con comidas.
fn filtros_dias(d: &DetalleMenu, v: &Vista, tema: &Tema, cx: &Context<DetalleMenu>) -> Div {
    let todas: Vec<String> = v.entradas.iter().map(|e| e.id.clone()).collect();
    let semana =
        chip::filtro("filtro-semana", "Toda la semana", None, v.completa, tema).on_click(cx.listener(move |d, _, _, cx| d.alternar(todas.clone(), cx)));
    let dias = DiaMenu::TODOS.iter().filter_map(|&dia| {
        let ids: Vec<String> = v.entradas.iter().filter(|e| e.dia == dia).map(|e| e.id.clone()).collect();
        if ids.is_empty() {
            return None;
        }
        let marcado = ids.iter().all(|id| d.elegidas.contains(id));
        Some(
            chip::filtro(SharedString::from(format!("filtro-{}", dia.texto())), nombre_dia(dia), None, marcado, tema)
                .on_click(cx.listener(move |d, _, _, cx| d.alternar(ids.clone(), cx))),
        )
    });
    div().flex().flex_wrap().gap(px(7.0)).child(semana).children(dias)
}

/// Un chip con icono por cada comida que aparece.
fn filtros_comidas(d: &DetalleMenu, v: &Vista, tema: &Tema, cx: &Context<DetalleMenu>) -> Div {
    let comidas = TipoComida::TODOS.iter().filter_map(|&comida| {
        let ids: Vec<String> = v.entradas.iter().filter(|e| e.comida == comida).map(|e| e.id.clone()).collect();
        if ids.is_empty() {
            return None;
        }
        let marcado = ids.iter().all(|id| d.elegidas.contains(id));
        let id = SharedString::from(format!("filtro-{}", comida.texto()));
        Some(
            chip::filtro(id, nombre_comida(comida), Some(icono_comida(comida)), marcado, tema)
                .on_click(cx.listener(move |d, _, _, cx| d.alternar(ids.clone(), cx))),
        )
    });
    div().flex().flex_wrap().gap(px(7.0)).children(comidas)
}

/// El día y una tarjeta con casilla por cada comida.
fn dia_con_comidas(d: &DetalleMenu, v: &Vista, dia: DiaMenu, tema: &Tema, cx: &Context<DetalleMenu>) -> Option<Div> {
    let del_dia: Vec<&EntradaMenu> = v.entradas.iter().filter(|e| e.dia == dia).collect();
    if del_dia.is_empty() {
        return None;
    }
    let espacio = &d.datos.read(cx).espacio;
    let tarjetas = del_dia.into_iter().map(|e| {
        let titulo = espacio.receta(&e.receta).map_or_else(|| "Receta no disponible".to_owned(), |r| r.titulo.clone());
        let id = e.id.clone();
        let marca = casilla(SharedString::from(format!("comida-{}", e.id)), d.elegidas.contains(&e.id), None, tema)
            .on_click(cx.listener(move |d, _, _, cx| d.alternar(vec![id.clone()], cx)));
        let receta = e.receta.clone();
        let abrir = boton::de_icono(SharedString::from(format!("abrir-comida-{}", e.id)), i::OPEN_IN_NEW_ROUNDED, tema.m3_variante)
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(EventoSemana::AbrirReceta(receta.clone()))));
        let fila = Fila::new(titulo).subtitulo(nombre_comida(e.comida)).inicio(marca).fin(abrir).dibujar(tema);
        div().pb(px(6.0)).child(div().relative().bg(tema.panel).rounded(px(18.0)).child(fila).child(borde_de_color(tema.borde_panel, 18.0)))
    });
    let nombre = div().pt(px(8.0)).pb(px(4.0)).child(Texto::new(nombre_dia(dia), tema.texto_fuerte).peso(800));
    Some(div().flex().flex_col().child(nombre).children(tarjetas))
}

/// La lista consolidada del menú o la calculada, por grupos.
fn lista_compra(v: &Vista, tema: &Tema) -> Div {
    let (titulo, nota) = if v.de_la_lista {
        ("Compra consolidada del menú original", "Se usa la lista consolidada del menú, con sus precios orientativos.")
    } else {
        ("Compra calculada para la selección", "Se combinan los ingredientes de las recetas marcadas y se normalizan los condimentos.")
    };
    let mut c = div()
        .flex()
        .flex_col()
        .child(titulo_seccion(i::SHOPPING_BASKET_OUTLINED, titulo, Some(v.articulos.len()), tema))
        .child(div().h(px(5.0)))
        .child(Texto::new(nota, tema.texto_suave).tam(12.0))
        .child(div().h(px(8.0)));
    if v.articulos.is_empty() {
        c = c.child(Texto::cuerpo("Marca al menos una comida.", tema.texto_suave));
    }
    for (grupo, articulos) in agrupar(&v.articulos) {
        c = c.child(div().pt(px(8.0)).pb(px(6.0)).child(Texto::new(grupo, tema.texto_fuerte).peso(800)));
        c = c.children(articulos.into_iter().map(|a| articulo(a, tema)));
    }
    if !v.menu.fuente.is_empty() {
        let url = v.menu.fuente.clone();
        c =
            c.child(div().flex().child(
                boton::texto_con_icono("menu-original", i::OPEN_IN_NEW_ROUNDED, "Abrir menú original", tema).on_click(move |_, _, cx| cx.open_url(&url)),
            ));
    }
    c
}

/// Grupos en el orden en que aparecen («Otros» si no tiene).
fn agrupar(articulos: &[ArticuloMenu]) -> Vec<(String, Vec<&ArticuloMenu>)> {
    let mut grupos: Vec<(String, Vec<&ArticuloMenu>)> = Vec::new();
    for a in articulos {
        let nombre = if a.grupo.trim().is_empty() { "Otros".to_owned() } else { a.grupo.trim().to_owned() };
        match grupos.iter_mut().find(|(g, _)| *g == nombre) {
            Some((_, lista)) => lista.push(a),
            None => grupos.push((nombre, vec![a])),
        }
    }
    grupos
}

fn articulo(a: &ArticuloMenu, tema: &Tema) -> Div {
    let precio = (a.centimos > 0).then(|| Texto::cuerpo(euros(a.centimos), tema.texto_suave));
    div()
        .pb(px(7.0))
        .flex()
        .items_center()
        .child(Icono::new(i::CIRCLE, tema.m3_icono).tam(6.0))
        .child(div().w(px(9.0)))
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(a.nombre.clone(), tema.texto_fuerte)))
        .children(precio)
}

/// «Comprar semana completa» o «Comprar selección (n)».
fn comprar(d: &DetalleMenu, v: &Vista, tema: &Tema, cx: &Context<DetalleMenu>) -> AnyElement {
    let texto = if v.completa { "Comprar semana completa".to_owned() } else { format!("Comprar selección ({})", d.elegidas.len()) };
    let boton = boton::relleno_con_icono("comprar-menu", i::SHOPPING_CART_ROUNDED, texto, tema);
    if d.elegidas.is_empty() || v.articulos.is_empty() {
        return boton.opacity(0.38).into_any_element();
    }
    boton
        .on_click(cx.listener(|d, _, _, cx| {
            let (id, elegidas) = (d.id.clone(), d.elegidas.clone());
            cx.emit(EventoSemana::Comprar(id, elegidas));
        }))
        .into_any_element()
}

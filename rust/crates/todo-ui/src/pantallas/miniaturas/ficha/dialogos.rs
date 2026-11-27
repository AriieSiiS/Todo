//! «Añadir pintura» (`_MiniPaintDialog`) y «Añadir paso» o «Editar paso»
//! (`_MiniStepDialog`).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Entity, EventEmitter, SharedString, Window};
use todo_dominio::miniaturas::PasoPintura;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::dialogo::{Accion, Dialogo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, marco, Tema};

use crate::editores::Cerrar;
use crate::pantallas::miniaturas::comun::TIPOS_PINTURA;
use crate::pantallas::miniaturas::dialogos::tinta_relleno;

const PRIORIDAD: usize = 20;

fn campo<V: 'static>(texto: &str, etiqueta: &'static str, window: &mut Window, cx: &mut Context<V>) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let campo = cx.new(|cx| Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta));
    cx.subscribe(&campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    campo
}

/// Cierre de un diálogo que emite [`Cerrar`].
fn al_cerrar<V: EventEmitter<Cerrar>>(cx: &Context<V>) -> Accion {
    let yo = cx.weak_entity();
    Rc::new(move |_, cx: &mut App| {
        let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
    })
}

pub struct NuevaPintura {
    pub nombre: String,
    pub tipo: String,
}

pub struct DialogoPintura {
    nombre: Entity<Campo>,
    tipo: usize,
    medida: Medida,
    menu: bool,
}

impl EventEmitter<Cerrar> for DialogoPintura {}
impl EventEmitter<NuevaPintura> for DialogoPintura {}

impl DialogoPintura {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let nombre = campo("", "Pintura", window, cx);
        nombre.update(cx, |c, cx| c.enfocar(window, cx));
        let tipo = TIPOS_PINTURA.iter().position(|t| *t == "Capa").unwrap_or(0);
        Self { nombre, tipo, medida: Medida::default(), menu: false }
    }

    fn anadir(&mut self, cx: &mut Context<Self>) {
        let nombre = self.nombre.read(cx).texto().trim().to_owned();
        if !nombre.is_empty() {
            cx.emit(NuevaPintura { nombre, tipo: TIPOS_PINTURA[self.tipo].to_owned() });
        }
    }
}

impl Render for DialogoPintura {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let tipo = desplegable::campo("tipo-pintura", &Opcion::texto(TIPOS_PINTURA[self.tipo]), None, &self.medida, &tema)
            .child(marco::etiqueta_flotante("Tipo", tema.m3_variante, tema.panel, 17.0))
            .on_click(cx.listener(|d, _, _, cx| {
                d.menu = true;
                cx.notify();
            }));
        let contenido =
            div().w(px(420.0)).flex().flex_col().child(marco::con_etiqueta(&tema, &self.nombre, None, window, cx)).child(div().h(px(12.0))).child(tipo);
        let cerrar = al_cerrar(cx);
        let no = cerrar.clone();
        let cancelar = boton::texto("cancelar-pintura", "Cancelar", &tema).on_click(move |_, w, cx| no(w, cx));
        let anadir =
            boton::relleno_de_color("anadir-pintura-ok", "Añadir", tema.acento, tinta_relleno(&tema)).on_click(cx.listener(|d, _, _, cx| d.anadir(cx)));
        let dialogo =
            Dialogo::new("Añadir pintura", contenido, move |w, cx| cerrar(w, cx)).sin_ancho_maximo().accion(cancelar).accion(anadir).prioridad(PRIORIDAD);
        let menu = self.menu.then(|| {
            let (yo, yo2) = (cx.weak_entity(), cx.weak_entity());
            let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
                let _ = yo.update(cx, |d, cx| {
                    d.tipo = n;
                    d.menu = false;
                    cx.notify();
                });
            });
            let cerrar = Rc::new(move |_: &mut Window, cx: &mut App| {
                let _ = yo2.update(cx, |d, cx| {
                    d.menu = false;
                    cx.notify();
                });
            });
            let opciones = TIPOS_PINTURA.iter().map(|t| Opcion::texto(*t)).collect();
            desplegable::Menu::new(opciones, self.tipo, self.medida.limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2)
        });
        div().child(dialogo).children(menu)
    }
}

pub struct PasoGuardado(pub PasoPintura);

pub struct DialogoPaso {
    inicial: Option<PasoPintura>,
    titulo: Entity<Campo>,
    descripcion: Entity<Campo>,
    /// Pinturas de la caja más las que ya tenía el paso.
    disponibles: Vec<String>,
    elegidas: Vec<String>,
}

impl EventEmitter<Cerrar> for DialogoPaso {}
impl EventEmitter<PasoGuardado> for DialogoPaso {}

impl DialogoPaso {
    pub fn new(inicial: Option<PasoPintura>, pinturas: Vec<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let inicial_titulo = inicial.as_ref().map_or("", |p| p.titulo.as_str()).to_owned();
        let titulo = cx.new(|cx| Campo::new(inicial_titulo, Estilo::campo(&tema), window, cx).etiqueta("Paso").pista("Por ejemplo, «Armadura: capa base»"));
        cx.subscribe(&titulo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        let texto = inicial.as_ref().map_or("", |p| p.descripcion.as_str()).to_owned();
        let descripcion = cx.new(|cx| Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta("Cómo hacerlo").lineas(3, Some(8)));
        cx.subscribe(&descripcion, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        titulo.update(cx, |c, cx| c.enfocar(window, cx));
        let elegidas: Vec<String> = inicial.as_ref().map(|p| p.pinturas.clone()).unwrap_or_default();
        let mut disponibles = pinturas;
        for p in &elegidas {
            if !disponibles.contains(p) {
                disponibles.push(p.clone());
            }
        }
        Self { inicial, titulo, descripcion, disponibles, elegidas }
    }

    fn alternar(&mut self, pintura: &str, cx: &mut Context<Self>) {
        match self.elegidas.iter().position(|p| p == pintura) {
            Some(n) => {
                self.elegidas.remove(n);
            }
            None => self.elegidas.push(pintura.to_owned()),
        }
        cx.notify();
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        let titulo = self.titulo.read(cx).texto().trim().to_owned();
        if titulo.is_empty() {
            return;
        }
        let mut paso = self.inicial.clone().unwrap_or_default();
        paso.titulo = titulo;
        paso.descripcion = self.descripcion.read(cx).texto().trim().to_owned();
        // En el orden de las disponibles.
        paso.pinturas = self.disponibles.iter().filter(|p| self.elegidas.contains(p)).cloned().collect();
        cx.emit(PasoGuardado(paso));
    }
}

impl Render for DialogoPaso {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let mut contenido = div()
            .id("dialogo-paso")
            .w(px(560.0))
            .max_h(px(f32::from(window.viewport_size().height) - 260.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(marco::con_etiqueta(&tema, &self.titulo, None, window, cx));
        if !self.disponibles.is_empty() {
            let chips = self.disponibles.iter().enumerate().map(|(n, p)| {
                let pintura = p.clone();
                chip::filtro(SharedString::from(format!("pintura-paso-{n}")), p.clone(), None, self.elegidas.contains(p), &tema)
                    .on_click(cx.listener(move |d, _, _, cx| d.alternar(&pintura, cx)))
            });
            contenido = contenido
                .child(div().h(px(14.0)))
                .child(Texto::new("Pinturas de este paso", tema.texto_fuerte))
                .child(div().h(px(8.0)))
                .child(div().flex().flex_wrap().gap(px(6.0)).children(chips));
        }
        contenido = contenido.child(div().h(px(14.0))).child(marco::con_etiqueta(&tema, &self.descripcion, None, window, cx));
        let cerrar = al_cerrar(cx);
        let no = cerrar.clone();
        let cancelar = boton::texto("cancelar-paso", "Cancelar", &tema).on_click(move |_, w, cx| no(w, cx));
        let guardar = boton::relleno_de_color("guardar-paso", "Guardar", tema.acento, tinta_relleno(&tema)).on_click(cx.listener(|d, _, _, cx| d.guardar(cx)));
        let titulo = if self.inicial.is_none() { "Añadir paso" } else { "Editar paso" };
        Dialogo::new(titulo, contenido, move |w, cx| cerrar(w, cx)).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(PRIORIDAD)
    }
}

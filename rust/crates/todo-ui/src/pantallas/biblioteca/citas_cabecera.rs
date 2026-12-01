//! «Citas de tus libros» de la cabecera (`LibraryQuotesDialog`): todas las
//! citas, buscables por cita, libro o autor, con editar, borrar y copiar.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Div, Entity, ScrollHandle, Window};
use todo_aplicacion::biblioteca::citas::{self, Cita};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, fuentes, iconos as i, marco, Tema};

use super::ficha_citas::{self, EstadoCitas};
use super::ficha_ui::superficie;
use super::PantallaBiblioteca;

const PRIORIDAD: usize = 8;

/// El diálogo abierto: su búsqueda, su scroll y las citas que se tocan.
pub struct CitasCabecera {
    busqueda: Entity<Campo>,
    desplazamiento: ScrollHandle,
    pub estado: EstadoCitas,
}

impl PantallaBiblioteca {
    pub(super) fn abrir_citas(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let busqueda = cx.new(|cx| Campo::new("", estilo, window, cx).pista("Buscar citas, libros o autores"));
        cx.subscribe(&busqueda, |p, _, _: &EventoCampo, cx| {
            if let Some(c) = &p.citas_cabecera {
                c.desplazamiento.set_offset(gpui_kit::point(px(0.0), px(0.0)));
            }
            cx.notify();
        })
        .detach();
        self.citas_cabecera = Some(CitasCabecera { busqueda, desplazamiento: ScrollHandle::new(), estado: EstadoCitas::default() });
        cx.notify();
    }

    fn cerrar_citas(&mut self, cx: &mut Context<Self>) {
        self.citas_cabecera = None;
        cx.notify();
    }
}

/// Las tarjetas que coinciden con la búsqueda, o el aviso de que no hay.
fn lista(p: &PantallaBiblioteca, c: &CitasCabecera, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let obras = &p.datos.read(cx).espacio.estado.biblioteca;
    let todas = citas::de_todos(obras);
    let consulta = c.busqueda.read(cx).texto().to_owned();
    let encontradas: Vec<&(&ElementoBiblioteca, Cita)> = todas.iter().filter(|(e, cita)| citas::coincide(e, cita, &consulta)).collect();
    if encontradas.is_empty() {
        let texto = if todas.is_empty() { "Todavía no hay citas en tus libros" } else { "No hay citas que coincidan" };
        return div().size_full().flex().items_center().justify_center().child(cuerpo_grande(texto, tema.m3_variante).centrado()).into_any_element();
    }
    let tarjetas = encontradas.iter().map(|(e, cita)| tarjeta(e, cita, tema, cx));
    div()
        .id("lista-citas")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&c.desplazamiento)
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .children(tarjetas)
        .into_any_element()
}

/// El diálogo y, encima, los de editar, borrar o leer una cita.
pub fn capas(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(c) = &p.citas_cabecera else { return Vec::new() };
    let tema = Tema::actual(cx);
    let lista = lista(p, c, &tema, cx);
    let enfocado = c.busqueda.read(cx).enfocado(window);
    let contenido = div()
        .size_full()
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(cabecera(&tema, cx))
        .child(div().h(px(16.0)))
        .child(marco::campo(&tema, enfocado, Some(i::SEARCH_ROUNDED), c.busqueda.clone(), None))
        .child(div().h(px(16.0)))
        .child(div().flex_1().min_h_0().child(lista));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_citas(cx));
    });
    let ventana = window.viewport_size();
    let hueco = (920f32.min(f32::from(ventana.width) - 48.0), 800f32.min(f32::from(ventana.height) - 48.0));
    let mut capas = vec![dialogo::libre("citas-biblioteca", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx)];
    capas.extend(ficha_citas::capas(&c.estado, window, cx));
    capas
}

/// `bodyLarge`: 16 con altura 1,5.
fn cuerpo_grande(texto: impl Into<gpui_kit::SharedString>, color: gpui_kit::Rgba) -> Texto {
    Texto::new(texto, color).familia(fuentes::SANS).tam(16.0).alto(1.5).espaciado(0.5)
}

fn cabecera(tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let cerrar = boton::de_icono("cerrar-citas", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_citas(cx)));
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::FORMAT_QUOTE_ROUNDED, tema.m3_primario).tam(24.0))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::titulo_grande("Citas de tus libros", tema.m3_sobre_menu).peso(700)))
        .child(cerrar)
}

/// `_LibraryQuoteCard`.
fn tarjeta(e: &ElementoBiblioteca, c: &Cita, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let autor = e.ficha.author.as_deref().map(str::trim).filter(|a| !a.is_empty()).map(|a| Texto::pequeno(a.to_owned(), tema.m3_variante));
    let titulo = Texto::new(e.titulo.clone(), tema.m3_primario).familia(fuentes::SANS).tam(14.0).peso(700).alto(20.0 / 14.0).espaciado(0.1);
    let arriba = div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().flex().flex_col().child(titulo).children(autor))
        .child(ficha_citas::acciones(&e.id, c, tema, cx));
    let nota = (!c.nota.is_empty()).then(|| div().pt(px(12.0)).child(Texto::cuerpo(format!("Nota: {}", c.nota), tema.m3_sobre_menu).cursiva()));
    let mut sitio: Vec<String> = Vec::new();
    if !c.pagina.is_empty() {
        sitio.push(format!("{} {}", c.etiqueta_pagina, c.pagina));
    }
    if !c.capitulo.is_empty() {
        sitio.push(c.capitulo.clone());
    }
    let sitio = (!sitio.is_empty()).then(|| div().pt(px(12.0)).child(Texto::pequeno(sitio.join(" · "), tema.m3_variante)));
    div()
        .relative()
        .flex_none()
        .w_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .rounded(px(10.0))
        .bg(superficie(tema))
        .child(borde_de_color(con_alfa(tema.m3_divisor, 0.55), 10.0))
        .child(arriba)
        .child(div().h(px(12.0)))
        .child(cuerpo_grande(c.texto.clone(), tema.m3_sobre_menu))
        .children(nota)
        .children(sitio)
}

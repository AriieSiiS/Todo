//! «Ver los N…» de la vista por columnas (`_LibraryTypeListDialog`): la
//! lista entera de un tipo en un diálogo de hasta 760 × 720.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Window};
use todo_aplicacion::biblioteca::orden::{self, Orden};
use todo_aplicacion::biblioteca::{progreso, textos};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::chip::insignia;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, iconos as i, Tema};

use super::{columnas, comun, PantallaBiblioteca};

const PRIORIDAD: usize = 8;
/// Cabecera (20 + 40 + 16) y su divisor.
const ALTO_CABECERA: f32 = 77.0;
/// Una fila: 12 + miniatura de 52 + 12, y el divisor.
const ALTO_FILA: f32 = 77.0;

impl PantallaBiblioteca {
    pub(super) fn ver_lista_tipo(&mut self, tipo: Option<TipoBiblioteca>, cx: &mut Context<Self>) {
        self.lista_tipo = tipo;
        cx.notify();
    }
}

pub fn dialogo(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    let tipo = p.lista_tipo?;
    let tema = Tema::actual(cx);
    let f = p.filtros(cx);
    let espacio = &p.datos.read(cx).espacio;
    let logros = |id: &str| p.porcentaje_logros(id);
    let obras: Vec<&ElementoBiblioteca> = espacio.biblioteca_visible(&f, &logros).into_iter().filter(|e| e.tipo == tipo).collect();
    // La ficha recorre las obras en el orden de la columna.
    let ids: Rc<[String]> = obras.iter().map(|e| e.id.clone()).collect();
    let orden = if f.estado == Some(EstadoBiblioteca::Completado) { Orden::Recientes } else { Orden::TituloAsc };
    let mut ordenadas = obras.clone();
    ordenadas.sort_by(|a, b| orden::comparar(a, b, orden, &logros));
    let filas: Vec<AnyElement> = ordenadas
        .iter()
        .map(|e| columnas::fila_elemento(e, (progreso::chapas(e, &espacio.estado.biblioteca), ids.clone()), &tema, cx).into_any_element())
        .collect();
    let ventana = window.viewport_size();
    let ancho = 760f32.min(f32::from(ventana.width) - 88.0);
    let lista = if filas.is_empty() { 30.0 * 2.0 + 22.5 } else { 16.0 + ALTO_FILA * filas.len() as f32 - 1.0 };
    let alto = (ALTO_CABECERA + lista).min(720.0).min(f32::from(ventana.height) - 72.0);
    let contenido =
        div().size_full().flex().flex_col().child(cabecera(tipo, filas.len(), f.estado, &tema, cx)).child(divisor(&tema)).child(cuerpo(filas, f.estado, &tema));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.ver_lista_tipo(None, cx));
    });
    Some(dialogo::libre("lista-tipo-biblioteca", (ancho, alto, 18.0), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
}

fn cabecera(tipo: TipoBiblioteca, cuenta: usize, estado: Option<EstadoBiblioteca>, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let color = comun::color(tipo);
    let cerrar = boton::de_icono("cerrar-lista-tipo", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.ver_lista_tipo(None, cx)));
    div()
        .pl(px(24.0))
        .pr(px(18.0))
        .pt(px(20.0))
        .pb(px(16.0))
        .flex()
        .items_center()
        .child(Icono::new(comun::icono(tipo), color).tam(24.0))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(textos::tipo_plural(tipo), tema.texto_fuerte).tam(22.0).peso(800).una_linea()))
        .child(insignia(format!("{cuenta} {}", textos::estado_cuenta(estado, cuenta)), con_alfa(color, 0.12), color, tema))
        .child(div().w(px(8.0)).flex_none())
        .child(cerrar)
}

fn cuerpo(filas: Vec<AnyElement>, estado: Option<EstadoBiblioteca>, tema: &Tema) -> impl IntoElement {
    if filas.is_empty() {
        return div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .p(px(30.0))
            .child(Texto::cuerpo(textos::vacio(estado), tema.texto_suave))
            .into_any_element();
    }
    let mut lista = div().id("filas-lista-tipo").flex_1().min_h_0().overflow_y_scroll().py(px(8.0)).flex().flex_col();
    for (n, fila) in filas.into_iter().enumerate() {
        if n > 0 {
            lista = lista.child(divisor(tema));
        }
        lista = lista.child(fila);
    }
    lista.into_any_element()
}

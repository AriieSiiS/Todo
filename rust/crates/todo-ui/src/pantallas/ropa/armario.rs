//! Pestaña Armario: búsqueda, píldoras y la rejilla de prendas.

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Entity, Stateful, Window};
use todo_aplicacion::ropa::categorias_de;
use todo_dominio::ropa::Prenda;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, marco, pastilla, Tema};

use super::rejilla::{boton_tonal, rejilla, ConPrendas};
use super::PantallaRopa;
use crate::datos::Datos;

pub(super) fn vista(p: &mut PantallaRopa, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaRopa>) -> AnyElement {
    let vacia = p.datos.read(cx).espacio.prendas_armario(&p.filtro).is_empty();
    let cuerpo = if vacia { vacio(p, tema, cx).into_any_element() } else { rejilla(p, "rejilla-ropa", &p.rejilla.clone(), window, cx).into_any_element() };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_none().child(marco::con_etiqueta(tema, &p.busqueda, Some(i::SEARCH_ROUNDED), window, cx)))
        .child(div().h(px(10.0)).flex_none())
        .child(pildoras(p, tema, cx))
        .child(div().h(px(10.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

/// «Todo», «Favoritos» y una por categoría, con su número.
fn pildoras(p: &PantallaRopa, tema: &Tema, cx: &Context<PantallaRopa>) -> Stateful<Div> {
    let espacio = &p.datos.read(cx).espacio;
    let categorias = categorias_de(espacio.prendas_activas());
    let todas = p.filtro.todas(&categorias);
    let total = espacio.prendas_activas().count();
    let favoritas = espacio.prendas_activas().filter(|x| x.favorita).count();
    let lista = categorias.clone();
    let todo = pastilla::filtro("ropa-todo", format!("Todo ({total})"), None, todas && !p.filtro.favoritas, tema).on_click(cx.listener(move |p, _, _, cx| {
        p.filtro.pulsar_todo(&lista);
        cx.notify();
    }));
    let favoritos = pastilla::filtro("ropa-favoritos", format!("Favoritos ({favoritas})"), Some(i::FAVORITE_ROUNDED), p.filtro.favoritas, tema).on_click(
        cx.listener(|p, _, _, cx| {
            p.filtro.favoritas = true;
            cx.notify();
        }),
    );
    let mut fila = div().id("filtros-ropa").h(px(40.0)).flex_none().flex().items_center().gap(px(7.0)).overflow_x_scroll().child(todo).child(favoritos);
    for categoria in categorias {
        let n = espacio.prendas_activas().filter(|x| x.categoria == categoria).count();
        let elegida = !p.filtro.excluidas.contains(&categoria) && !p.filtro.favoritas;
        let id = format!("ropa-cat-{categoria}");
        let pildora = pastilla::filtro(id, format!("{categoria} ({n})"), None, elegida, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.filtro.pulsar_categoria(&categoria);
            cx.notify();
        }));
        fila = fila.child(pildora);
    }
    fila
}

/// `_WardrobeEmpty` con el texto según haya filtros o no.
fn vacio(p: &PantallaRopa, tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let espacio = &p.datos.read(cx).espacio;
    let categorias = categorias_de(espacio.prendas_activas());
    let sin_filtros = p.filtro.consulta.trim().is_empty() && p.filtro.todas(&categorias) && !p.filtro.favoritas;
    if sin_filtros {
        aviso_vacio(i::CHECKROOM_OUTLINED, "Tu armario está vacío", "Añade una prenda o importa un lote preparado por Codex.", tema)
    } else {
        aviso_vacio(i::SEARCH_OFF_ROUNDED, "No hay prendas con estos filtros", "Prueba otra categoría o cambia la búsqueda.", tema)
    }
}

pub(super) fn aviso_vacio(icono: char, titulo: &'static str, texto: &'static str, tema: &Tema) -> Div {
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(icono, tema.texto_suave).tam(54.0))
        .child(div().h(px(12.0)))
        .child(Texto::titulo_grande(titulo, tema.m3_sobre_menu))
        .child(div().h(px(6.0)))
        .child(Texto::new(texto, tema.texto_suave).centrado());
    div().size_full().flex().items_center().justify_center().child(columna)
}

impl ConPrendas for PantallaRopa {
    fn datos(&self) -> &Entity<Datos> {
        &self.datos
    }

    fn visibles(&self, cx: &App) -> Vec<String> {
        self.datos.read(cx).espacio.prendas_armario(&self.filtro).into_iter().map(|p| p.id.clone()).collect()
    }

    fn medida(&self) -> &Medida {
        &self.ancho
    }

    /// El corazón de favorita.
    fn accion(&self, prenda: &Prenda, tema: &Tema, cx: &Context<Self>) -> AnyElement {
        let icono = if prenda.favorita { i::FAVORITE_ROUNDED } else { i::FAVORITE_BORDER_ROUNDED };
        let id = prenda.id.clone();
        boton_tonal(format!("favorita-{id}"), icono, tema)
            .on_click(cx.listener(move |p, _, _, cx| {
                cx.stop_propagation();
                let id = id.clone();
                p.cambiar(cx, |e| e.alternar_favorita(&id));
            }))
            .into_any_element()
    }

    fn al_pulsar(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.abrir_detalle(id, window, cx);
    }
}

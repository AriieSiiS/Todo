//! «Nuevo conjunto» (`_showCreateOutfit` con `_WardrobeOutfitSelector`):
//! nombre, búsqueda, píldoras y la rejilla para elegir prendas.

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Entity, EventEmitter, Stateful, UniformListScrollHandle, Window};
use todo_aplicacion::ropa::{categorias_de, FiltroSelector};
use todo_dominio::ropa::Prenda;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, pastilla, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::rejilla::{boton_tonal, rejilla, ConPrendas};

pub struct NuevoConjunto {
    datos: Entity<Datos>,
    nombre: Entity<Campo>,
    busqueda: Entity<Campo>,
    filtro: FiltroSelector,
    elegidas: Vec<String>,
    medida: Medida,
    desplazamiento: UniformListScrollHandle,
}

impl EventEmitter<Cerrar> for NuevoConjunto {}

impl NuevoConjunto {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let nombre = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Nombre"));
        let busqueda =
            cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar prendas para añadir").pista("Pantalón beige, camisa azul…"));
        cx.subscribe(&nombre, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        cx.subscribe(&busqueda, |e, campo, _: &EventoCampo, cx| {
            e.filtro.consulta = campo.read(cx).texto().to_owned();
            cx.notify();
        })
        .detach();
        Self {
            datos,
            nombre,
            busqueda,
            filtro: FiltroSelector::default(),
            elegidas: Vec::new(),
            medida: Medida::default(),
            desplazamiento: UniformListScrollHandle::new(),
        }
    }

    fn alternar(&mut self, id: &str, cx: &mut Context<Self>) {
        match self.elegidas.iter().position(|e| e == id) {
            Some(n) => {
                self.elegidas.remove(n);
            }
            None => self.elegidas.push(id.to_owned()),
        }
        cx.notify();
    }

    fn crear(&mut self, cx: &mut Context<Self>) {
        if self.elegidas.is_empty() {
            return;
        }
        let (nombre, ids) = (self.nombre.read(cx).texto().to_owned(), self.elegidas.clone());
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| drop(e.crear_conjunto(&nombre, &ids))));
        cx.emit(Cerrar);
    }

    fn filtrar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut FiltroSelector)) {
        cambio(&mut self.filtro);
        cx.notify();
    }
}

impl ConPrendas for NuevoConjunto {
    fn datos(&self) -> &Entity<Datos> {
        &self.datos
    }

    fn visibles(&self, cx: &App) -> Vec<String> {
        self.datos.read(cx).espacio.prendas_selector(&self.filtro, &self.elegidas).into_iter().map(|p| p.id.clone()).collect()
    }

    fn medida(&self) -> &Medida {
        &self.medida
    }

    fn accion(&self, prenda: &Prenda, tema: &Tema, cx: &Context<Self>) -> AnyElement {
        let icono = if self.elegidas.contains(&prenda.id) { i::CHECK_CIRCLE_ROUNDED } else { i::ADD_CIRCLE_OUTLINE_ROUNDED };
        let id = prenda.id.clone();
        boton_tonal(format!("elegir-{id}"), icono, tema)
            .on_click(cx.listener(move |e, _, _, cx| {
                cx.stop_propagation();
                e.alternar(&id, cx);
            }))
            .into_any_element()
    }

    fn al_pulsar(&mut self, id: &str, _: &mut Window, cx: &mut Context<Self>) {
        self.alternar(id, cx);
    }
}

impl Render for NuevoConjunto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let vacia = self.visibles(cx).is_empty();
        let desplazamiento = self.desplazamiento.clone();
        let cuerpo = if vacia {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(Texto::cuerpo("No hay prendas con estos filtros.", tema.texto_fuerte))
                .into_any_element()
        } else {
            rejilla(self, "rejilla-nuevo-conjunto", &desplazamiento, window, cx).into_any_element()
        };
        let contenido = div()
            .w(px(1040.0))
            .h(px(650.0))
            .flex()
            .flex_col()
            .child(marco::con_etiqueta(&tema, &self.nombre, None, window, cx))
            .child(div().h(px(10.0)).flex_none())
            .child(marco::con_etiqueta(&tema, &self.busqueda, Some(i::SEARCH_ROUNDED), window, cx))
            .child(div().h(px(10.0)).flex_none())
            .child(pildoras(self, &tema, cx))
            .child(div().h(px(10.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        };
        let cancelar = boton::texto("cancelar-conjunto", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
        let crear = boton::relleno_de_color("crear-conjunto", "Crear", tema.acento, tinta)
            .when(self.elegidas.is_empty(), |b| b.opacity(0.38).cursor_default())
            .on_click(cx.listener(|e, _, _, cx| e.crear(cx)));
        Dialogo::new("Nuevo conjunto", contenido, cerrar).sin_ancho_maximo().accion(cancelar).accion(crear)
    }
}

/// «Todas», «En el conjunto (n)», «Favoritos» y las categorías.
fn pildoras(e: &NuevoConjunto, tema: &Tema, cx: &Context<NuevoConjunto>) -> Stateful<gpui_kit::Div> {
    let f = &e.filtro;
    let todas = pastilla::filtro("sel-todas", "Todas", None, f.categoria.is_none() && !f.solo_elegidas && !f.favoritas, tema)
        .on_click(cx.listener(|e, _, _, cx| e.filtrar(cx, |f| *f = FiltroSelector { consulta: f.consulta.clone(), ..Default::default() })));
    let en = pastilla::filtro("sel-en", format!("En el conjunto ({})", e.elegidas.len()), None, f.solo_elegidas, tema).on_click(cx.listener(|e, _, _, cx| {
        e.filtrar(cx, |f| {
            f.solo_elegidas = !f.solo_elegidas;
            f.categoria = None;
            f.favoritas = false;
        })
    }));
    let favoritos = pastilla::filtro("sel-favoritos", "Favoritos", None, f.favoritas, tema).on_click(cx.listener(|e, _, _, cx| {
        e.filtrar(cx, |f| {
            f.favoritas = !f.favoritas;
            f.categoria = None;
            f.solo_elegidas = false;
        })
    }));
    let categorias = categorias_de(e.datos.read(cx).espacio.prendas_activas());
    let mut fila = div()
        .id("pildoras-nuevo-conjunto")
        .h(px(40.0))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(7.0))
        .overflow_x_scroll()
        .child(todas)
        .child(en)
        .child(favoritos);
    for categoria in categorias {
        let elegida = f.categoria.as_deref() == Some(categoria.as_str());
        let valor = categoria.clone();
        fila = fila.child(pastilla::filtro(format!("sel-{categoria}"), categoria, None, elegida, tema).on_click(cx.listener(move |e, _, _, cx| {
            let valor = valor.clone();
            e.filtrar(cx, |f| f.categoria = Some(valor));
        })));
    }
    fila
}

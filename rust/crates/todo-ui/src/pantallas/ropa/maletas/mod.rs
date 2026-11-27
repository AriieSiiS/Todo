//! Pestaña Maletas (`_WardrobePackingTab`).
//!
//! - `mod`: estado, la lista de maletas y los avisos.
//! - `detalle`: una maleta con sus tres grupos, la búsqueda y la rejilla.
//! - `dialogos`: «Nueva maleta», «Duplicar maleta» y «Añadir un conjunto».

mod detalle;
mod dialogos;

use chrono::Datelike;
use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Entity, UniformListScrollHandle, Window};
use todo_aplicacion::Espacio;
use todo_dominio::ropa::Maleta;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::armario::aviso_vacio;
use crate::datos::Datos;
use dialogos::Abierto;

/// Grupo que se ve dentro de una maleta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vista {
    Disponibles,
    EnLaMaleta,
    Descartadas,
}

pub struct Maletas {
    datos: Entity<Datos>,
    elegida: Option<String>,
    vista: Vista,
    categoria: Option<String>,
    busqueda: Entity<Campo>,
    medida: Medida,
    desplazamiento: UniformListScrollHandle,
    abierto: Option<Abierto>,
    aviso: Option<(String, u32)>,
}

impl Maletas {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda =
            cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar ropa").pista("Pantalón beige, zapatillas, camiseta granate…"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self {
            datos,
            elegida: None,
            vista: Vista::Disponibles,
            categoria: None,
            busqueda,
            medida: Medida::default(),
            desplazamiento: UniformListScrollHandle::new(),
            abierto: None,
            aviso: None,
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// Abre una maleta desde el principio (Disponibles, sin filtros).
    fn elegir(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.elegida = id;
        self.vista = Vista::Disponibles;
        self.categoria = None;
        self.busqueda.update(cx, |c, cx| c.poner_texto("", cx));
        cx.notify();
    }

    /// `SnackBar` de 4 segundos.
    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |maletas, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = maletas.update(cx, |m, cx| {
                if m.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    m.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Render for Maletas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let existe = self.elegida.as_ref().is_some_and(|id| self.datos.read(cx).espacio.maleta(id).is_some());
        let cuerpo = if existe { detalle::vista(self, &tema, window, cx) } else { lista(self, &tema, cx) };
        div().size_full().child(cuerpo).children(dialogos::dibujar(self, &tema, window, cx)).children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// «Nueva maleta» y las tarjetas de los viajes.
fn lista(m: &Maletas, tema: &Tema, cx: &Context<Maletas>) -> AnyElement {
    let espacio = &m.datos.read(cx).espacio;
    let nueva =
        boton::relleno_con_icono("nueva-maleta", i::ADD_ROUNDED, "Nueva maleta", tema).on_click(cx.listener(|m, _, window, cx| m.abrir_nueva(window, cx)));
    let cuerpo = if espacio.estado.maletas.is_empty() {
        aviso_vacio(i::LUGGAGE_OUTLINED, "No hay viajes preparados", "Crea una maleta y añade las prendas que quieres llevar.", tema).into_any_element()
    } else {
        let tarjetas = espacio.estado.maletas.iter().map(|maleta| tarjeta(maleta, tema, cx));
        div().id("lista-maletas").size_full().overflow_y_scroll().child(div().flex().flex_col().children(tarjetas)).into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex().justify_end().child(nueva))
        .child(div().h(px(12.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

/// `Card` con el `ListTile` del viaje.
fn tarjeta(maleta: &Maleta, tema: &Tema, cx: &Context<Maletas>) -> impl IntoElement {
    let (inicio, fin) = (maleta.inicio.componentes(), maleta.fin.componentes());
    let subtitulo =
        format!("{}/{} – {}/{} · {} prendas · {} preparadas", inicio.day(), inicio.month(), fin.day(), fin.month(), maleta.prendas.len(), maleta.preparadas());
    let id = maleta.id.clone();
    let duplicar = boton::de_icono(format!("duplicar-{}", maleta.id), i::COPY_OUTLINED, tema.m3_variante).on_click(cx.listener(move |m, _, window, cx| {
        cx.stop_propagation();
        m.abrir_duplicar(&id, window, cx);
    }));
    let fin_fila = div().flex().items_center().child(duplicar).child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.m3_variante));
    let id = maleta.id.clone();
    let velo = tema.velo_raton();
    div()
        .id(format!("maleta-{}", maleta.id))
        .relative()
        .rounded(px(18.0))
        .bg(tema.panel)
        .cursor_pointer()
        .hover(move |s| s.bg(velo))
        .child(Fila::new(maleta.nombre.clone()).subtitulo(subtitulo).inicio(Icono::new(i::LUGGAGE_OUTLINED, tema.m3_variante)).fin(fin_fila).dibujar(tema))
        .child(borde_de_color(tema.borde_panel, 18.0))
        .on_click(cx.listener(move |m, _, _, cx| m.elegir(Some(id.clone()), cx)))
}

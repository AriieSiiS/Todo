//! «Wrapped» desde la cabecera (`abrirCentroWrapped`): un diálogo con un
//! botón por tipo y año que abre el Wrapped a pantalla completa.

use chrono::Datelike;
use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, px, AnyElement, AppContext, Context, Entity, Rgba, Subscription, Window};
use todo_aplicacion::wrapped::textos::fecha_larga;
use todo_aplicacion::wrapped::{anios_con_datos, Tipo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, iconos as i, Tema};

use super::{colecciones, PantallaBiblioteca};
use crate::wrapped::{leer_ajustes, EventoWrapped, PantallaWrapped};

/// Lo abierto: el diálogo o un Wrapped.
pub enum EstadoWrapped {
    Centro,
    Abierto { pantalla: Entity<PantallaWrapped>, _eventos: Subscription },
}

impl PantallaBiblioteca {
    pub(super) fn abrir_centro_wrapped(&mut self, cx: &mut Context<Self>) {
        self.wrapped = Some(EstadoWrapped::Centro);
        cx.notify();
    }

    fn cerrar_wrapped(&mut self, cx: &mut Context<Self>) {
        self.wrapped = None;
        cx.notify();
    }

    fn abrir_wrapped(&mut self, tipo: Tipo, anio: i32, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let pantalla = cx.new(|cx| PantallaWrapped::new((tipo, anio), datos, colecciones::catalogo(), window, cx));
        let sub = cx.subscribe(&pantalla, |p, _, e: &EventoWrapped, cx| match e {
            EventoWrapped::Cerrar => p.cerrar_wrapped(cx),
        });
        self.wrapped = Some(EstadoWrapped::Abierto { pantalla, _eventos: sub });
        cx.notify();
    }
}

pub fn capas(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    match p.wrapped.as_ref()? {
        EstadoWrapped::Abierto { pantalla, .. } => Some(pantalla.clone().into_any_element()),
        EstadoWrapped::Centro => Some(centro(p, window, cx)),
    }
}

fn centro(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let espacio = &p.datos.read(cx).espacio;
    let ahora = espacio.ahora();
    let actual = ahora.year();
    let ajustes = leer_ajustes();
    let mut filas = Vec::new();
    for tipo in [Tipo::General, Tipo::Libros, Tipo::Pantalla, Tipo::Juegos] {
        let mut anios = anios_con_datos(tipo, &espacio.estado.biblioteca);
        if !anios.contains(&actual) {
            anios.insert(0, actual);
        }
        for anio in anios {
            filas.push(fila(tipo, anio, ahora >= ajustes.publicacion(anio), cx));
        }
    }
    let aviso = format!("Tu resumen del año se prepara solo el {} y te aviso en cuanto esté listo.", fecha_larga(ajustes.publicacion(actual).date(), false));
    let alto = (f32::from(window.viewport_size().height) - 260.0).max(200.0);
    let contenido = div()
        .id("centro-wrapped")
        .w(px(460.0))
        .max_h(px(alto))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(dialogo::texto(aviso, &tema))
        .child(div().h(px(14.0)).flex_none())
        .children(filas.into_iter().map(|f| div().pb(px(8.0)).child(f)));
    let cerrar = cx.listener(|p, _: &(), _, cx| p.cerrar_wrapped(cx));
    let boton_cerrar = boton::texto("cerrar-centro-wrapped", "Cerrar", &tema).on_click(cx.listener(|p, _, _, cx| p.cerrar_wrapped(cx)));
    Dialogo::new("Wrapped", contenido, move |w, cx| cerrar(&(), w, cx)).sin_ancho_maximo().accion(boton_cerrar).into_any_element()
}

/// `_FilaWrapped`: degradado del tipo con su icono y un botón de reproducir.
fn fila(tipo: Tipo, anio: i32, publicado: bool, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let (desde, hasta, icono): (u32, u32, char) = match tipo {
        Tipo::Libros => (0xFF7C_3AED, 0xFFDB_2777, i::AUTO_STORIES_ROUNDED),
        Tipo::General => (0xFF0E_A5E9, 0xFF63_66F1, i::COLLECTIONS_BOOKMARK_ROUNDED),
        Tipo::Pantalla => (0xFFF5_9E0B, 0xFFEF_4444, i::MOVIE_ROUNDED),
        Tipo::Juegos => (0xFF10_B981, 0xFF0E_A5E9, i::SPORTS_ESPORTS_ROUNDED),
    };
    let blanco = argb(0xFFFF_FFFF);
    let estado = if publicado { "Listo para ver" } else { "Vista previa, aún en curso" };
    div()
        .id(gpui_kit::SharedString::from(format!("wrapped-{}-{anio}", tipo.clave())))
        .rounded(px(16.0))
        .overflow_hidden()
        .bg(linear_gradient(90.0, linear_color_stop(argb(desde), 0.0), linear_color_stop(argb(hasta), 1.0)))
        .px(px(16.0))
        .py(px(12.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|d| d.opacity(0.92))
        .child(Icono::new(icono, blanco).tam(24.0))
        .child(div().w(px(12.0)).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::new(format!("{} · {anio}", tipo.titulo()), blanco).tam(15.0).peso(800))
                .child(Texto::new(estado, Rgba { a: 0.7, ..blanco }).tam(12.0)),
        )
        .child(Icono::new(i::PLAY_CIRCLE_FILL_ROUNDED, blanco).tam(30.0))
        .on_click(cx.listener(move |p, _, window, cx| p.abrir_wrapped(tipo, anio, window, cx)))
}

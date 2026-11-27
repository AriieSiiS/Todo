//! Barra lateral (`_Sidebar` en `shell_chrome.dart`): logo, menú y modo oscuro.

use std::sync::{Arc, LazyLock};

use gpui_kit::{div, img, prelude::*, px, AnyElement, Context, Div, Entity, Image, ImageFormat, Stateful, Window};
use todo_dominio::enumerados::Seccion;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::tema::{barra, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use crate::componentes::lista_ordenable::{self, ConLista, ListaOrdenable};
use crate::datos::Datos;
use crate::shell::interruptor::Interruptor;

static LOGO: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../../../todo-ui-kit/assets/todo_logo.png").to_vec()))
});

/// Icono y texto de cada sección (`_sidebarDestinationFor`).
pub fn destino(seccion: Seccion) -> (char, &'static str) {
    match seccion {
        Seccion::Hoy => (i::TODAY_ROUNDED, "Hoy"),
        Seccion::Notas => (i::NOTE_ALT_OUTLINED, "Notas"),
        Seccion::Proyectos => (i::FOLDER_OPEN_ROUNDED, "Proyectos"),
        Seccion::Categorias => (i::CATEGORY_ROUNDED, "Categorías"),
        Seccion::Gastos => (i::RECEIPT_LONG_ROUNDED, "Gastos y pagos"),
        Seccion::Calendario => (i::CALENDAR_MONTH_ROUNDED, "Calendario"),
        Seccion::Biblioteca => (i::LOCAL_LIBRARY_ROUNDED, "Biblioteca"),
        Seccion::Ropa => (i::CHECKROOM_ROUNDED, "Ropa"),
        Seccion::Hogar => (i::HOME_WORK_ROUNDED, "Hogar"),
        Seccion::Miniaturas => (i::SHIELD_ROUNDED, "Miniaturas"),
        Seccion::Plantas => (i::LOCAL_FLORIST_ROUNDED, "Plantas"),
        Seccion::Recetas => (i::RESTAURANT_MENU_ROUNDED, "Recetas"),
        Seccion::Diario => (i::AUTO_STORIES_ROUNDED, "Diario"),
        Seccion::Viajes => (i::LUGGAGE_ROUNDED, "Viajes"),
        Seccion::Enfoque => (i::TIMER_ROUNDED, "Enfoque"),
        Seccion::Completadas => (i::DONE_ALL_ROUNDED, "Completadas"),
        Seccion::Ajustes => (i::TUNE_ROUNDED, "Ajustes"),
    }
}

/// La barra con sus entradas, que se ordenan arrastrando el asa de seis puntos.
pub struct BarraLateral {
    datos: Entity<Datos>,
    lista: ListaOrdenable,
}

impl BarraLateral {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, lista: ListaOrdenable::default() }
    }
}

impl ConLista for BarraLateral {
    fn lista(&mut self) -> &mut ListaOrdenable {
        &mut self.lista
    }

    fn ordenar(&mut self, desde: usize, hasta: usize, cx: &mut Context<Self>) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.ordenar_menu(desde, hasta)));
    }
}

impl Render for BarraLateral {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let espacio = &self.datos.read(cx).espacio;
        let (menu, actual, oscuro) = (espacio.menu(), espacio.seccion(), espacio.estado.modo_oscuro);
        let entradas = menu.iter().enumerate().map(|(i, s)| entrada(&self.datos, i, *s, *s == actual, &tema, cx)).collect();
        let lista = self.lista.dibujar(entradas, window);
        let copia = self.lista.flotante().and_then(|i| {
            let s = *menu.get(i)?;
            self.lista.copia(entrada(&self.datos, i, s, s == actual, &tema, cx))
        });
        let capa = lista_ordenable::capa(self, copia, cx);
        div().w(px(230.0)).h_full().flex_none().pt(px(18.0)).pb(px(18.0)).pl(px(18.0)).child(
            div()
                .size_full()
                .bg(tema.barra_lateral)
                .rounded(px(30.0))
                .pt(px(18.0))
                .pb(px(16.0))
                .px(px(12.0))
                .flex()
                .flex_col()
                .child(cabecera(window.is_fullscreen()))
                .child(div().flex_1().child(lista))
                .child(div().h(px(10.0)))
                .child(modo_oscuro(&self.datos, oscuro, &tema))
                .children(capa),
        )
    }
}

fn cabecera(completa: bool) -> impl IntoElement {
    let logo = div()
        .size(px(50.0))
        .flex_none()
        .p(px(4.0))
        .rounded_full()
        .border_2()
        .border_color(barra::TITULO)
        .child(img(LOGO.clone()).size(px(38.0)).rounded_full());
    let fila = div()
        .flex()
        .items_center()
        .child(logo)
        .child(div().w(px(12.0)))
        .child(div().flex_1().child(Texto::new("Todo", barra::TITULO).tam(20.0).peso(700).espaciado(0.0)))
        .child(
            boton_ventana("pantalla-completa", if completa { i::FULLSCREEN_EXIT_ROUNDED } else { i::FULLSCREEN_ROUNDED })
                .on_click(|_, window, _| window.toggle_fullscreen()),
        )
        // El modo mini queda fuera de la migración por ahora.
        .child(boton_ventana("modo-mini", i::PICTURE_IN_PICTURE_ALT_ROUNDED));
    div()
        .pt(px(10.0))
        .pb(px(14.0))
        .px(px(6.0))
        .flex()
        .flex_col()
        .child(fila)
        .child(div().h(px(10.0)))
        .child(Texto::cuerpo("Un lugar, todo en orden.", barra::LEMA).tam(14.0).peso(500).espaciado(0.0))
}

/// `_SidebarWindowButton`: `IconButton` de 30 con icono de 20.
fn boton_ventana(id: &'static str, icono: char) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(30.0))
        .flex_none()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(con_alfa(barra::ICONO, 0.08)))
        .child(Icono::new(icono, barra::ICONO).tam(20.0))
}

fn entrada(
    datos: &Entity<Datos>,
    indice: usize,
    seccion: Seccion,
    elegida: bool,
    tema: &Tema,
    cx: &Context<BarraLateral>,
) -> AnyElement {
    let (icono, etiqueta) = destino(seccion);
    let (color_icono, color_texto, color_asa) = if elegida {
        (barra::BLANCO, barra::BLANCO, con_alfa(barra::BLANCO, 0.72))
    } else {
        (barra::ICONO, barra::ETIQUETA, con_alfa(barra::LEMA, 0.58))
    };
    let datos = datos.clone();
    let asa = div().pl(px(4.0)).child(Icono::new(i::DRAG_INDICATOR_ROUNDED, color_asa).tam(18.0));
    div()
        .pb(px(8.0))
        .child(
            div()
                .id(etiqueta)
                .flex()
                .items_center()
                .pl(px(9.0))
                .pr(px(7.0))
                .py(px(13.0))
                .rounded(px(18.0))
                .when(elegida, |d| d.bg(tema.acento_barra))
                .when(!elegida, |d| d.hover(|s| s.bg(con_alfa(barra::BLANCO, 0.06))))
                .cursor_pointer()
                .on_click(move |_, _, cx| datos.update(cx, |d, cx| d.cambiar(cx, |e| e.poner_seccion(seccion))))
                .child(Icono::new(icono, color_icono))
                .child(div().w(px(9.0)))
                .child(div().flex_1().child(Texto::cuerpo(etiqueta, color_texto).peso(600).espaciado(0.0).una_linea()))
                .child(lista_ordenable::asa(indice, asa, cx)),
        )
        .into_any_element()
}

fn modo_oscuro(datos: &Entity<Datos>, oscuro: bool, tema: &Tema) -> impl IntoElement {
    let datos = datos.clone();
    div()
        .id("modo-oscuro")
        .flex()
        .items_center()
        .px(px(4.0))
        .py(px(8.0))
        .rounded(px(14.0))
        .cursor_pointer()
        .on_click(move |_, _, cx| datos.update(cx, |d, cx| d.cambiar(cx, |e| e.poner_modo_oscuro(!oscuro))))
        .child(Icono::new(i::DARK_MODE_OUTLINED, barra::ICONO).tam(18.0))
        .child(div().w(px(8.0)))
        .child(div().flex_1().child(Texto::cuerpo("Modo oscuro", barra::ETIQUETA).tam(13.0).una_linea()))
        .child(Interruptor::new(oscuro, tema.acento_barra))
}

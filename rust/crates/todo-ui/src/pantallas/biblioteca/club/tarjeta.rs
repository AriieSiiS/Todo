//! `_ReadingClubSessionCard`: fecha como hoja de calendario, portada,
//! título, autor y etiquetas; su menú y la confirmación de quitar.

use std::rc::Rc;

use chrono::Datelike;
use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, MouseButton, MouseDownEvent, Rgba, SharedString, WeakEntity, Window};
use todo_aplicacion::biblioteca::club::SesionClub;
use todo_aplicacion::formato;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::borde::anillo;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::tema::{con_alfa, velo};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{EstadoClub, Vista, PRIORIDAD};
use crate::pantallas::biblioteca::{comun, PantallaBiblioteca};

type Yo = WeakEntity<PantallaBiblioteca>;

pub fn tarjeta(v: &Vista, s: &SesionClub, ver_club: bool, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = v.tema;
    let proxima = v.proxima.as_deref() == Some(s.id.as_str());
    let (contenido, libro_id) = contenido(v, s, ver_club, cx);
    let (color_borde, grosor) = if proxima { (tema.acento, 1.6) } else { (tema.borde_panel, 1.0) };
    let id = s.id.clone();
    let (fondo, tinta) = (tema.panel, tema.texto_fuerte);
    div()
        .id(SharedString::from(format!("sesion-club-{}", s.id)))
        .relative()
        .pl(px(12.0))
        .pt(px(10.0))
        .pr(px(8.0))
        .pb(px(12.0))
        .bg(tema.panel)
        .rounded(px(10.0))
        .when(s.dia < v.hoy, |d| d.opacity(0.6))
        .cursor_pointer()
        .hover(move |e| e.bg(velo(fondo, tinta)))
        .child(anillo(color_borde, grosor, 10.0))
        .child(contenido)
        .on_mouse_down(MouseButton::Right, {
            let id = id.clone();
            cx.listener(move |p, ev: &MouseDownEvent, _, cx| p.abrir_menu_sesion(&id, Ancla::Raton(ev.position), cx))
        })
        .on_click(cx.listener(move |p, ev: &gpui_kit::ClickEvent, window, cx| match &libro_id {
            Some(libro) => p.ver_libro_de_club(libro, window, cx),
            None => p.abrir_menu_sesion(&id, Ancla::Raton(ev.position()), cx),
        }))
        .into_any_element()
}

/// Lo de dentro de la tarjeta y el libro de Biblioteca que abre, si lo hay.
fn contenido(v: &Vista, s: &SesionClub, ver_club: bool, cx: &Context<PantallaBiblioteca>) -> (Div, Option<String>) {
    let tema = v.tema;
    let espacio = &v.p.datos.read(cx).espacio;
    let libro = espacio.libro_de_sesion(s);
    let en_biblioteca = espacio.libro_en_biblioteca(s).is_some();
    let proxima = v.proxima.as_deref() == Some(s.id.as_str());
    let titulo = libro.as_ref().map_or_else(|| "Libro no encontrado".to_owned(), |l| l.titulo.clone());
    let autor = libro.as_ref().and_then(|l| l.ficha.author.clone()).unwrap_or_default();
    let club = ver_club.then(|| {
        div()
            .flex()
            .flex_col()
            .child(Texto::new(s.club.to_uppercase(), tema.acento).tam(11.0).peso(800).espaciado(0.6).una_linea().centrado())
            .child(div().h(px(4.0)))
    });
    let contenido = div()
        .flex()
        .flex_col()
        .child(hoja(s, tema, cx))
        .child(div().h(px(10.0)))
        .child(div().flex().justify_center().child(div().w(px(128.0)).h(px(192.0)).child(comun::portada_de(
            libro.as_ref().and_then(|l| l.portada.as_deref()),
            TipoBiblioteca::Libro,
            30.0,
            6.0,
        ))))
        .child(div().h(px(10.0)))
        .children(club)
        .child(div().h(px(36.0)).child(Texto::new(titulo, tema.texto_fuerte).tam(14.0).peso(700).alto(1.25).max_lineas(2).centrado()))
        .child(Texto::new(autor, tema.texto_suave).tam(12.5).una_linea().centrado())
        .child(div().h(px(6.0)))
        .child(etiquetas(s, libro.as_ref().filter(|_| en_biblioteca).map(|l| l.estado), proxima, tema));
    (contenido, libro.filter(|_| en_biblioteca).map(|l| l.id))
}

/// Día grande, mes y día de la semana, y los tres puntos del menú.
fn hoja(s: &SesionClub, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let dia_semana = formato::dia_largo(s.dia);
    let mes = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(formato::mes_largo(s.dia).to_uppercase(), tema.acento).tam(12.0).espaciado(0.8).peso(800).una_linea())
        .child(Texto::new(dia_semana, tema.texto_suave).tam(12.0).una_linea());
    let id = s.id.clone();
    let menu = div()
        .id(SharedString::from(format!("menu-sesion-{}", s.id)))
        .p(px(2.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .child(Icono::new(i::MORE_VERT_ROUNDED, tema.texto_suave).tam(20.0))
        .on_click(cx.listener(move |p, ev: &gpui_kit::ClickEvent, _, cx| {
            cx.stop_propagation();
            p.abrir_menu_sesion(&id, Ancla::Raton(ev.position()), cx);
        }));
    div()
        .flex()
        .items_center()
        .child(Texto::new(s.dia.day().to_string(), tema.acento).tam(30.0).alto(1.0).peso(800))
        .child(div().w(px(8.0)))
        .child(mes)
        .child(menu)
}

/// «Próxima», «Por confirmar» y el estado si ya está en Biblioteca.
fn etiquetas(s: &SesionClub, estado: Option<EstadoBiblioteca>, proxima: bool, tema: &Tema) -> impl IntoElement {
    let mut lista = Vec::new();
    if proxima {
        lista.push(etiqueta("Próxima", tema.acento));
    }
    if s.por_confirmar {
        lista.push(etiqueta("Por confirmar", tema.m3_terciario));
    }
    if let Some(estado) = estado {
        let (texto, color) = match estado {
            EstadoBiblioteca::Pendiente => ("Pendiente", tema.texto_suave),
            EstadoBiblioteca::EnCurso => ("En curso", tema.texto_suave),
            EstadoBiblioteca::Completado => ("Leído", tema.exito),
        };
        lista.push(etiqueta(texto, color));
    }
    div().h(px(20.0)).flex().justify_center().gap(px(6.0)).children(lista)
}

fn etiqueta(texto: &'static str, color: Rgba) -> impl IntoElement {
    div().px(px(7.0)).py(px(2.0)).bg(con_alfa(color, 0.14)).rounded(px(6.0)).child(Texto::new(texto, color).tam(11.0).peso(700))
}

impl PantallaBiblioteca {
    fn abrir_menu_sesion(&mut self, id: &str, ancla: Ancla, cx: &mut Context<Self>) {
        let id = id.to_owned();
        self.con_club(cx, |c| c.menu = Some((id, ancla)));
    }

    /// La ficha del libro, con todos los libros para pasar de uno a otro.
    fn ver_libro_de_club(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let espacio = &self.datos.read(cx).espacio;
        let ids: Rc<[String]> = espacio.estado.biblioteca.iter().filter(|e| e.tipo == TipoBiblioteca::Libro).map(|e| e.id.clone()).collect();
        self.con_club(cx, |c| c.menu = None);
        self.abrir_ficha(id, ids, window, cx);
    }

    fn sesion(&self, id: &str, cx: &App) -> Option<SesionClub> {
        self.datos.read(cx).espacio.sesiones_club().into_iter().find(|s| s.id == id)
    }
}

/// Menú de la sesión y confirmación de «Quitar del club».
pub fn capas(p: &PantallaBiblioteca, estado: &EstadoClub, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let yo = cx.weak_entity();
    let mut capas = Vec::new();
    if let Some((id, ancla)) = &estado.menu {
        if let Some(s) = p.sesion(id, cx) {
            let cerrar = cerrar(&yo, |c| c.menu = None);
            capas.push(Menu::new(opciones(p, &s, &yo, cx), *ancla, cerrar).sobre(PRIORIDAD + 2).into_any_element());
        }
    }
    if let Some(s) = estado.quitar.as_deref().and_then(|id| p.sesion(id, cx)) {
        capas.push(confirmar_quitar(p, &s, &yo, cx));
    }
    capas
}

fn cerrar(yo: &Yo, cambio: impl Fn(&mut EstadoClub) + 'static) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = yo.clone();
    move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.con_club(cx, |c| cambio(c)));
    }
}

fn opcion(
    yo: &Yo,
    texto: &'static str,
    icono: char,
    accion: impl Fn(&mut PantallaBiblioteca, &mut Window, &mut Context<PantallaBiblioteca>) + 'static,
) -> Opcion {
    let yo = yo.clone();
    Opcion::new(texto, move |window, cx| {
        let _ = yo.update(cx, |p, cx| {
            p.con_club(cx, |c| c.menu = None);
            accion(p, window, cx);
        });
    })
    .con_icono(icono)
}

fn opciones(p: &PantallaBiblioteca, s: &SesionClub, yo: &Yo, cx: &App) -> Vec<Opcion> {
    let espacio = &p.datos.read(cx).espacio;
    let libro = espacio.libro_de_sesion(s);
    let en_biblioteca = espacio.libro_en_biblioteca(s).is_some();
    let mut lista = Vec::new();
    if libro.is_some() && !en_biblioteca {
        for (estado, icono, texto) in [
            (EstadoBiblioteca::Pendiente, i::BOOKMARK_OUTLINE_ROUNDED, "Añadir a pendientes"),
            (EstadoBiblioteca::EnCurso, i::PLAY_ARROW_ROUNDED, "Añadir a en curso"),
            (EstadoBiblioteca::Completado, i::CHECK_CIRCLE_OUTLINE_ROUNDED, "Añadir como leído"),
        ] {
            let sesion = s.clone();
            lista.push(opcion(yo, texto, icono, move |p, _, cx| p.cambiar(cx, |e| e.anadir_libro_de_club(&sesion, estado))));
        }
    }
    if let Some(l) = libro.as_ref().filter(|_| en_biblioteca) {
        let id = l.id.clone();
        lista.push(opcion(yo, "Ver en Biblioteca", i::LOCAL_LIBRARY_OUTLINED, move |p, window, cx| p.ver_libro_de_club(&id, window, cx)));
    }
    let mut resto = Vec::new();
    if let Some(enlace) = libro.as_ref().and_then(|l| l.enlace.clone()).filter(|e| !e.is_empty()) {
        resto.push(opcion(yo, "Abrir en Goodreads", i::OPEN_IN_NEW_ROUNDED, move |_, _, cx| cx.open_url(&enlace)));
    }
    let sesion = s.clone();
    resto.push(opcion(yo, "Editar sesión", i::EDIT_OUTLINED, move |p, window, cx| p.editar_sesion(Some(sesion.clone()), window, cx)));
    let id = s.id.clone();
    resto.push(opcion(yo, "Quitar del club", i::REMOVE_CIRCLE_OUTLINE_ROUNDED, move |p, _, cx| {
        let id = id.clone();
        p.con_club(cx, |c| c.quitar = Some(id));
    }));
    // Divisor tras las opciones del libro (`PopupMenuDivider`).
    let mut resto = resto.into_iter();
    if !lista.is_empty() {
        lista.extend(resto.next().map(Opcion::con_separador));
    }
    lista.extend(resto);
    lista
}

fn confirmar_quitar(p: &PantallaBiblioteca, s: &SesionClub, yo: &Yo, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let espacio = &p.datos.read(cx).espacio;
    let titulo = espacio.libro_de_sesion(s).map_or_else(|| "este libro".to_owned(), |l| l.titulo);
    let resto = if espacio.libro_en_biblioteca(s).is_some() { " La ficha seguirá en Biblioteca." } else { "" };
    let texto = format!("¿Quieres quitar «{titulo}» de {}?{resto}", s.club);
    let cancelar = {
        let cerrar = cerrar(yo, |c| c.quitar = None);
        boton::texto("cancelar-quitar-club", "Cancelar", &tema).on_click(move |_, w, cx| cerrar(w, cx))
    };
    let quitar = {
        let (yo, id) = (yo.clone(), s.id.clone());
        boton::relleno_de_color("confirmar-quitar-club", "Quitar", tema.acento, boton::tinta_relleno(&tema)).on_click(move |_, _, cx| {
            let _ = yo.update(cx, |p, cx| {
                p.con_club(cx, |c| c.quitar = None);
                p.cambiar(cx, |e| e.quitar_sesion_club(&id));
            });
        })
    };
    Dialogo::new("Quitar del club", dialogo::texto(texto, &tema), cerrar(yo, |c| c.quitar = None))
        .accion(cancelar)
        .accion(quitar)
        .prioridad(PRIORIDAD + 2)
        .into_any_element()
}

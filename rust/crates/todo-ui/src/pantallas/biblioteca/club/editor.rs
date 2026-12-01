//! «Añadir al club» y «Editar sesión» (`_ReadingClubMeetingDialog`): libro
//! de Biblioteca y club con sugerencias, fecha y «Pendiente de confirmar».

use std::rc::Rc;

use chrono::NaiveDate;
use gpui_kit::{anchored, deferred, div, point, prelude::*, px, AnyElement, App, AppContext, Context, Entity, EventEmitter, SharedString, Window};
use todo_aplicacion::biblioteca::club::{self, SesionClub};
use todo_aplicacion::busqueda::normalizar;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::dialogo::{Accion, Dialogo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::sombra::elevacion_8;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::PRIORIDAD;
use crate::datos::Datos;
use crate::editores::Cerrar;

const PRIORIDAD_EDITOR: usize = PRIORIDAD + 4;

/// Campo con sugerencias abierto.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lista {
    Libro,
    Club,
}

pub struct EditorSesion {
    datos: Entity<Datos>,
    sesion: Option<SesionClub>,
    campo_libro: Entity<Campo>,
    campo_club: Entity<Campo>,
    /// Libro elegido de las sugerencias (se pierde al cambiar el texto).
    libro: Option<ElementoBiblioteca>,
    fecha: Option<NaiveDate>,
    por_confirmar: bool,
    /// Lista cerrada tras elegir, hasta que se vuelva a escribir.
    elegida: Option<Lista>,
    selector: Option<Entity<SelectorFecha>>,
    medida_libro: Medida,
    medida_club: Medida,
}

impl EventEmitter<Cerrar> for EditorSesion {}

impl EditorSesion {
    pub fn new(datos: Entity<Datos>, sesion: Option<SesionClub>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let espacio = &datos.read(cx).espacio;
        let libro = sesion.as_ref().and_then(|s| espacio.libro_de_sesion(s));
        let titulo = libro.as_ref().map_or("", |l| l.titulo.as_str()).to_owned();
        let club = sesion.as_ref().map_or("", |s| s.club.as_str()).to_owned();
        let campo_libro = cx.new(|cx| Campo::new(titulo, Estilo::campo(&tema), window, cx).etiqueta("Libro de Biblioteca"));
        let campo_club = cx.new(|cx| Campo::new(club, Estilo::campo(&tema), window, cx).etiqueta("Club").pista("Por ejemplo, Novela negra"));
        cx.subscribe(&campo_libro, |e, _, ev: &EventoCampo, cx| e.al_escribir(Lista::Libro, ev, cx)).detach();
        cx.subscribe(&campo_club, |e, _, ev: &EventoCampo, cx| e.al_escribir(Lista::Club, ev, cx)).detach();
        Self {
            fecha: sesion.as_ref().map(|s| s.dia),
            por_confirmar: sesion.as_ref().is_some_and(|s| s.por_confirmar),
            datos,
            sesion,
            campo_libro,
            campo_club,
            libro,
            elegida: None,
            selector: None,
            medida_libro: Medida::default(),
            medida_club: Medida::default(),
        }
    }

    fn al_escribir(&mut self, lista: Lista, ev: &EventoCampo, cx: &mut Context<Self>) {
        if *ev != EventoCampo::Cambio {
            return;
        }
        if lista == Lista::Libro && self.libro.as_ref().is_some_and(|l| l.titulo != self.campo_libro.read(cx).texto()) {
            self.libro = None;
        }
        if self.elegida == Some(lista) {
            self.elegida = None;
        }
        cx.notify();
    }

    fn elegir_libro(&mut self, libro: ElementoBiblioteca, cx: &mut Context<Self>) {
        self.campo_libro.update(cx, |c, cx| c.poner_texto(libro.titulo.clone(), cx));
        self.libro = Some(libro);
        self.elegida = Some(Lista::Libro);
        cx.notify();
    }

    fn elegir_club(&mut self, club: String, cx: &mut Context<Self>) {
        self.campo_club.update(cx, |c, cx| c.poner_texto(club, cx));
        self.elegida = Some(Lista::Club);
        cx.notify();
    }

    fn abrir_fecha(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let anio = chrono::Datelike::year(&hoy);
        let primera = NaiveDate::from_ymd_opt(anio - 5, 1, 1).unwrap_or(hoy);
        let ultima = NaiveDate::from_ymd_opt(anio + 5, 12, 31).unwrap_or(hoy);
        let inicial = self.fecha.unwrap_or(hoy);
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe_in(&selector, window, |e, _, evento: &EventoFecha, _, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.fecha = Some(*dia);
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    fn valida(&self, cx: &App) -> bool {
        self.libro.is_some() && !self.campo_club.read(cx).texto().trim().is_empty() && self.fecha.is_some()
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        let (Some(libro), Some(dia)) = (self.libro.as_ref(), self.fecha) else { return };
        let club = self.campo_club.read(cx).texto().trim().to_owned();
        if club.is_empty() {
            return;
        }
        let id = self.sesion.as_ref().map_or_else(|| format!("club-{}", chrono::Utc::now().timestamp_micros()), |s| s.id.clone());
        let anterior = self.sesion.clone();
        let sesion = SesionClub {
            id,
            libro: libro.id.clone(),
            club,
            dia,
            por_confirmar: self.por_confirmar,
            nota: anterior.as_ref().and_then(|s| s.nota.clone()),
            ficha: anterior.and_then(|s| s.ficha),
        };
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.guardar_sesion_club(&sesion)));
        cx.emit(Cerrar);
    }

    /// Sugerencias del campo enfocado (`Autocomplete`), debajo de él.
    fn sugerencias(&self, tema: &Tema, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        let (lista, campo, medida) = if self.campo_libro.read(cx).enfocado(window) {
            (Lista::Libro, &self.campo_libro, &self.medida_libro)
        } else if self.campo_club.read(cx).enfocado(window) {
            (Lista::Club, &self.campo_club, &self.medida_club)
        } else {
            return None;
        };
        if self.elegida == Some(lista) {
            return None;
        }
        let consulta = normalizar(campo.read(cx).texto().trim());
        let filas = self.filas_sugeridas(lista, &consulta, tema, cx);
        if filas.is_empty() {
            return None;
        }
        let limites = medida.limites();
        let caja = div()
            .id("sugerencias-club")
            .w(limites.size.width)
            .max_h(px(200.0))
            .overflow_y_scroll()
            .bg(tema.m3_menu)
            .rounded(px(4.0))
            .shadow(elevacion_8())
            .occlude()
            .children(filas);
        let sitio = point(limites.origin.x, limites.origin.y + limites.size.height);
        Some(deferred(anchored().position(sitio).child(caja)).with_priority(PRIORIDAD_EDITOR + 1).into_any_element())
    }

    /// Libros de Biblioteca o nombres de club que encajan con la consulta.
    fn filas_sugeridas(&self, lista: Lista, consulta: &str, tema: &Tema, cx: &Context<Self>) -> Vec<AnyElement> {
        let espacio = &self.datos.read(cx).espacio;
        match lista {
            Lista::Libro => libros(&espacio.estado.biblioteca, consulta)
                .into_iter()
                .map(|l| {
                    let elegido = l.clone();
                    fila(format!("sugerencia-libro-{}", l.id), l.titulo.clone(), tema)
                        .on_click(cx.listener(move |e, _, _, cx| e.elegir_libro(elegido.clone(), cx)))
                        .into_any_element()
                })
                .collect(),
            Lista::Club => espacio
                .nombres_de_club()
                .into_iter()
                .filter(|c| normalizar(c).contains(consulta))
                .map(|c| {
                    let elegido = c.clone();
                    fila(format!("sugerencia-club-{c}"), c, tema)
                        .on_click(cx.listener(move |e, _, _, cx| e.elegir_club(elegido.clone(), cx)))
                        .into_any_element()
                })
                .collect(),
        }
    }
}

/// Libros de Biblioteca por título que contienen la búsqueda en título o autor.
fn libros<'a>(biblioteca: &'a [ElementoBiblioteca], consulta: &str) -> Vec<&'a ElementoBiblioteca> {
    let mut lista: Vec<&ElementoBiblioteca> = biblioteca
        .iter()
        .filter(|e| e.tipo == TipoBiblioteca::Libro)
        .filter(|e| consulta.is_empty() || normalizar(&format!("{} {}", e.titulo, e.ficha.author.as_deref().unwrap_or(""))).contains(consulta))
        .collect();
    lista.sort_by_key(|e| normalizar(&e.titulo));
    lista
}

fn fila(id: String, texto: String, tema: &Tema) -> gpui_kit::Stateful<gpui_kit::Div> {
    let velo = tema.velo_raton();
    div().id(SharedString::from(id)).p(px(16.0)).cursor_pointer().hover(move |s| s.bg(velo)).child(Texto::cuerpo(texto, tema.m3_sobre_menu).una_linea())
}

impl Render for EditorSesion {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("cancelar-sesion-club", "Cancelar", &tema).on_click(move |_, w, cx| no(w, cx));
        let guardar = if self.valida(cx) {
            boton::relleno_de_color("guardar-sesion-club", "Guardar", tema.acento, boton::tinta_relleno(&tema))
                .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)))
        } else {
            boton::relleno_de_color("guardar-sesion-club", "Guardar", con_alfa(tema.texto_fuerte, 0.12), con_alfa(tema.texto_fuerte, 0.38)).cursor_default()
        };
        let titulo = if self.sesion.is_some() { "Editar sesión" } else { "Añadir al club" };
        let contenido = div()
            .w(px(440.0))
            .flex()
            .flex_col()
            .child(
                div().relative().child(marco::con_etiqueta(&tema, &self.campo_libro, Some(i::MENU_BOOK_OUTLINED), window, cx)).child(self.medida_libro.capa()),
            )
            .child(div().h(px(14.0)))
            .child(div().relative().child(marco::con_etiqueta(&tema, &self.campo_club, Some(i::GROUPS_OUTLINED), window, cx)).child(self.medida_club.capa()))
            .child(div().h(px(14.0)))
            .child(boton_fecha(self.fecha, &tema, cx))
            .child(div().h(px(6.0)))
            .child(pendiente(self.por_confirmar, &tema, cx));
        div()
            .child(Dialogo::new(titulo, contenido, move |w, cx| cerrar(w, cx)).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(PRIORIDAD_EDITOR))
            .children(self.sugerencias(&tema, window, cx))
            .children(self.selector.clone())
    }
}

/// `OutlinedButton.icon` de 48 de alto con el texto a la izquierda.
fn boton_fecha(fecha: Option<NaiveDate>, tema: &Tema, cx: &Context<EditorSesion>) -> impl IntoElement {
    let texto = fecha.map_or_else(|| "Elegir fecha de la sesión".to_owned(), club::fecha_sesion);
    boton::contorno_con_icono("fecha-sesion-club", i::EVENT_OUTLINED, texto, tema)
        .w_full()
        .h(px(48.0))
        .justify_start()
        .on_click(cx.listener(|e, _, window, cx| e.abrir_fecha(window, cx)))
}

/// `CheckboxListTile` con la casilla delante.
fn pendiente(marcada: bool, tema: &Tema, cx: &Context<EditorSesion>) -> impl IntoElement {
    div()
        .id("pendiente-confirmar-club")
        .flex()
        .items_center()
        .gap(px(16.0))
        .cursor_pointer()
        .child(casilla("casilla-pendiente-club", marcada, None, tema))
        .child(Texto::new("Pendiente de confirmar", tema.texto_fuerte).tam(16.0))
        .on_click(cx.listener(|e, _, _, cx| {
            e.por_confirmar = !e.por_confirmar;
            cx.notify();
        }))
}

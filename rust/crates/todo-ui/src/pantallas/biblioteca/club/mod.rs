//! Club de lectura (`library_club_lectura.dart`): diálogo de hasta
//! 1260 × 990 con los libros de cada club o todos por fecha.
//!
//! - `tarjeta`: la tarjeta de una sesión, su menú y «Quitar del club».
//! - `editor`: «Añadir al club» y «Editar sesión».

mod editor;
mod tarjeta;

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Entity, Window};
use todo_aplicacion::biblioteca::club::{self, Club, SesionClub};
use todo_ui_kit::dialogo::{self, Hueco};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Ancla;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, segmentado, Tema};

use super::PantallaBiblioteca;
use crate::editores::Cerrar;
use editor::EditorSesion;

const PRIORIDAD: usize = 7;
const ANCHO: f32 = 1260.0;
const ALTO: f32 = 990.0;
const RELLENO: f32 = 24.0;

/// Lo abierto encima del club.
#[derive(Default)]
pub struct EstadoClub {
    /// Menú de una sesión (por su id).
    menu: Option<(String, Ancla)>,
    /// Sesión que se va a quitar (falta confirmarlo).
    quitar: Option<String>,
    editor: Option<Entity<EditorSesion>>,
}

impl PantallaBiblioteca {
    pub(super) fn abrir_club(&mut self, cx: &mut Context<Self>) {
        self.club = Some(EstadoClub::default());
        cx.notify();
    }

    fn cerrar_club(&mut self, cx: &mut Context<Self>) {
        self.club = None;
        cx.notify();
    }

    fn con_club(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut EstadoClub)) {
        if let Some(c) = &mut self.club {
            cambio(c);
            cx.notify();
        }
    }

    /// «Añadir libro» (sin sesión) o «Editar sesión».
    fn editar_sesion(&mut self, sesion: Option<SesionClub>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorSesion::new(datos, sesion, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| p.con_club(cx, |c| c.editor = None)).detach();
        self.con_club(cx, |c| {
            c.menu = None;
            c.editor = Some(editor);
        });
    }
}

/// El diálogo del club y lo que tenga abierto encima.
pub fn capas(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(estado) = &p.club else { return Vec::new() };
    let mut capas = vec![dialogo(p, window, cx)];
    capas.extend(tarjeta::capas(p, estado, cx));
    capas.extend(estado.editor.clone().map(|e| e.into_any_element()));
    capas
}

fn dialogo(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let espacio = &p.datos.read(cx).espacio;
    let ventana = window.viewport_size();
    let ancho = ANCHO.min(f32::from(ventana.width) - 48.0);
    let alto = ALTO.min(f32::from(ventana.height) - 48.0);
    let clubs = espacio.clubs();
    let proxima = espacio.proxima_sesion();
    let vista = Vista { p, proxima: proxima.as_ref().map(|s| s.id.clone()), hoy: espacio.ahora().date(), tema: &tema };
    let cuerpo = if clubs.is_empty() {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Texto::new("Todavía no hay libros en el club de lectura.", tema.texto_suave).tam(16.0))
            .into_any_element()
    } else if espacio.club_por_fecha() {
        por_fecha(&vista, clubs, ancho - 2.0 * RELLENO, cx)
    } else {
        por_clubes(&vista, &clubs, ancho - 2.0 * RELLENO, cx)
    };
    let contenido = div()
        .size_full()
        .p(px(RELLENO))
        .flex()
        .flex_col()
        .child(cabecera(p, proxima.as_ref(), &tema, window, cx))
        .child(div().h(px(18.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_club(cx));
    });
    dialogo::libre("club-lectura", Hueco::con_margen(ancho, alto, 28.0, (24.0, 24.0)), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx)
}

/// Lo que comparten las tarjetas de una vista.
pub(super) struct Vista<'a> {
    p: &'a PantallaBiblioteca,
    proxima: Option<String>,
    hoy: chrono::NaiveDate,
    tema: &'a Tema,
}

fn cabecera(p: &PantallaBiblioteca, proxima: Option<&SesionClub>, tema: &Tema, window: &Window, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let espacio = &p.datos.read(cx).espacio;
    let subtitulo = proxima.map(|s| {
        let libro = espacio.libro_de_sesion(s).map_or_else(|| "Libro no encontrado".to_owned(), |l| l.titulo);
        let texto = format!("Próxima sesión: {} · {libro} · {}", club::fecha_sesion(s.dia), s.club);
        div().pt(px(2.0)).child(Texto::new(texto, tema.texto_suave).tam(13.0).una_linea())
    });
    let titulos = div().flex_1().min_w_0().flex().flex_col().child(Texto::titulo_grande("Club de lectura", tema.texto_fuerte).peso(700)).children(subtitulo);
    let yo = cx.weak_entity();
    let al_elegir: segmentado::AlElegir = Rc::new(move |n, _, cx| {
        let _ = yo.update(cx, |p, cx| p.cambiar(cx, |e| e.poner_club_por_fecha(n == 1)));
    });
    let opciones = [(i::GRID_VIEW_ROUNDED, "Por clubes"), (i::EVENT_NOTE_OUTLINED, "Por fecha")];
    let orden =
        segmentado::con_iconos("club-orden", &opciones, segmentado::Eleccion { elegida: usize::from(espacio.club_por_fecha()), al_elegir }, tema, window);
    let anadir = boton::relleno_con_icono("club-anadir", i::ADD_ROUNDED, "Añadir libro", tema)
        .on_click(cx.listener(|p, _, window, cx| p.editar_sesion(None, window, cx)));
    let cerrar = boton::de_icono("cerrar-club", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_club(cx)));
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::GROUPS_OUTLINED, tema.acento))
        .child(div().w(px(12.0)).flex_none())
        .child(titulos)
        .child(div().w(px(12.0)).flex_none())
        .child(orden)
        .child(div().w(px(12.0)).flex_none())
        .child(anadir)
        .child(div().w(px(8.0)).flex_none())
        .child(cerrar)
}

/// Todos los libros por fecha, en columnas de al menos 190.
fn por_fecha(v: &Vista, clubs: Vec<Club>, ancho: f32, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    const SEPARACION: f32 = 12.0;
    let columnas = ((ancho / 190.0).floor() as usize).clamp(1, 6);
    let ancho_tarjeta = (ancho - SEPARACION * (columnas - 1) as f32) / columnas as f32;
    let mut sesiones: Vec<SesionClub> = clubs.into_iter().flat_map(|c| c.sesiones).collect();
    sesiones.sort_by_key(|s| s.dia);
    let tarjetas = sesiones.iter().map(|s| div().w(px(ancho_tarjeta)).child(tarjeta::tarjeta(v, s, true, cx)));
    let rejilla = div().flex().flex_wrap().gap(px(SEPARACION)).children(tarjetas);
    div().id("club-por-fecha").size_full().overflow_y_scroll().child(rejilla).into_any_element()
}

/// Un recuadro por club, dos por fila desde 900 de ancho.
fn por_clubes(v: &Vista, clubs: &[Club], ancho: f32, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    const SEPARACION: f32 = 14.0;
    let columnas = if ancho >= 900.0 { 2.0 } else { 1.0 };
    let ancho_club = (ancho - SEPARACION * (columnas - 1.0)) / columnas;
    let recuadros = clubs.iter().map(|c| div().w(px(ancho_club)).child(recuadro(v, c, cx)));
    let rejilla = div().flex().flex_wrap().items_start().gap(px(SEPARACION)).children(recuadros);
    div().id("club-por-clubes").size_full().overflow_y_scroll().child(rejilla).into_any_element()
}

/// `_ReadingClubColumn`: nombre, cuenta y los libros de tres en tres.
fn recuadro(v: &Vista, club: &Club, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let tema = v.tema;
    let cuenta = club.sesiones.len();
    let cuenta = format!("{cuenta} {}", if cuenta == 1 { "libro" } else { "libros" });
    let nombre = div()
        .h(px(28.0))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::new(club.nombre.clone(), tema.texto_fuerte).tam(16.0).peso(800).una_linea()))
        .child(Texto::new(cuenta, tema.texto_suave).tam(12.0));
    let mut columna = div().flex().flex_col().child(nombre).child(div().h(px(10.0)));
    for (n, fila) in club.sesiones.chunks(3).enumerate() {
        if n > 0 {
            columna = columna.child(div().h(px(12.0)));
        }
        let huecos = (0..3).map(|k| super::comun::flexible(1.0).children(fila.get(k).map(|s| tarjeta::tarjeta(v, s, false, cx))));
        columna = columna.child(div().flex().items_start().gap(px(12.0)).children(huecos));
    }
    div()
        .relative()
        .p(px(14.0))
        .bg(todo_ui_kit::tema::con_alfa(tema.acento, 0.05))
        .rounded(px(12.0))
        .child(todo_ui_kit::borde::anillo(tema.borde_panel, 1.0, 12.0))
        .child(columna)
}

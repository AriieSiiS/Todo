//! Ficha de una obra (`_LibraryItemDetailsDialog`): cabecera con el título,
//! sus chapas y las pestañas; la portada con sus datos; y abajo Cerrar,
//! los enlaces, Anterior / Siguiente y Editar. Las flechas del teclado pasan
//! de obra (del último se vuelve al primero).

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::{div, point, prelude::*, px, AnyElement, BoxShadow, Context, Div, KeyDownEvent, SharedString, Stateful, Window};
use todo_aplicacion::biblioteca::{ficha, progreso, textos};
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::superficie::{borde, divisor};
use todo_ui_kit::tema::{argb, con_alfa, hsla};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::{comun, PantallaBiblioteca};

mod acciones;
mod datos;

pub use acciones::capas;
pub(crate) use datos::linea_con;
use datos::{linea, portada};

const ANCHO: f32 = 1040.0;
const ALTO: f32 = 800.0;
pub const PRIORIDAD: usize = 10;

/// La ficha abierta y su lista (para Anterior y Siguiente).
pub struct Ficha {
    pub ids: Rc<[String]>,
    pub indice: usize,
    pub pestana: usize,
    /// Guía de Platino y horas de Steam del juego actual.
    pub guia: Option<PathBuf>,
    pub horas: Option<String>,
    /// Nota de Obsidian con la wiki de la obra.
    pub wiki: Option<String>,
    pub menu_estado: Option<Ancla>,
    pub notas: bool,
    pub citas: super::ficha_citas::EstadoCitas,
    pub logros: super::ficha_logros::EstadoLogros,
    /// Gráfica elegida en Estadísticas.
    pub vista_estadisticas: usize,
    /// Hoy según el reloj del espacio.
    pub hoy: chrono::NaiveDate,
}

impl Ficha {
    pub fn nueva(id: &str, ids: Rc<[String]>, espacio: &Espacio) -> Self {
        let indice = ids.iter().position(|i| i == id).unwrap_or(0);
        let mut f = Self {
            ids,
            indice,
            pestana: 0,
            guia: None,
            horas: None,
            wiki: None,
            menu_estado: None,
            notas: false,
            citas: Default::default(),
            logros: Default::default(),
            vista_estadisticas: 0,
            hoy: espacio.ahora().date(),
        };
        f.cargar(espacio);
        f
    }

    pub fn id(&self) -> &str {
        &self.ids[self.indice.min(self.ids.len().saturating_sub(1))]
    }

    /// Lee la wiki y la guía y las horas del juego (archivos locales, sin red).
    pub(super) fn cargar(&mut self, espacio: &Espacio) {
        self.wiki = super::wiki::de_obra(self.id());
        let enlace = espacio.obra(self.id()).filter(|e| e.tipo == TipoBiblioteca::Juego).and_then(|e| e.enlace.clone());
        self.guia = enlace.as_deref().and_then(todo_almacen::steam::guia_platino);
        self.horas = enlace.as_deref().and_then(todo_almacen::steam::minutos_jugados).map(ficha::horas);
        self.logros = super::ficha_logros::EstadoLogros::cargar(enlace.as_deref());
    }

    /// Pasa a otra obra; conserva la pestaña si la nueva también la tiene.
    pub fn mover(&mut self, delta: isize, ciclico: bool, espacio: &Espacio) {
        let total = self.ids.len() as isize;
        let destino = self.indice as isize + delta;
        let destino = if ciclico { destino.rem_euclid(total.max(1)) } else { destino };
        if destino < 0 || destino >= total || (ciclico && total < 2) {
            return;
        }
        self.indice = destino as usize;
        let tipo = espacio.obra(self.id()).map(|e| e.tipo);
        self.pestana = self.pestana.min(ultima_pestana(tipo));
        self.menu_estado = None;
        self.citas = Default::default();
        self.cargar(espacio);
    }
}

fn ultima_pestana(tipo: Option<TipoBiblioteca>) -> usize {
    match tipo {
        Some(TipoBiblioteca::Libro) => 2,
        Some(TipoBiblioteca::Juego) => 1,
        _ => 0,
    }
}

pub fn dialogo(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    let f = p.ficha.as_ref()?;
    let tema = Tema::actual(cx);
    let espacio = &p.datos.read(cx).espacio;
    let e = espacio.obra(f.id())?;
    let chapas = progreso::chapas(e, &espacio.estado.biblioteca);
    let contenido = div()
        .track_focus(&p.foco_ficha)
        .on_key_down(cx.listener(|p, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
            "left" => p.mover_ficha(-1, true, cx),
            "right" => p.mover_ficha(1, true, cx),
            _ => {}
        }))
        .size_full()
        .flex()
        .flex_col()
        .child(cabecera(e, chapas.as_ref(), f.pestana, &tema, cx))
        .child(divisor(&tema))
        .child(div().flex_1().min_h_0().px(px(28.0)).py(px(14.0)).child(cuerpo(f, e, window, cx)))
        .child(divisor(&tema))
        .child(super::ficha_pie::pie(f, e, espacio, &tema, cx));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_ficha(cx));
    });
    Some(dialogo::libre("ficha-biblioteca", (ANCHO, ALTO, 18.0), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
}

/// Icono del tipo, título, chapas de colección y pestañas (96 de alto).
fn cabecera(e: &ElementoBiblioteca, chapas: Option<&progreso::Chapas>, pestana: usize, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let titulo = Texto::new(comun::titulo_obra(e).to_owned(), tema.texto_fuerte)
        .tam(23.0)
        .alto(1.2)
        .peso(800)
        .max_lineas(2)
        .seleccionable(format!("titulo-biblioteca-{}", e.id));
    let maximo = if e.tipo == TipoBiblioteca::Libro { 0.38 } else { 0.42 } * (ANCHO - 52.0);
    let chapas = chapas.map(|c| {
        let universo = c.universo.as_deref().map(|u| comun::chapa_coleccion(u, e.tipo, false, cx));
        let entrega = c.entrega.as_deref().map(|n| comun::chapa_coleccion(n, e.tipo, false, cx).flex_none());
        let fila = div().flex().items_center().gap(px(5.0)).max_w(px(maximo)).min_w_0();
        div().pl(px(16.0)).child(fila.children(universo).child(comun::chapa_coleccion(&c.saga, e.tipo, false, cx)).children(entrega))
    });
    let pestanas = (e.tipo != TipoBiblioteca::PeliSerie).then(|| div().pl(px(20.0)).child(pestanas(e, pestana, tema, cx)));
    div()
        .h(px(96.0))
        .flex_none()
        .pl(px(28.0))
        .pr(px(24.0))
        .py(px(16.0))
        .flex()
        .items_center()
        .child(Icono::new(comun::icono(e.tipo), comun::color(e.tipo)).tam(30.0))
        .child(div().w(px(14.0)).flex_none())
        .child(div().flex_1().min_w_0().flex().items_center().gap(px(8.0)).child(div().min_w_0().child(titulo)).children(comun::chapa_entrega(e, false, cx)))
        .children(chapas)
        .children(pestanas)
}

/// `colorScheme.surface` (la pestaña elegida).
pub fn superficie(tema: &Tema) -> gpui_kit::Rgba {
    argb(if tema.oscuro { 0xFF12_140E } else { 0xFFF9_FAEF })
}

/// Información, y Citas y Estadísticas (libros) o Logros (juegos).
fn pestanas(e: &ElementoBiblioteca, elegida: usize, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let juego = e.tipo == TipoBiblioteca::Juego;
    let citas = e.lectura().map_or(0, |l| l.citas().len());
    let mut lista: Vec<(char, f32, String, Option<String>)> = vec![(i::INFO_OUTLINE_ROUNDED, 16.0, "Información".into(), None)];
    if juego {
        lista.push((i::EMOJI_EVENTS_OUTLINED, 17.0, "Logros".into(), None));
    } else {
        lista.push((i::FORMAT_QUOTE_ROUNDED, 18.0, "Citas".into(), Some(citas.to_string())));
        lista.push((i::INSIGHTS_OUTLINED, 16.0, "Estadísticas".into(), None));
    }
    let botones = lista.into_iter().enumerate().map(|(n, (icono, tam, texto, cuenta))| {
        let color = if n == elegida { tema.acento } else { tema.texto_suave };
        let fondo = if n == elegida { superficie(tema) } else { argb(0) };
        let cuenta = cuenta.map(|c| div().pl(px(7.0)).child(Texto::new(c, color).tam(11.0)));
        div()
            .id(SharedString::from(format!("pestana-ficha-{n}")))
            .flex_1()
            .h_full()
            .px(px(8.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.0))
            .bg(fondo)
            .cursor_pointer()
            .child(Icono::new(icono, color).tam(tam))
            .child(div().w(px(6.0)).flex_none())
            .child(div().min_w_0().child(Texto::new(texto, color).tam(13.0).peso(700).una_linea()))
            .children(cuenta)
            .on_click(cx.listener(move |p, _, _, cx| p.poner_pestana_ficha(n, cx)))
    });
    let ancho = if juego { 290.0 } else { 422.0 };
    div().w(px(ancho)).h(px(44.0)).flex_none().p(px(4.0)).flex().rounded(px(10.0)).bg(con_alfa(tema.acento, 0.06)).children(botones)
}

/// Hueco del cuerpo: el diálogo sin cabecera (96), divisores, pie (82) ni
/// relleno.
fn hueco_cuerpo(window: &Window) -> (f32, f32) {
    let ventana = window.viewport_size();
    let ancho = ANCHO.min(f32::from(ventana.width) - 80.0) - 56.0;
    let alto = ALTO.min(f32::from(ventana.height) - 48.0) - 96.0 - 2.0 - 82.0 - 28.0;
    (ancho, alto)
}

fn cuerpo(f: &Ficha, e: &ElementoBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let tema = &tema;
    if f.pestana == 1 && e.tipo == TipoBiblioteca::Libro {
        let hueco = hueco_cuerpo(window);
        return super::ficha_citas::panel(e, &f.citas, hueco, window, cx);
    }
    if f.pestana == 1 && e.tipo == TipoBiblioteca::Juego {
        return super::ficha_logros::panel(&f.logros, hueco_cuerpo(window).0, cx);
    }
    if f.pestana == 2 && e.tipo == TipoBiblioteca::Libro {
        return super::ficha_estadisticas::panel(e, (f.vista_estadisticas, f.hoy), hueco_cuerpo(window), cx);
    }
    if f.pestana > 0 {
        let texto = Texto::cuerpo("Esta pestaña llega en el siguiente paso.", tema.texto_suave);
        return div().size_full().flex().items_center().justify_center().child(texto).into_any_element();
    }
    let campos = ficha::campos(e, f.horas.clone());
    let mut columna = div().flex_1().min_w_0().flex().flex_col();
    for (n, (etiqueta, valor)) in campos.into_iter().enumerate() {
        if n > 0 {
            columna = columna.child(div().h(px(6.0)));
        }
        columna = columna.child(linea(etiqueta, valor, e.estado, tema, cx));
    }
    div().size_full().flex().items_center().child(portada(e, tema)).child(div().w(px(24.0)).flex_none()).child(columna).into_any_element()
}

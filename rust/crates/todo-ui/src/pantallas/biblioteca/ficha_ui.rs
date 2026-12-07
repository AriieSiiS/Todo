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

/// Portada de 244 × 416 con sombra y, en libros, el % leído.
fn portada(e: &ElementoBiblioteca, tema: &Tema) -> Div {
    let sombra = BoxShadow { color: hsla(argb(0x260F_1B0C)), offset: point(px(0.0), px(8.0)), blur_radius: px(18.0), spread_radius: px(0.0), inset: false };
    let leido = (e.tipo == TipoBiblioteca::Libro && (e.reading.is_some() || e.estado == EstadoBiblioteca::Completado)).then(|| {
        let texto = Texto::new(format!("{}%", ficha::porcentaje_leido(e)), argb(0xFFFF_FFFF)).tam(10.0).peso(800);
        let circulo = div().relative().size(px(28.0)).flex().items_center().justify_center().rounded_full().bg(argb(0xD920_2732));
        div()
            .absolute()
            .top(px(12.0))
            .right(px(12.0))
            .child(circulo.child(div().absolute().inset_0().rounded_full().border_1().border_color(con_alfa(argb(0xFFFF_FFFF), 0.18))).child(texto))
    });
    let dentro = div().absolute().inset_0().rounded(px(10.0)).overflow_hidden().child(comun::portada(e, 34.0, 10.0));
    div()
        .relative()
        .w(px(244.0))
        .h(px(416.0))
        .flex_none()
        .rounded(px(10.0))
        .bg(tema.panel)
        .shadow(vec![sombra])
        .child(dentro)
        .children(leido)
        .child(borde(tema, 10.0))
}

/// Fila de la ficha (`_LibraryDetailLine`): icono, etiqueta y valor.
fn linea(etiqueta: &'static str, valor: String, estado: EstadoBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let largo = etiqueta == "Notas" && (valor.chars().count() > 120 || valor.contains('\n'));
    let valor: AnyElement = match etiqueta {
        "Estado" => selector_estado(estado, cx).into_any_element(),
        "Notas" if largo => notas_largas(valor, tema, cx).into_any_element(),
        _ => Texto::new(if valor.is_empty() { "-".into() } else { valor }, tema.texto_fuerte)
            .tam(14.0)
            .peso(700)
            .max_lineas(2)
            .seleccionable(etiqueta)
            .into_any_element(),
    };
    linea_con(etiqueta, valor, tema)
}

/// La fila con su icono y etiqueta, y el valor ya hecho.
pub(super) fn linea_con(etiqueta: &'static str, valor: AnyElement, tema: &Tema) -> Div {
    div()
        .relative()
        .px(px(10.0))
        .py(px(8.0))
        .flex()
        .items_start()
        .rounded(px(8.0))
        .bg(tema.panel)
        .child(borde(tema, 8.0))
        .child(Icono::new(comun::icono_campo(etiqueta), tema.acento).tam(17.0))
        .child(div().w(px(10.0)).flex_none())
        .child(comun::flexible(1.0).child(Texto::new(etiqueta, tema.texto_suave).tam(13.0).peso(700)))
        .child(div().w(px(14.0)).flex_none())
        .child(comun::flexible(2.0).child(valor))
}

/// Las notas largas: tres líneas y «Leer notas completas».
fn notas_largas(valor: String, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let enlace = Texto::new("Leer notas completas", tema.acento).tam(13.0).peso(700).subrayado();
    div()
        .id("leer-notas")
        .flex()
        .flex_col()
        .cursor_pointer()
        .child(Texto::new(valor, tema.texto_fuerte).tam(14.0).peso(700).max_lineas(3).seleccionable("notas-resumidas"))
        .child(div().h(px(5.0)))
        .child(enlace)
        .on_click(cx.listener(|p, _, _, cx| p.ver_notas_ficha(true, cx)))
}

/// Pastilla del estado con la flecha, que abre el menú de estados.
fn selector_estado(estado: EstadoBiblioteca, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let (fondo, tinta) = match estado {
        EstadoBiblioteca::Pendiente => (0xFFEC_EFF3, 0xFF68_7384),
        EstadoBiblioteca::EnCurso => (0xFFE4_EFDF, 0xFF52_6A45),
        EstadoBiblioteca::Completado => (0xFFDC_ECCF, 0xFF4E_703B),
    };
    let medida = todo_ui_kit::menu::Medida::default();
    let capa = medida.capa();
    let pastilla = div()
        .id("estado-ficha")
        .relative()
        .px(px(10.0))
        .py(px(1.0))
        .flex()
        .items_center()
        .rounded_full()
        .bg(argb(fondo))
        .cursor_pointer()
        .child(Texto::new(textos::estado_singular(Some(estado)), argb(tinta)).tam(13.0).alto(1.2).peso(700))
        .child(div().w(px(4.0)))
        .child(Icono::new(i::KEYBOARD_ARROW_DOWN_ROUNDED, argb(tinta)).tam(16.0))
        .child(capa)
        .on_click(cx.listener(move |p, _, _, cx| p.abrir_menu_estado(medida.ancla(), cx)));
    div().flex().child(pastilla)
}

impl PantallaBiblioteca {
    pub(super) fn abrir_ficha(&mut self, id: &str, ids: Rc<[String]>, window: &mut Window, cx: &mut Context<Self>) {
        self.ficha = Some(Ficha::nueva(id, ids, &self.datos.read(cx).espacio));
        window.focus(&self.foco_ficha, cx);
        cx.notify();
    }

    pub(super) fn cerrar_ficha(&mut self, cx: &mut Context<Self>) {
        self.ficha = None;
        cx.notify();
    }

    pub(super) fn mover_ficha(&mut self, delta: isize, ciclico: bool, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        if let Some(f) = &mut self.ficha {
            f.mover(delta, ciclico, &datos.read(cx).espacio);
        }
        cx.notify();
    }

    pub(super) fn con_ficha(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Ficha)) {
        if let Some(f) = &mut self.ficha {
            cambio(f);
        }
        cx.notify();
    }

    pub(super) fn poner_pestana_ficha(&mut self, pestana: usize, cx: &mut Context<Self>) {
        self.con_ficha(cx, |f| {
            if f.pestana != pestana {
                f.vista_estadisticas = 0;
            }
            f.pestana = pestana;
        });
    }

    pub(super) fn ver_notas_ficha(&mut self, ver: bool, cx: &mut Context<Self>) {
        self.con_ficha(cx, |f| f.notas = ver);
    }

    pub(super) fn abrir_menu_estado(&mut self, ancla: Ancla, cx: &mut Context<Self>) {
        self.con_ficha(cx, |f| f.menu_estado = Some(ancla));
    }

    /// Cambia el estado de una obra; al completarla avisa con «Deshacer»
    /// (`_completeLibraryItem`).
    pub(super) fn cambiar_estado(&mut self, id: &str, estado: EstadoBiblioteca, window: &mut Window, cx: &mut Context<Self>) {
        let mut anterior = None;
        self.cambiar(cx, |e| anterior = e.poner_estado_obra(id, estado, None));
        if let (Some(anterior), EstadoBiblioteca::Completado) = (anterior, estado) {
            let titulo = self.datos.read(cx).espacio.obra(id).map(|e| e.titulo.clone()).unwrap_or_default();
            let obra = id.to_owned();
            let deshacer = Rc::new(move |e: &mut Espacio| {
                e.poner_estado_obra(&obra, anterior, None);
            });
            self.avisar_con_deshacer(format!("“{titulo}” marcado como completado."), deshacer, cx);
            self.valorar_si_falta(id, window, cx);
        }
        self.con_ficha(cx, |f| f.menu_estado = None);
    }
}

/// Menú de estados bajo la pastilla y el diálogo de las notas completas.
pub fn capas(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(f) = p.ficha.as_ref() else { return Vec::new() };
    let Some(e) = p.datos.read(cx).espacio.obra(f.id()) else { return Vec::new() };
    let mut capas: Vec<AnyElement> = dialogo(p, window, cx).into_iter().collect();
    let yo = cx.weak_entity();
    capas.extend(f.menu_estado.map(|ancla| menu_estado(e, ancla, cx)));
    capas.extend(super::ficha_citas::capas(&f.citas, window, cx));
    capas.extend(super::ficha_logros::capas(&f.logros, window, cx));
    if f.notas {
        let tema = Tema::actual(cx);
        let nota = e.ficha.note.clone().unwrap_or_default();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |p, cx| p.ver_notas_ficha(false, cx));
        };
        let cerrar = Rc::new(cerrar);
        let boton = {
            let cerrar = cerrar.clone();
            todo_ui_kit::boton::contorno("cerrar-notas", &tema)
                .child(todo_ui_kit::boton::etiqueta("Cerrar", tema.texto_fuerte))
                .on_click(move |_, w, cx| cerrar(w, cx))
        };
        let texto = div().w(px(560.0)).child(dialogo::texto(nota, &tema).seleccionable("notas-completas"));
        capas.push(Dialogo::new("Notas", texto, move |w, cx| cerrar(w, cx)).accion(boton).prioridad(PRIORIDAD + 2).into_any_element());
    }
    capas
}

/// Pendiente, En curso y Completado, con la marca en el actual.
fn menu_estado(e: &ElementoBiblioteca, ancla: Ancla, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let yo = cx.weak_entity();
    let opciones = [EstadoBiblioteca::Pendiente, EstadoBiblioteca::EnCurso, EstadoBiblioteca::Completado].map(|s| {
        let (yo, id) = (yo.clone(), e.id.clone());
        Opcion::new(textos::estado_singular(Some(s)), move |window, cx| {
            let _ = yo.update(cx, |p, cx| p.cambiar_estado(&id, s, window, cx));
        })
        .marcada(s == e.estado)
    });
    let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
        let _ = yo.update(cx, |p, cx| p.con_ficha(cx, |f| f.menu_estado = None));
    };
    let alto = match ancla {
        Ancla::Boton(b) => f32::from(b.size.height),
        Ancla::Raton(_) => 0.0,
    };
    Menu::new(opciones.into(), ancla, cerrar).desplazado(alto + 2.0, None).sobre(PRIORIDAD + 2).into_any_element()
}

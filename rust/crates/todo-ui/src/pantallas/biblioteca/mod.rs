//! Pantalla Biblioteca (`library_page.dart`).
//!
//! - `cabecera`: título y acciones, pestañas y pastillas de estado.
//! - `barra`: chips de tipo a la izquierda y, en la misma fila, universos,
//!   sagas, búsqueda, orden y vista (`_LibraryToolbarRow`).
//! - `portadas`: rejilla de portadas y su tarjeta.
//! - `lateral`: Recientes, Años y Totales.
//! - `comun`: icono y color de cada tipo, portada y miniatura.
//! - `colecciones`: la pestaña Colecciones, sus sagas y sus obras.

mod acciones;
mod anual;
mod barra;
mod cabecera;
mod citas_cabecera;
mod club;
pub(crate) mod colecciones;
pub(crate) use colecciones::catalogo as catalogo_colecciones;
mod columnas;
mod comun;
mod editor;
mod ficha_citas;
mod ficha_estadisticas;
pub(crate) mod ficha_logros;
mod ficha_pie;
mod ficha_ui;
mod graficas;
mod lateral;
mod lista_tipo;
mod portadas;
mod steam;
mod wiki;
mod wrapped;

use std::collections::HashMap;

use chrono::Datelike;
use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Entity, FocusHandle, MouseButton, MouseDownEvent, Window};
use todo_aplicacion::biblioteca::Filtros;
use todo_aplicacion::Espacio;
use todo_dominio::enumerados::{EstadoBiblioteca, Seccion, TipoBiblioteca};
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::{Ancla, Medida};
use todo_ui_kit::Tema;

use crate::datos::Datos;

/// Pestañas de Biblioteca (`LibraryAreaView`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Biblioteca,
    Propositos,
    Colecciones,
}

impl Area {
    pub const TODAS: [Area; 3] = [Area::Biblioteca, Area::Propositos, Area::Colecciones];

    pub fn id(self) -> &'static str {
        match self {
            Self::Biblioteca => "library",
            Self::Propositos => "goals",
            Self::Colecciones => "collections",
        }
    }

    pub fn texto(self) -> &'static str {
        match self {
            Self::Biblioteca => "Biblioteca",
            Self::Propositos => "Propósitos",
            Self::Colecciones => "Colecciones",
        }
    }

    fn de_id(id: &str) -> Option<Self> {
        Self::TODAS.into_iter().find(|a| a.id() == id)
    }
}

/// Vista de «Todas»: columnas por tipo o rejilla de portadas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    Columnas,
    Portadas,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuBiblioteca {
    Universo,
    Saga,
    Orden,
}

/// Aviso de abajo; con «Deshacer», la obra y su estado anterior.
struct AvisoBiblioteca {
    texto: String,
    numero: u32,
    deshacer: Option<Deshacer>,
}

/// Lo que devuelve el «Deshacer» de un aviso.
type Deshacer = std::rc::Rc<dyn Fn(&mut Espacio)>;

pub struct PantallaBiblioteca {
    datos: Entity<Datos>,
    area: Area,
    /// Filtros de Biblioteca (0) y de Propósitos (1).
    filtros: [Filtros; 2],
    /// Universo y saga del panel de un tipo (`_LibraryFilteredTypePanel`),
    /// aparte de los de «Todas».
    filtros_tipo: [Filtros; 2],
    modos: [Modo; 2],
    /// Búsquedas de «Todas» y de un tipo, en Biblioteca y en Propósitos.
    busquedas: [Entity<Campo>; 4],
    menu: Option<(MenuBiblioteca, Ancla)>,
    /// Logros guardados de cada juego (desbloqueados, total).
    logros: HashMap<String, (usize, usize)>,
    ver_recientes: bool,
    ver_anios: bool,
    aviso: Option<AvisoBiblioteca>,
    ficha: Option<ficha_ui::Ficha>,
    /// Menú del botón derecho sobre una obra o sobre el espacio libre.
    menu_contextual: Option<(acciones::MenuContextual, Ancla)>,
    /// Portada bajo el ratón y la última que lo dejó (para animar el realce).
    sobre: (Option<String>, Option<String>),
    /// Obra que se va a borrar (falta confirmarlo).
    borrar: Option<String>,
    valorar: Option<acciones::Valorar>,
    editor: Option<Entity<editor::EditorObra>>,
    /// Tipo de la lista entera abierta desde «Ver los N…».
    lista_tipo: Option<TipoBiblioteca>,
    /// «Citas de tus libros», si está abierto.
    citas_cabecera: Option<citas_cabecera::CitasCabecera>,
    /// «Tu año de lectura», si está abierto.
    anual: Option<anual::EstadoAnual>,
    colecciones: colecciones::EstadoColecciones,
    /// Club de lectura, si está abierto.
    club: Option<club::EstadoClub>,
    /// «Wrapped» o un Wrapped abierto.
    wrapped: Option<wrapped::EstadoWrapped>,
    foco_ficha: FocusHandle,
    /// Hueco de los controles de la derecha de la barra y de la rejilla.
    medida_barra: Medida,
    medida_rejilla: Medida,
    /// Logros de Steam actualizándose.
    actualizando: Option<steam::Actualizando>,
    /// Elegir la wiki de Obsidian de la ficha abierta.
    elegir_wiki: Option<Entity<wiki::ElegirWiki>>,
}

/// Filtros de Biblioteca y Propósitos y el área, como se dejaron.
fn vista_guardada(espacio: &Espacio) -> ([Filtros; 2], Area) {
    let anio = espacio.ahora().year();
    let texto = |clave: &str| espacio.biblioteca_vista(clave).map(str::to_owned);
    let estado = texto("libraryStatusView").map_or(EstadoBiblioteca::Completado, |t| EstadoBiblioteca::desde_texto(&t));
    let biblioteca = Filtros {
        tipo: texto("libraryTypeView").map(|t| TipoBiblioteca::desde_texto(&t)),
        // «Completados» era el valor inicial de siempre: se abre en «Todo».
        estado: (estado != EstadoBiblioteca::Completado).then_some(estado),
        anio,
        ..Filtros::default()
    };
    let propositos = Filtros { anio, propositos: true, ..Filtros::default() };
    let area = texto("libraryAreaView").and_then(|t| Area::de_id(&t)).unwrap_or(Area::Biblioteca);
    ([biblioteca, propositos], area)
}

impl PantallaBiblioteca {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let busquedas = [0, 1, 2, 3].map(|_| buscador(window, cx));
        let espacio = &datos.read(cx).espacio;
        let (filtros, area) = vista_guardada(espacio);
        Self {
            logros: logros_guardados(espacio),
            colecciones: colecciones::EstadoColecciones::new(&datos, window, cx),
            datos,
            area,
            filtros,
            filtros_tipo: [Filtros::default(), Filtros::default()],
            modos: [Modo::Portadas; 2],
            busquedas,
            menu: None,
            ver_recientes: false,
            ver_anios: false,
            aviso: None,
            ficha: None,
            menu_contextual: None,
            sobre: (None, None),
            borrar: None,
            valorar: None,
            editor: None,
            lista_tipo: None,
            citas_cabecera: None,
            anual: None,
            club: None,
            wrapped: None,
            foco_ficha: cx.focus_handle(),
            medida_barra: Medida::default(),
            medida_rejilla: Medida::default(),
            actualizando: None,
            elegir_wiki: None,
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// Guarda una preferencia de la vista (`setLibrary…View`).
    fn guardar_vista(&mut self, clave: &'static str, valor: Option<&'static str>, cx: &mut Context<Self>) {
        if self.datos.read(cx).espacio.biblioteca_vista(clave) == valor {
            return;
        }
        self.cambiar(cx, |e| {
            e.poner_biblioteca_vista(clave, valor);
        });
    }

    fn propositos(&self) -> bool {
        self.area == Area::Propositos
    }

    /// Índice de los filtros de la pestaña actual.
    fn cual(&self) -> usize {
        usize::from(self.propositos())
    }

    /// Búsqueda de la vista actual.
    fn indice_busqueda(&self) -> usize {
        self.cual() * 2 + usize::from(self.filtros[self.cual()].tipo.is_some())
    }

    /// Filtros de la vista actual (con un tipo, su universo y su saga).
    fn filtros(&self, cx: &Context<Self>) -> Filtros {
        let mut f = self.filtros[self.cual()].clone();
        if f.tipo.is_some() {
            let propios = &self.filtros_tipo[self.cual()];
            f.universo.clone_from(&propios.universo);
            f.saga.clone_from(&propios.saga);
        }
        f.busqueda = self.busquedas[self.indice_busqueda()].read(cx).texto().to_owned();
        f
    }

    /// Donde se guardan el universo y la saga de la vista actual.
    fn filtro_nombres(&mut self) -> &mut Filtros {
        let cual = self.cual();
        if self.filtros[cual].tipo.is_some() {
            &mut self.filtros_tipo[cual]
        } else {
            &mut self.filtros[cual]
        }
    }

    pub(super) fn poner_area(&mut self, area: Area, cx: &mut Context<Self>) {
        self.area = area;
        self.menu = None;
        self.menu_contextual = None;
        self.guardar_vista("libraryAreaView", Some(area.id()), cx);
        cx.notify();
    }

    pub(super) fn poner_estado(&mut self, estado: Option<EstadoBiblioteca>, cx: &mut Context<Self>) {
        let cual = self.cual();
        self.filtros[cual].estado = estado;
        if !self.propositos() {
            if let Some(s) = estado {
                self.guardar_vista("libraryStatusView", Some(s.texto()), cx);
            }
            let anios = self.datos.read(cx).espacio.biblioteca_anios(false);
            if estado == Some(EstadoBiblioteca::Completado) && !anios.contains(&self.filtros[0].anio) {
                self.filtros[0].anio = self.datos.read(cx).espacio.ahora().year();
            }
        }
        cx.notify();
    }

    pub(super) fn poner_tipo(&mut self, tipo: Option<TipoBiblioteca>, cx: &mut Context<Self>) {
        let cual = self.cual();
        self.filtros[cual].tipo = tipo;
        if !self.propositos() {
            self.guardar_vista("libraryTypeView", tipo.map(TipoBiblioteca::texto), cx);
        }
        cx.notify();
    }

    pub(super) fn poner_anio(&mut self, anio: i32, cx: &mut Context<Self>) {
        let cual = self.cual();
        self.filtros[cual].anio = anio;
        cx.notify();
    }

    pub(super) fn abrir_menu(&mut self, menu: MenuBiblioteca, ancla: Ancla, cx: &mut Context<Self>) {
        self.menu = Some((menu, ancla));
        cx.notify();
    }

    pub(super) fn cerrar_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    /// `SnackBar` de 4 segundos.
    pub(super) fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        self.poner_aviso(texto.into(), None, cx);
    }

    /// Aviso con «Deshacer», que vuelve la obra a su estado anterior.
    pub(super) fn avisar_con_deshacer(&mut self, texto: String, deshacer: Deshacer, cx: &mut Context<Self>) {
        self.poner_aviso(texto, Some(deshacer), cx);
    }

    fn poner_aviso(&mut self, texto: String, deshacer: Option<Deshacer>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |a| a.numero + 1);
        self.aviso = Some(AvisoBiblioteca { texto, numero, deshacer });
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|a| a.numero == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn dibujar_aviso(&self, cx: &Context<Self>) -> Option<Aviso> {
        let a = self.aviso.as_ref()?;
        let aviso = Aviso::new(a.texto.clone());
        let Some(deshacer) = a.deshacer.clone() else { return Some(aviso) };
        let yo = cx.weak_entity();
        Some(aviso.accion("Deshacer", move |_, cx| {
            let _ = yo.update(cx, |p, cx| {
                p.aviso = None;
                p.cambiar(cx, |e| deshacer(e));
            });
        }))
    }

    /// % de logros de un juego (-1 sin datos), para ordenar.
    fn porcentaje_logros(&self, id: &str) -> f64 {
        self.logros.get(id).filter(|(_, t)| *t > 0).map_or(-1.0, |(h, t)| *h as f64 * 100.0 / *t as f64)
    }

    fn cuerpo(&mut self, tema: &Tema, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.area == Area::Colecciones {
            return colecciones::vista(self, tema, window, cx);
        }
        let columnas = self.filtros[self.cual()].tipo.is_none() && self.modos[self.cual()] == Modo::Columnas;
        let vista = if columnas { columnas::columnas(self, tema, cx) } else { portadas::rejilla(self, tema, cx) };
        let obras = div()
            .id("espacio-obras-biblioteca")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(vista)
            .on_mouse_down(MouseButton::Right, cx.listener(|p, evento: &MouseDownEvent, _, cx| {
                p.abrir_menu_contextual(acciones::MenuContextual::Anadir, evento.position, cx);
            }));
        let principal = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(barra::barra(self, tema, window, cx))
            .child(div().h(px(12.0)).flex_none())
            // Sin mínimo de contenido: la rejilla se reparte según este hueco.
            .child(obras);
        let lateral = div().id("lateral-biblioteca").w(px(330.0)).flex_none().h_full().overflow_y_scroll().child(lateral::panel(self, tema, cx));
        div().size_full().flex().child(principal).child(div().w(px(18.0)).flex_none()).child(lateral).into_any_element()
    }
}

impl Render for PantallaBiblioteca {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !cx.has_active_drag() {
            if let Some(d) = &mut self.colecciones.detalle {
                d.arrastre = None;
            }
        }
        let tema = Tema::actual(cx);
        let areas: Vec<Area> = self.datos.read(cx).espacio.pestanas_visibles(Seccion::Biblioteca).into_iter().filter_map(Area::de_id).collect();
        if !areas.contains(&self.area) {
            self.area = areas.first().copied().unwrap_or(Area::Biblioteca);
        }
        let estados = (self.area != Area::Colecciones).then(|| div().pt(px(12.0)).child(cabecera::estados(self, &tema, cx)));
        let menu = self.menu.clone().and_then(|(m, ancla)| barra::menu(self, &m, ancla, cx));
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera::cabecera(self, &tema, cx))
            .child(div().h(px(6.0)).flex_none())
            .child(cabecera::pestanas(self.area, &areas, &tema, cx))
            .children(estados)
            .child(div().h(px(14.0)).flex_none())
            .child(div().flex_1().min_h_0().child(self.cuerpo(&tema, window, cx)))
            .children(menu)
            .children(lista_tipo::dialogo(self, window, cx))
            .children(citas_cabecera::capas(self, window, cx))
            .children(anual::capas(self, window, cx))
            .children(colecciones::capas(self, window, cx))
            .children(club::capas(self, window, cx))
            .children(wrapped::capas(self, window, cx))
            .children(ficha_ui::capas(self, window, cx))
            .children(acciones::capas(self, window, cx))
            .children(self.elegir_wiki.clone())
            .children(self.editor.clone())
            .children(self.dibujar_aviso(cx))
    }
}

fn buscador(window: &mut Window, cx: &mut Context<PantallaBiblioteca>) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let campo = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx));
    cx.subscribe(&campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    campo
}

/// Logros guardados por Flutter de los juegos con enlace a Steam.
fn logros_guardados(espacio: &Espacio) -> HashMap<String, (usize, usize)> {
    let juegos = espacio.estado.biblioteca.iter().filter(|e| e.tipo == TipoBiblioteca::Juego);
    juegos.filter_map(|e| Some((e.id.clone(), todo_almacen::steam::logros(e.enlace.as_deref()?)?))).collect()
}

//! Pestaña Compras de Hogar (`shopping_page.dart`), solo como lista de
//! deseos: sin seguimiento de precios ni avisos.
//!
//! - `mod`: estado, filtros y lo que se dibuja encima.
//! - `rejilla`: tarjetas de artículos y de carpetas.
//! - `ficha`: la ficha, los menús y confirmar el borrado.
//! - `editor`: «Añadir a compras» y «Editar compra».
//!
//! Las imágenes de Flutter se leen de `Documents\Todo\shopping`; las
//! nuevas van a `Documents\Todo-rust\shopping`.

mod editor;
mod ficha;
mod rejilla;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Div, Entity, Pixels, Point, Stateful, UniformListScrollHandle, Window};
use todo_almacen::imagenes;
use todo_aplicacion::compras::{Casilla, FiltroCompras, Vista, TODAS};
use todo_aplicacion::Espacio;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::{Ancla, Medida};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::visor::Visor;
use todo_ui_kit::{boton, iconos as i, marco, pastilla, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use editor::EditorCompra;

pub const SECCION: &str = "shopping";

/// Menú contextual abierto: el de un artículo o el de una carpeta.
#[derive(Clone, Debug, PartialEq)]
enum MenuCompra {
    Articulo(String),
    Carpeta(String, String),
}

pub struct PantallaCompras {
    datos: Entity<Datos>,
    busqueda: Entity<Campo>,
    categoria: String,
    subcategoria: String,
    vista: Vista,
    prioritarias: bool,
    /// Carpeta abierta (categoría y subcategoría).
    carpeta: Option<(String, String)>,
    rejilla: UniformListScrollHandle,
    medida: Medida,
    ficha: Option<String>,
    visor: Visor,
    boton_mas: Medida,
    menu_ficha: bool,
    menu: Option<(MenuCompra, Ancla)>,
    /// Compra por borrar y si se cierra la ficha al hacerlo.
    borrar: Option<(String, bool)>,
    editor: Option<Entity<EditorCompra>>,
    aviso: Option<(String, u32)>,
}

impl PantallaCompras {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar en compras").pista("Producto, categoría, tienda o nota…"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self {
            datos,
            busqueda,
            categoria: TODAS.into(),
            subcategoria: TODAS.into(),
            vista: Vista::Pendientes,
            prioritarias: false,
            carpeta: None,
            rejilla: UniformListScrollHandle::new(),
            medida: Medida::default(),
            ficha: None,
            visor: Visor::default(),
            boton_mas: Medida::default(),
            menu_ficha: false,
            menu: None,
            borrar: None,
            editor: None,
            aviso: None,
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// `SnackBar` de 4 segundos.
    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// La categoría y la subcategoría vuelven a «Todas» si ya no existen.
    fn ajustar_filtros(&mut self, cx: &App) {
        let espacio = &self.datos.read(cx).espacio;
        if !espacio.categorias_compras().contains(&self.categoria) {
            self.categoria = TODAS.into();
        }
        if !espacio.subcategorias_compras(&self.categoria).contains(&self.subcategoria) {
            self.subcategoria = TODAS.into();
        }
    }

    fn filtro(&self, cx: &App) -> FiltroCompras {
        FiltroCompras {
            consulta: self.busqueda.read(cx).texto().to_owned(),
            categoria: self.categoria.clone(),
            subcategoria: self.subcategoria.clone(),
            vista: self.vista,
            prioritarias: self.prioritarias,
        }
    }

    /// Lo que se ve en la rejilla: las casillas, o los de la carpeta abierta.
    fn casillas(&self, cx: &App) -> Vec<Casilla> {
        let filtro = self.filtro(cx);
        let espacio = &self.datos.read(cx).espacio;
        let lista = espacio.compras_filtradas(&filtro);
        match &self.carpeta {
            Some(c) => lista.iter().filter(|a| a.agrupado && &a.carpeta() == c).map(|a| Casilla::Articulo(a.id.clone())).collect(),
            None => espacio.casillas_compras(&lista),
        }
    }

    pub fn abrir_editor(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorCompra::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&editor, |p, _, aviso: &editor::AvisoEditor, cx| p.avisar(aviso.0.clone(), cx)).detach();
        self.editor = Some(editor);
        cx.notify();
    }

    fn abrir_ficha(&mut self, id: &str, cx: &mut Context<Self>) {
        self.ficha = Some(id.to_owned());
        self.visor = Visor::default();
        cx.notify();
    }

    fn cerrar_ficha(&mut self, cx: &mut Context<Self>) {
        self.ficha = None;
        self.menu_ficha = false;
        cx.notify();
    }

    fn abrir_menu(&mut self, menu: MenuCompra, raton: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = Some((menu, Ancla::Raton(raton)));
        cx.notify();
    }

    fn desagrupar(&mut self, categoria: &str, subcategoria: &str, cx: &mut Context<Self>) {
        self.cambiar(cx, |e| e.agrupar_compras(categoria, subcategoria, false));
        self.carpeta = None;
        cx.notify();
    }

    /// `deleteShoppingItem` y sus imágenes de la carpeta nueva.
    fn borrar_confirmado(&mut self, cx: &mut Context<Self>) {
        let Some((id, cerrar)) = self.borrar.take() else { return };
        let mut rutas = Vec::new();
        self.cambiar(cx, |e| rutas = e.borrar_compra(&id));
        rutas.iter().for_each(|r| imagenes::borrar(SECCION, r));
        if cerrar {
            self.cerrar_ficha(cx);
        }
        cx.notify();
    }
}

impl Render for PantallaCompras {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        self.ajustar_filtros(cx);
        let casillas = self.casillas(cx);
        let cuerpo = if casillas.is_empty() {
            let hay = self.datos.read(cx).espacio.compras_activas().next().is_some();
            rejilla::vacio(hay, &tema, cx).into_any_element()
        } else {
            rejilla::rejilla(self, casillas.len(), window, cx).into_any_element()
        };
        let subcategorias = (self.categoria != TODAS).then(|| subcategorias(self, &tema, cx)).flatten();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_none().child(marco::con_etiqueta(&tema, &self.busqueda, Some(i::SEARCH_ROUNDED), window, cx)))
            .child(hueco(10.0))
            .child(estados(self, &tema, cx))
            .child(hueco(10.0))
            .child(categorias(self, &tema, cx))
            .children(subcategorias.map(|s| div().flex_none().pt(px(7.0)).child(s)))
            .child(hueco(22.0))
            .children(self.carpeta.clone().map(|c| cabecera_carpeta(self, &c, casillas.len(), &tema, cx)))
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(self.ficha.clone().and_then(|id| ficha::dialogo(self, &id, &tema, window, cx)))
            .children(ficha::menu_ficha(self, cx))
            .children(ficha::menu_contextual(self, cx))
            .children(self.borrar.clone().and_then(|(id, _)| ficha::confirmacion(self, &id, &tema, cx)))
            .children(self.editor.clone())
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

fn fila_de_pildoras(id: &'static str) -> Stateful<Div> {
    div().id(id).h(px(40.0)).flex_none().flex().items_center().gap(px(7.0)).overflow_x_scroll()
}

/// «Pendientes», «Todos» y «Comprados» con su número, y «Prioritarias».
fn estados(p: &PantallaCompras, tema: &Tema, cx: &Context<PantallaCompras>) -> Stateful<Div> {
    let espacio = &p.datos.read(cx).espacio;
    let total = espacio.compras_activas().count();
    let pendientes = espacio.compras_pendientes();
    let pildoras = Vista::TODAS.into_iter().map(|v| {
        let cuantos = match v {
            Vista::Pendientes => pendientes,
            Vista::Todos => total,
            Vista::Comprados => total - pendientes,
        };
        pastilla::filtro(format!("compras-{}", v.texto()), format!("{} ({cuantos})", v.texto()), None, p.vista == v, tema).on_click(cx.listener(
            move |p, _, _, cx| {
                p.vista = v;
                cx.notify();
            },
        ))
    });
    let prioritarias =
        pastilla::filtro("compras-prioritarias", "Prioritarias", Some(i::STAR_OUTLINE_ROUNDED), p.prioritarias, tema).on_click(cx.listener(|p, _, _, cx| {
            p.prioritarias = !p.prioritarias;
            cx.notify();
        }));
    fila_de_pildoras("compras-estados").children(pildoras).child(prioritarias)
}

/// «Todas las categorías (n)» y una por categoría.
fn categorias(p: &PantallaCompras, tema: &Tema, cx: &Context<PantallaCompras>) -> Stateful<Div> {
    let espacio = &p.datos.read(cx).espacio;
    let total = espacio.compras_activas().count();
    let mut lista = vec![(TODAS.to_owned(), format!("Todas las categorías ({total})"))];
    for c in espacio.categorias_compras() {
        let cuantos = espacio.compras_activas().filter(|a| a.categoria == c).count();
        lista.push((c.clone(), format!("{c} ({cuantos})")));
    }
    let pildoras = lista.into_iter().map(|(valor, texto)| {
        pastilla::filtro(format!("compras-cat-{valor}"), texto, None, p.categoria == valor, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.categoria = valor.clone();
            p.subcategoria = TODAS.into();
            p.carpeta = None;
            cx.notify();
        }))
    });
    fila_de_pildoras("compras-categorias").children(pildoras)
}

/// Subcategorías de la categoría elegida, si las hay.
fn subcategorias(p: &PantallaCompras, tema: &Tema, cx: &Context<PantallaCompras>) -> Option<Stateful<Div>> {
    let lista = p.datos.read(cx).espacio.subcategorias_compras(&p.categoria);
    if lista.is_empty() {
        return None;
    }
    let valores = std::iter::once(TODAS.to_owned()).chain(lista);
    let pildoras = valores.map(|valor| {
        let texto = if valor == TODAS { "Todas las subcategorías".to_owned() } else { valor.clone() };
        pastilla::filtro(format!("compras-sub-{valor}"), texto, None, p.subcategoria == valor, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.subcategoria = valor.clone();
            p.carpeta = None;
            cx.notify();
        }))
    });
    Some(fila_de_pildoras("compras-subcategorias").children(pildoras))
}

/// «Todas las compras», el nombre de la carpeta y «Desagrupar carpeta».
fn cabecera_carpeta(_: &PantallaCompras, (categoria, sub): &(String, String), cuantos: usize, tema: &Tema, cx: &Context<PantallaCompras>) -> Div {
    let volver = boton::texto_con_icono("compras-volver", i::ARROW_BACK_ROUNDED, "Todas las compras", tema).on_click(cx.listener(|p, _, _, cx| {
        p.carpeta = None;
        cx.notify();
    }));
    let nombre = if sub.is_empty() { categoria.clone() } else { sub.clone() };
    let titulo = div().flex_1().min_w_0().child(Texto::new(format!("{nombre} ({cuantos})"), tema.texto_fuerte).peso(700).una_linea());
    let (c, s) = (categoria.clone(), sub.clone());
    let desagrupar =
        boton::de_icono("compras-desagrupar", i::FOLDER_OFF_OUTLINED, tema.m3_variante).on_click(cx.listener(move |p, _, _, cx| p.desagrupar(&c, &s, cx)));
    div().flex_none().pb(px(10.0)).flex().items_center().child(volver).child(div().w(px(8.0))).child(titulo).child(desagrupar)
}

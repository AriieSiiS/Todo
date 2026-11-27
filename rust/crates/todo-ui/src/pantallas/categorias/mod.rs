//! Pantalla Categorías (`categories_page.dart`).
//!
//! - `tarjeta`: tarjeta de la rejilla con sus cifras.
//! - `detalle`: panel de la derecha (tareas, rutinas y proyectos).
//!
//! «Nueva categoría» y «Editar» abren `editores::categoria`.
//!
//! Con la ventana ancha (1260 o más) el detalle va a la derecha; si no,
//! debajo de la rejilla.

mod detalle;
mod tarjeta;

use gpui_kit::{div, prelude::*, px, Context, Entity, Window};
use todo_aplicacion::busqueda;
use todo_aplicacion::Espacio;
use todo_dominio::organizacion::Categoria;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::superficie::superficie;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, pagina, Tema};

use crate::componentes::rejilla::{self, ConRejilla, Rejilla};
use crate::datos::Datos;
use crate::editores::categoria::EditorCategoria;
use crate::editores::tarea::{Apertura, EditorTarea};
use crate::editores::Cerrar;

const ANCHO_AMPLIO: f32 = 1260.0;
const ANCHO_DETALLE: f32 = 452.0;

pub struct PantallaCategorias {
    datos: Entity<Datos>,
    busqueda: Entity<Campo>,
    elegida: Option<String>,
    /// «Ver todas las rutinas» de la categoría que se ve (se pliega al cambiar).
    rutinas_abiertas: Option<String>,
    menu: Option<Ancla>,
    borrar: Option<String>,
    rejilla: Rejilla,
    editor_tarea: Option<Entity<EditorTarea>>,
    editor_categoria: Option<Entity<EditorCategoria>>,
}

impl ConRejilla for PantallaCategorias {
    fn rejilla(&mut self) -> &mut Rejilla {
        &mut self.rejilla
    }

    fn ordenar(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        self.cambiar(cx, |e| e.ordenar_categorias(&ids));
    }

    /// `onDragStarted`: fija la categoría que se estaba viendo.
    fn al_empezar(&mut self, _: &str, cx: &mut Context<Self>) {
        self.elegida = self.vista_elegida(cx);
    }
}

impl PantallaCategorias {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar categorías").pista("Casa, trabajo, salud…"));
        cx.subscribe(&busqueda, |_, _, ev: &EventoCampo, cx| {
            if *ev == EventoCampo::Cambio {
                cx.notify();
            }
        })
        .detach();
        Self {
            datos,
            busqueda,
            elegida: None,
            rutinas_abiertas: None,
            menu: None,
            borrar: None,
            rejilla: Rejilla::new(2, 190.0, 0.0),
            editor_tarea: None,
            editor_categoria: None,
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// Categorías que pasan la búsqueda, en su orden.
    fn categorias(&self, cx: &Context<Self>) -> Vec<String> {
        let consulta = self.busqueda.read(cx).texto().to_owned();
        let espacio = &self.datos.read(cx).espacio;
        espacio.estado.categorias.iter().filter(|c| busqueda::coincide(&c.nombre, &consulta)).map(|c| c.id.clone()).collect()
    }

    /// `_resolveSelectedCategory`: la elegida si sigue a la vista; si no, la primera.
    fn vista_elegida(&self, cx: &Context<Self>) -> Option<String> {
        let ids = self.categorias(cx);
        self.elegida.clone().filter(|e| ids.contains(e)).or_else(|| ids.first().cloned())
    }

    fn elegir(&mut self, id: &str, cx: &mut Context<Self>) {
        self.elegida = Some(id.to_owned());
        cx.notify();
    }

    fn abrir_tarea(&mut self, apertura: Apertura, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorTarea::new(datos, apertura, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor_tarea = None;
            cx.notify();
        })
        .detach();
        self.editor_tarea = Some(editor);
        cx.notify();
    }

    /// `showCategoryEditor`: nueva (`None`) o la que se edita.
    fn abrir_categoria(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorCategoria::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor_categoria = None;
            cx.notify();
        })
        .detach();
        self.editor_categoria = Some(editor);
        cx.notify();
    }

    fn confirmar_borrado(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.borrar.take() {
            self.cambiar(cx, |e| e.borrar_categoria(&id));
            self.elegida = None;
        }
        cx.notify();
    }
}

impl Render for PantallaCategorias {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ids = self.categorias(cx);
        let elegida = self.vista_elegida(cx);
        if self.rutinas_abiertas.is_some() && self.rutinas_abiertas != elegida {
            self.rutinas_abiertas = None;
        }
        let amplia = f32::from(window.viewport_size().width) >= ANCHO_AMPLIO;
        let cuerpo = if ids.is_empty() {
            vacia(&tema).into_any_element()
        } else {
            self.cuerpo(&ids, elegida.as_deref(), amplia, &tema, window, cx)
        };
        let nueva = boton::accion_cabecera("nueva-categoria", i::ADD_ROUNDED, "Nueva categoría")
            .on_click(cx.listener(|p, _, window, cx| p.abrir_categoria(None, window, cx)));
        let raiz = div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(pagina::cabecera("Categorías", nueva, &tema))
            .child(div().h(px(10.0)).flex_none())
            .child(div().flex_none().child(marco::con_etiqueta(&tema, &self.busqueda, Some(i::SEARCH_ROUNDED), window, cx)))
            .child(div().h(px(12.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo));
        let datos = self.datos.read(cx);
        let menu = self.menu.and_then(|ancla| menu(&datos.espacio, elegida.as_deref()?, ancla, cx));
        let borrar = self.borrar.as_deref().and_then(|id| dialogo_borrar(&datos.espacio, id, &tema, cx));
        let flotante = self.rejilla.flotante().map(str::to_owned);
        let copia = flotante.and_then(|id| {
            let c = datos.espacio.estado.categoria(&id)?;
            Some(tarjeta::tarjeta(&datos.espacio, c, elegida.as_deref() == Some(id.as_str()), &tema, cx))
        });
        let copia = copia.and_then(|t| self.rejilla.copia(t));
        let capa = rejilla::capa(copia, rejilla::pulsada(self), cx);
        raiz.children(capa).children(menu).children(borrar).children(self.editor_tarea.clone()).children(self.editor_categoria.clone())
    }
}

impl PantallaCategorias {
    fn cuerpo(&mut self, ids: &[String], elegida: Option<&str>, amplia: bool, tema: &Tema, window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let orden = self.rejilla.orden(ids);
        let datos = self.datos.read(cx);
        let espacio = &datos.espacio;
        let tarjetas: Vec<_> = orden
            .iter()
            .filter_map(|id| espacio.estado.categoria(id))
            .map(|c| (c.id.clone(), tarjeta::tarjeta(espacio, c, elegida == Some(c.id.as_str()), tema, cx)))
            .collect();
        let detalle = elegida.and_then(|id| espacio.estado.categoria(id)).map(|c| detalle::panel(espacio, c, self, tema, cx));
        if !amplia {
            return self.rejilla.dibujar(tarjetas, detalle, window);
        }
        let lado = div()
            .id("detalle-categoria")
            .w(px(ANCHO_DETALLE))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .children(detalle);
        div()
            .size_full()
            .flex()
            .items_start()
            .child(div().flex_1().h_full().child(self.rejilla.dibujar(tarjetas, None, window)))
            .child(div().w(px(16.0)).flex_none())
            .child(lado)
            .into_any_element()
    }
}

fn vacia(tema: &Tema) -> impl IntoElement {
    superficie(tema)
        .size_full()
        .p(px(18.0))
        .flex()
        .items_center()
        .justify_center()
        .child(Texto::cuerpo("No hay categorías para esta búsqueda.", tema.texto_suave))
}

/// Menú «…» del detalle: pausar o activar y borrar.
fn menu(espacio: &Espacio, id: &str, ancla: Ancla, cx: &Context<PantallaCategorias>) -> Option<Menu> {
    let categoria: &Categoria = espacio.estado.categoria(id)?;
    let texto = if categoria.activa { "Pausar categoría" } else { "Activar categoría" };
    let (alternar, borrar) = (id.to_owned(), id.to_owned());
    let opciones = vec![
        Opcion::new(texto, accion(cx, move |p, cx| p.cambiar(cx, |e| e.alternar_categoria(&alternar)))),
        Opcion::new(
            "Borrar",
            accion(cx, move |p, cx| {
                p.borrar = Some(borrar.clone());
                cx.notify();
            }),
        )
        .con_separador(),
    ];
    Some(Menu::new(
        opciones,
        ancla,
        accion(cx, |p, cx| {
            p.menu = None;
            cx.notify();
        }),
    ))
}

/// `_deleteCategory`: confirmación con el número de tareas afectadas.
fn dialogo_borrar(espacio: &Espacio, id: &str, tema: &Tema, cx: &Context<PantallaCategorias>) -> Option<Dialogo> {
    espacio.estado.categoria(id)?;
    let tareas = espacio.tareas_de_categoria(id).len();
    let texto = if tareas == 0 {
        "La categoría se borrará de forma permanente.".to_owned()
    } else {
        format!("La categoría se borrará y se quitará de {tareas} tareas. Las tareas no se eliminarán.")
    };
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { todo_ui_kit::tema::argb(0xFFFF_FFFF) };
    let cerrar = |p: &mut PantallaCategorias, cx: &mut Context<PantallaCategorias>| {
        p.borrar = None;
        cx.notify();
    };
    Some(
        Dialogo::new("Borrar categoría", dialogo::texto(texto, tema), accion(cx, cerrar))
            .velo(0.28)
            .accion(boton::texto("cancelar-borrar", "Cancelar", tema).on_click(cx.listener(move |p, _, _, cx| cerrar(p, cx))))
            .accion(
                boton::relleno_de_color("confirmar-borrar", "Borrar", tema.acento, tinta)
                    .on_click(cx.listener(|p, _, _, cx| p.confirmar_borrado(cx))),
            ),
    )
}

/// Acción de un menú o diálogo que actúa sobre la pantalla.
fn accion(
    cx: &Context<PantallaCategorias>,
    f: impl Fn(&mut PantallaCategorias, &mut Context<PantallaCategorias>) + 'static,
) -> impl Fn(&mut Window, &mut gpui_kit::App) + 'static {
    let pantalla = cx.weak_entity();
    move |_, cx| {
        let _ = pantalla.update(cx, |p, cx| f(p, cx));
    }
}

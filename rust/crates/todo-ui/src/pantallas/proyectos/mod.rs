//! Pantalla Proyectos (`projects_page.dart`).
//!
//! - `tablero`: «Mis proyectos» con una fila por proyecto.
//! - `lateral`: «Resumen de proyectos» y «Próximas tareas».
//! - `vista`: el proyecto abierto a pantalla completa (doble clic en su fila).
//! - `tareas`: fila de tarea de proyecto y el diálogo «Todas las próximas tareas».
//!
//! «Nuevo proyecto» y «Editar» abren `editores::proyecto`.

mod lateral;
mod tablero;
mod tareas;
mod vista;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Entity, SharedString, Window};
use todo_aplicacion::proyectos::{etiqueta_estado, ESTADOS};
use todo_aplicacion::Espacio;
use todo_dominio::enumerados::EstadoProyecto;
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::{boton, iconos as i, pagina, pastilla, Tema};

use crate::datos::Datos;
use crate::editores::proyecto::EditorProyecto;
use crate::editores::tarea::{Apertura, EditorTarea};
use crate::editores::Cerrar;

/// Con la ventana a partir de este ancho el lateral va a la derecha.
const ANCHO_AMPLIO: f32 = 1240.0;

/// Menús «…» abiertos.
#[derive(Clone, Debug)]
enum MenuAbierto {
    Proyecto(String, Ancla),
    Tarea(String, Ancla),
}

pub struct PantallaProyectos {
    datos: Entity<Datos>,
    filtro: Option<EstadoProyecto>,
    elegido: Option<String>,
    abierto: Option<String>,
    menu: Option<MenuAbierto>,
    todas: bool,
    editor_proyecto: Option<Entity<EditorProyecto>>,
    editor_tarea: Option<Entity<EditorTarea>>,
}

impl PantallaProyectos {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, filtro: None, elegido: None, abierto: None, menu: None, todas: false, editor_proyecto: None, editor_tarea: None }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// Proyectos que pasan el filtro de estado, en su orden.
    fn proyectos(&self, cx: &App) -> Vec<String> {
        let espacio = &self.datos.read(cx).espacio;
        espacio.estado.proyectos.iter().filter(|p| self.filtro.is_none_or(|f| p.estado == f)).map(|p| p.id.clone()).collect()
    }

    /// `_resolveSelectedProject`: el elegido si sigue a la vista; si no, el primero.
    fn vista_elegido(&self, ids: &[String]) -> Option<String> {
        self.elegido.clone().filter(|e| ids.contains(e)).or_else(|| ids.first().cloned())
    }

    fn elegir(&mut self, id: &str, cx: &mut Context<Self>) {
        self.elegido = Some(id.to_owned());
        cx.notify();
    }

    fn abrir(&mut self, id: &str, cx: &mut Context<Self>) {
        self.elegido = Some(id.to_owned());
        self.abierto = Some(id.to_owned());
        cx.notify();
    }

    fn volver(&mut self, cx: &mut Context<Self>) {
        self.abierto = None;
        cx.notify();
    }

    fn abrir_menu(&mut self, menu: MenuAbierto, cx: &mut Context<Self>) {
        self.menu = Some(menu);
        cx.notify();
    }

    fn cerrar_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    fn ver_todas(&mut self, abrir: bool, cx: &mut Context<Self>) {
        self.todas = abrir;
        cx.notify();
    }

    /// `showProjectEditor`: nuevo (`None`) o el que se edita.
    fn editar_proyecto(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorProyecto::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor_proyecto = None;
            cx.notify();
        })
        .detach();
        self.editor_proyecto = Some(editor);
        cx.notify();
    }

    /// `showTaskEditor`: nueva (sin más) o la que se edita.
    fn editar_tarea(&mut self, tarea: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let apertura = Apertura { tarea, ..Default::default() };
        let editor = cx.new(|cx| EditorTarea::new(datos, apertura, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor_tarea = None;
            cx.notify();
        })
        .detach();
        self.editor_tarea = Some(editor);
        cx.notify();
    }
}

impl Render for PantallaProyectos {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let abierto = self.abierto.clone().filter(|id| self.datos.read(cx).espacio.proyecto(id).is_some());
        let raiz = div().size_full().pt(px(18.0)).px(px(22.0)).pb(px(20.0)).flex().flex_col();
        let raiz = match abierto {
            Some(id) => raiz.child(div().h(px(12.0)).flex_none()).child(div().flex_1().min_h_0().child(vista::vista(self, &id, &tema, cx))),
            None => {
                let nuevo = boton::accion_cabecera("nuevo-proyecto", i::ADD_ROUNDED, "Nuevo proyecto")
                    .on_click(cx.listener(|p, _, window, cx| p.editar_proyecto(None, window, cx)));
                let amplia = f32::from(window.viewport_size().width) >= ANCHO_AMPLIO;
                raiz.child(pagina::cabecera("Proyectos", nuevo, &tema))
                    .child(div().h(px(10.0)).flex_none())
                    .child(filtros(self, &tema, cx))
                    .child(div().h(px(12.0)).flex_none())
                    .child(div().flex_1().min_h_0().child(self.cuerpo(amplia, &tema, cx)))
            }
        };
        let menu = self.menu.clone().and_then(|m| menu(&self.datos.read(cx).espacio, m, cx));
        let menu = menu.map(|m| if self.todas { m.sobre(tareas::PRIORIDAD_DIALOGO) } else { m });
        let todas = self.todas.then(|| tareas::dialogo_todas(self, &tema, cx));
        raiz.children(menu).children(todas).children(self.editor_proyecto.clone()).children(self.editor_tarea.clone())
    }
}

impl PantallaProyectos {
    fn cuerpo(&mut self, amplia: bool, tema: &Tema, cx: &mut Context<Self>) -> AnyElement {
        let ids = self.proyectos(cx);
        let elegido = self.vista_elegido(&ids);
        let tablero = tablero::tablero(self, &ids, elegido.as_deref(), tema, cx);
        let resumen = lateral::resumen(&self.datos.read(cx).espacio, tema);
        let hitos = lateral::hitos(self, tema, cx);
        if amplia {
            return div()
                .size_full()
                .flex()
                .items_start()
                .child(div().flex_1().min_w_0().h_full().child(tablero))
                .child(div().w(px(16.0)).flex_none())
                .child(div().w(px(320.0)).flex_none().flex().flex_col().child(resumen).child(div().h(px(12.0))).child(hitos))
                .into_any_element();
        }
        div()
            .id("proyectos-estrecha")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(div().h(px(560.0)).flex_none().child(tablero))
            .child(div().h(px(14.0)).flex_none())
            .child(resumen)
            .child(div().h(px(12.0)).flex_none())
            .child(hitos)
            .into_any_element()
    }
}

/// Pastillas «Todos (n)» y una por estado con su número.
fn filtros(p: &PantallaProyectos, tema: &Tema, cx: &mut Context<PantallaProyectos>) -> impl IntoElement {
    let espacio = &p.datos.read(cx).espacio;
    let total = espacio.estado.proyectos.len();
    let mut fila = div().h(px(40.0)).flex_none().flex().items_start().gap(px(7.0));
    let todos = pastilla::filtro("filtro-todos", format!("Todos ({total})"), None, p.filtro.is_none(), tema).on_click(cx.listener(|p, _, _, cx| {
        p.filtro = None;
        cx.notify();
    }));
    fila = fila.child(todos);
    for estado in ESTADOS {
        let n = espacio.estado.proyectos.iter().filter(|q| q.estado == estado).count();
        let id = SharedString::from(format!("filtro-{}", estado.texto()));
        let pastilla = pastilla::filtro(id, format!("{} ({n})", etiqueta_estado(estado)), None, p.filtro == Some(estado), tema).on_click(cx.listener(
            move |p, _, _, cx| {
                p.filtro = Some(estado);
                cx.notify();
            },
        ));
        fila = fila.child(pastilla);
    }
    fila
}

/// Menú «…» de una fila de proyecto o de una tarea.
fn menu(espacio: &Espacio, menu: MenuAbierto, cx: &Context<PantallaProyectos>) -> Option<Menu> {
    let opciones = match &menu {
        MenuAbierto::Proyecto(id, _) => {
            espacio.proyecto(id)?;
            let (editar, completar, pausar, cancelar) = (id.clone(), id.clone(), id.clone(), id.clone());
            vec![
                Opcion::new("Editar", accion_ventana(cx, move |p, window, cx| p.editar_proyecto(Some(editar.clone()), window, cx))),
                Opcion::new("Completar", accion(cx, move |p, cx| p.cambiar(cx, |e| e.completar_proyecto(&completar)))),
                Opcion::new("Pausar", accion(cx, move |p, cx| p.cambiar(cx, |e| e.poner_estado_proyecto(&pausar, EstadoProyecto::Pausado)))),
                Opcion::new("Cancelar", accion(cx, move |p, cx| p.cambiar(cx, |e| e.poner_estado_proyecto(&cancelar, EstadoProyecto::Cancelado)))),
            ]
        }
        MenuAbierto::Tarea(id, _) => {
            espacio.estado.tarea(id)?;
            let editar = id.clone();
            vec![Opcion::new("Editar", accion_ventana(cx, move |p, window, cx| p.editar_tarea(Some(editar.clone()), window, cx)))]
        }
    };
    let ancla = match menu {
        MenuAbierto::Proyecto(_, a) | MenuAbierto::Tarea(_, a) => a,
    };
    Some(Menu::new(opciones, ancla, accion(cx, |p, cx| p.cerrar_menu(cx))))
}

/// Acción de un menú o diálogo que actúa sobre la pantalla.
fn accion(
    cx: &Context<PantallaProyectos>,
    f: impl Fn(&mut PantallaProyectos, &mut Context<PantallaProyectos>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let pantalla = cx.weak_entity();
    move |_, cx| {
        let _ = pantalla.update(cx, |p, cx| f(p, cx));
    }
}

/// Como `accion`, para las que necesitan la ventana (abrir un editor).
fn accion_ventana(
    cx: &Context<PantallaProyectos>,
    f: impl Fn(&mut PantallaProyectos, &mut Window, &mut Context<PantallaProyectos>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let pantalla = cx.weak_entity();
    move |window, cx| {
        let _ = pantalla.update(cx, |p, cx| f(p, window, cx));
    }
}

//! Pantalla Notas (`inbox_page.dart`).
//!
//! - `cabecera`: título, recuento, cita, «Nueva nota» y la barra de búsqueda,
//!   filtro de categoría, orden y vista.
//! - `lista`: «Fijadas» y «Todas» en lista o la cuadrícula.
//! - `tarjeta`: tarjeta de lista, de cuadrícula y el chip de categoría.
//! - `detalle`: la ficha de la derecha con el editor directo.
//! - `acciones`: menú de una nota, confirmaciones, avisos y lo que se crea
//!   desde una nota (tarea, proyecto o evento).
//! - `archivadas`: diálogo «Notas archivadas».
//!
//! Con 980 o más de ancho la lista ocupa el 43 % y la ficha el resto; si
//! no, pulsar una nota abre el diálogo de edición.

mod acciones;
mod archivadas;
mod cabecera;
mod detalle;
mod lista;
mod tarjeta;

use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Entity, Window};
use todo_aplicacion::notas::{FiltroNotas, OrdenNotas};
use todo_aplicacion::Espacio;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::{Ancla, Medida};
use todo_ui_kit::Tema;

use crate::componentes::lista_ordenable::{ConLista, ListaOrdenable};
use crate::componentes::rejilla::{ConRejilla, Rejilla};
use crate::datos::Datos;
use crate::editores::nota::{EditorNota, Forma};
use crate::editores::Cerrar;

const ANCHO_DETALLE: f32 = 980.0;
const ALTO_CUADRICULA: f32 = 178.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuNotas {
    Categoria,
    Orden,
    /// «…» de una tarjeta o de la ficha, o botón derecho sobre la tarjeta.
    Nota(String),
}

pub struct PantallaNotas {
    datos: Entity<Datos>,
    busqueda: Entity<Campo>,
    categoria: Option<String>,
    orden: OrdenNotas,
    cuadricula: bool,
    elegida: Option<String>,
    /// Ancho del contenido en el último dibujo (para la ficha y la cita).
    medida: Medida,
    ancho: f32,
    /// Panel «Editando nota» de la nota elegida.
    editando: Option<(String, Entity<EditorNota>)>,
    /// Diálogo «Nueva nota» o «Editar nota».
    compositor: Option<Entity<EditorNota>>,
    directo: Option<detalle::Directo>,
    menu: Option<(MenuNotas, Ancla)>,
    encima: Option<acciones::Encima>,
    aviso: Option<acciones::Aviso>,
    avisos: u32,
    /// Fijadas y Todas en la vista de lista.
    listas: [ListaOrdenable; 2],
    lista_activa: usize,
    rejilla: Rejilla,
}

impl ConLista for PantallaNotas {
    fn lista(&mut self) -> &mut ListaOrdenable {
        &mut self.listas[self.lista_activa]
    }

    fn elegir_lista(&mut self, cual: usize) {
        self.lista_activa = cual;
    }

    /// `_reorderGroup` y `onReorder`: el grupo en su orden nuevo y orden manual.
    fn ordenar(&mut self, desde: usize, hasta: usize, cx: &mut Context<Self>) {
        let fijadas = self.lista_activa == 0;
        let mut ids: Vec<String> = self.visibles(cx).into_iter().filter(|(_, f)| *f == fijadas).map(|(id, _)| id).collect();
        if desde >= ids.len() {
            return;
        }
        let destino = if hasta > desde { hasta - 1 } else { hasta };
        let id = ids.remove(desde);
        ids.insert(destino.min(ids.len()), id);
        self.reordenar(ids, cx);
    }
}

impl ConRejilla for PantallaNotas {
    fn rejilla(&mut self) -> &mut Rejilla {
        &mut self.rejilla
    }

    fn ordenar(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        self.reordenar(ids, cx);
    }

    /// `onDragStarted`: fija la nota que se estaba viendo.
    fn al_empezar(&mut self, _: &str, cx: &mut Context<Self>) {
        self.elegida = self.vista_elegida(cx);
    }
}

impl PantallaNotas {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar en notas").pista("Buscar en notas…"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self {
            datos,
            busqueda,
            categoria: None,
            orden: OrdenNotas::Manual,
            cuadricula: false,
            elegida: None,
            medida: Medida::default(),
            ancho: 0.0,
            editando: None,
            compositor: None,
            directo: None,
            menu: None,
            encima: None,
            aviso: None,
            avisos: 0,
            listas: [ListaOrdenable::default(), ListaOrdenable::default()],
            lista_activa: 0,
            rejilla: Rejilla::new(2, ALTO_CUADRICULA, 14.0),
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    fn filtro(&self, cx: &Context<Self>) -> FiltroNotas {
        FiltroNotas { categoria: self.categoria.clone(), consulta: self.busqueda.read(cx).texto().to_owned(), orden: self.orden }
    }

    /// Ids de las notas a la vista y si están fijadas, en su orden.
    fn visibles(&self, cx: &Context<Self>) -> Vec<(String, bool)> {
        let filtro = self.filtro(cx);
        self.datos.read(cx).espacio.notas_filtradas(&filtro).into_iter().map(|n| (n.id.clone(), n.fijada)).collect()
    }

    /// `_resolveSelectedNote`: la elegida si sigue a la vista; si no, la primera.
    fn vista_elegida(&self, cx: &Context<Self>) -> Option<String> {
        let ids = self.visibles(cx);
        self.elegida.clone().filter(|e| ids.iter().any(|(id, _)| id == e)).or_else(|| ids.first().map(|(id, _)| id.clone()))
    }

    fn con_ficha(&self) -> bool {
        self.ancho >= ANCHO_DETALLE
    }

    fn reordenar(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        self.cambiar(cx, |e| e.reordenar_notas(&ids));
        self.orden = OrdenNotas::Manual;
        cx.notify();
    }

    /// Pulsar una tarjeta: con ficha la elige; sin ella abre el diálogo.
    fn pulsar(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.con_ficha() {
            self.abrir_compositor(Some(id.to_owned()), window, cx);
            return;
        }
        self.elegida = Some(id.to_owned());
        if self.editando.as_ref().is_some_and(|(e, _)| e != id) {
            self.editando = None;
        }
        cx.notify();
    }

    /// Doble clic o «Editar nota»: el panel con ficha; si no, el diálogo.
    fn abrir(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.con_ficha() {
            self.abrir_compositor(Some(id.to_owned()), window, cx);
            return;
        }
        self.elegida = Some(id.to_owned());
        let editor = cx.new(|cx| EditorNota::new(self.datos.clone(), Some(id.to_owned()), Forma::Panel, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editando = None;
            cx.notify();
        })
        .detach();
        self.editando = Some((id.to_owned(), editor));
        cx.notify();
    }

    /// `showQuickNoteComposer`: nueva (`None`) o la que se edita.
    fn abrir_compositor(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let editor = cx.new(|cx| EditorNota::new(self.datos.clone(), id, Forma::Dialogo, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.compositor = None;
            cx.notify();
        })
        .detach();
        self.compositor = Some(editor);
        cx.notify();
    }

    /// Ancho del contenido medido en el dibujo anterior; si cambió, otro dibujo.
    fn medir(&mut self, window: &mut Window) {
        let medido = f32::from(self.medida.limites().size.width);
        if medido > 0.0 && (medido - self.ancho).abs() > 0.5 {
            self.ancho = medido;
            window.request_animation_frame();
        } else if self.ancho == 0.0 {
            // Primer dibujo: como si fuera ancha, para no parpadear.
            self.ancho = f32::MAX;
        }
    }
}

impl Render for PantallaNotas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.medir(window);
        let tema = Tema::actual(cx);
        let elegida = self.vista_elegida(cx);
        self.preparar_directo(elegida.as_deref(), window, cx);
        let cuerpo = self.cuerpo(elegida.as_deref(), &tema, window, cx);
        let raiz = div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(div().relative().w_full().h(px(0.0)).child(self.medida.capa()))
            .child(cabecera::cabecera(self, &tema, cx))
            .child(div().h(px(18.0)).flex_none())
            .child(cabecera::barra(self, &tema, window, cx))
            .child(div().h(px(16.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo));
        let flotantes = self.flotantes(&tema, window, cx);
        raiz.children(flotantes)
    }
}

impl PantallaNotas {
    fn cuerpo(&mut self, elegida: Option<&str>, tema: &Tema, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let con_ficha = self.con_ficha();
        let marcada = if con_ficha { elegida } else { None };
        let lista = lista::lista(self, marcada, tema, window, cx);
        if !con_ficha {
            return lista;
        }
        let derecha = match &self.editando {
            Some((id, editor)) if Some(id.as_str()) == elegida => editor.clone().into_any_element(),
            _ => detalle::ficha(self, elegida, tema, cx),
        };
        div()
            .size_full()
            .flex()
            .child(div().w(gpui_kit::relative(0.43)).flex_none().h_full().child(lista))
            .child(div().w(px(16.0)).flex_none())
            .child(div().flex_1().min_w_0().h_full().child(derecha))
            .into_any_element()
    }
}

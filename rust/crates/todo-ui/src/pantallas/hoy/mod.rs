//! Pantalla Hoy (`today_page.dart`).
//!
//! - `cabecera`: título, fecha y botones de arriba.
//! - `tablero`: tarjeta de tareas del día y tarjeta de completadas.
//! - `arrastre`: ordenar las tareas arrastrándolas por el asa.
//! - `pulsacion`: pulsación larga para empezar a seleccionar.
//! - `fila`: fila de tarea, de subtarea y de completada.
//! - `lateral`: semana activa y resumen.
//! - `nota_rapida`: panel de notas de la bandeja.
//! - `menus`, `dialogos` y `seleccion`: menús, confirmaciones y acciones en grupo.

mod arrastre;
mod cabecera;
mod dialogos;
mod fila;
mod lateral;
mod menus;
mod nota_rapida;
mod pulsacion;
mod seleccion;
mod tablero;

use std::collections::BTreeSet;
use std::time::Duration;

use chrono::NaiveDate;
use gpui_kit::{div, prelude::*, px, Context, Entity, Window};
use todo_aplicacion::tareas::Borrado;
use todo_aplicacion::Espacio;
use todo_dominio::tarea::Tarea;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::menu::Ancla;
use todo_ui_kit::Tema;

use crate::datos::Datos;
use crate::editores::nota::{EditorNota, Forma};
use crate::editores::tarea::{Apertura, Cerrar, EditorTarea};

pub struct PantallaHoy {
    datos: Entity<Datos>,
    dia: NaiveDate,
    filtro: Option<String>,
    ver_completadas: bool,
    subtareas_abiertas: bool,
    seleccionando: bool,
    elegidas: BTreeSet<String>,
    /// Tareas que se están completando: se ven marcadas un momento antes de irse.
    fantasmas: Vec<Tarea>,
    desvaneciendo: BTreeSet<String>,
    menu: Option<(menus::MenuHoy, Ancla)>,
    dialogo: Option<dialogos::DialogoHoy>,
    aviso: Option<Deshacer>,
    /// Cuenta los avisos para que el temporizador de uno viejo no quite el nuevo.
    avisos: u64,
    editor: Option<Entity<EditorTarea>>,
    /// Editor pedido desde un sitio sin ventana (menús); se crea al dibujar.
    editor_pedido: Option<Apertura>,
    /// «Nueva nota» o «Editar nota» (`showQuickNoteComposer`).
    compositor: Option<Entity<EditorNota>>,
    /// Diálogo de nota pedido desde un menú: `Some(None)` para una nueva.
    nota_pedida: Option<Option<String>>,
    arrastre: Option<arrastre::Arrastre>,
    medidas: arrastre::Medidas,
    pulsacion: Option<pulsacion::Pulsacion>,
    /// Cuenta las pulsaciones para que el temporizador de una vieja no cuente.
    pulsaciones: u64,
    tras_pulsacion_larga: bool,
}

/// Aviso «Tarea borrada.» con lo necesario para deshacer.
struct Deshacer {
    texto: String,
    borrado: Borrado,
}

/// Lo que dura un aviso en Flutter.
const DURACION_AVISO: Duration = Duration::from_secs(4);

/// Lo que necesitan las partes de la pantalla para dibujarse.
pub(super) struct Vista<'a> {
    pub espacio: &'a Espacio,
    pub pantalla: &'a PantallaHoy,
    pub tema: Tema,
    pub hoy: NaiveDate,
}

impl PantallaHoy {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let dia = datos.read(cx).espacio.dia_logico();
        Self {
            datos,
            dia,
            filtro: None,
            ver_completadas: false,
            subtareas_abiertas: true,
            seleccionando: false,
            elegidas: BTreeSet::new(),
            fantasmas: Vec::new(),
            desvaneciendo: BTreeSet::new(),
            menu: None,
            dialogo: None,
            aviso: None,
            avisos: 0,
            editor: None,
            editor_pedido: None,
            compositor: None,
            nota_pedida: None,
            arrastre: None,
            medidas: arrastre::Medidas::default(),
            pulsacion: None,
            pulsaciones: 0,
            tras_pulsacion_larga: false,
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// Vuelve al estado limpio al cambiar de día o de filtro.
    fn reiniciar(&mut self) {
        self.ver_completadas = false;
        self.seleccionando = false;
        self.elegidas.clear();
        self.fantasmas.clear();
        self.desvaneciendo.clear();
    }

    fn elegir_dia(&mut self, dia: NaiveDate, cx: &mut Context<Self>) {
        if dia != self.dia {
            self.dia = dia;
            self.reiniciar();
            cx.notify();
        }
    }

    fn mover_dia(&mut self, adelante: bool, cx: &mut Context<Self>) {
        self.cambiar(cx, |e| if adelante { e.avanzar_dia() } else { e.retroceder_dia() });
        self.dia = self.datos.read(cx).espacio.dia_logico();
        self.reiniciar();
        cx.notify();
    }

    fn poner_filtro(&mut self, filtro: Option<String>, cx: &mut Context<Self>) {
        if filtro != self.filtro {
            self.filtro = filtro;
            self.reiniciar();
            cx.notify();
        }
    }

    /// `_toggleTaskSelection`: entra en modo selección y sale al quedar vacía.
    fn alternar_eleccion(&mut self, id: &str, cx: &mut Context<Self>) {
        self.seleccionando = true;
        if !self.elegidas.remove(id) {
            self.elegidas.insert(id.to_owned());
        }
        if self.elegidas.is_empty() {
            self.seleccionando = false;
        }
        cx.notify();
    }

    fn alternar_modo_seleccion(&mut self, cx: &mut Context<Self>) {
        self.seleccionando = !self.seleccionando;
        if !self.seleccionando {
            self.elegidas.clear();
        }
        cx.notify();
    }

    /// Marca la tarea, espera un poco y la completa (`_toggleTaskCompletion`).
    fn completar(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.fantasmas.iter().any(|t| t.id == id) {
            return;
        }
        let espacio = &self.datos.read(cx).espacio;
        let Some(tarea) = espacio.estado.tarea(id) else {
            return;
        };
        if tarea.es_subtarea() || espacio.completada_en_dia(tarea, self.dia) {
            self.cambiar(cx, |e| e.alternar_tarea(id));
            return;
        }
        self.fantasmas.push(tarea.clone());
        cx.notify();
        let id = id.to_owned();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(Duration::from_millis(900)).await;
            let _ = pantalla.update(cx, |p, cx| {
                p.cambiar(cx, |e| e.alternar_tarea(&id));
                p.desvaneciendo.insert(id.clone());
                cx.notify();
            });
            cx.background_executor().timer(Duration::from_millis(650)).await;
            let _ = pantalla.update(cx, |p, cx| {
                p.fantasmas.retain(|t| t.id != id);
                p.desvaneciendo.remove(&id);
                cx.notify();
            });
        })
        .detach();
    }

    fn abrir_menu(&mut self, menu: menus::MenuHoy, ancla: Ancla, cx: &mut Context<Self>) {
        self.menu = Some((menu, ancla));
        cx.notify();
    }

    fn abrir_dialogo(&mut self, dialogo: dialogos::DialogoHoy, cx: &mut Context<Self>) {
        self.dialogo = Some(dialogo);
        cx.notify();
    }

    fn pedir_editor(&mut self, apertura: Apertura, cx: &mut Context<Self>) {
        self.editor_pedido = Some(apertura);
        cx.notify();
    }

    /// «Nueva tarea» (con el día lógico, como en Flutter).
    fn nueva_tarea(&mut self, cx: &mut Context<Self>) {
        self.pedir_editor(Apertura::default(), cx);
    }

    fn editar(&mut self, id: &str, cx: &mut Context<Self>) {
        self.pedir_editor(Apertura { tarea: Some(id.to_owned()), ..Apertura::default() }, cx);
    }

    fn pedir_nota(&mut self, nota: Option<String>, cx: &mut Context<Self>) {
        self.nota_pedida = Some(nota);
        cx.notify();
    }

    fn crear_compositor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(nota) = self.nota_pedida.take() else { return };
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorNota::new(datos, nota, Forma::Dialogo, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.compositor = None;
            cx.notify();
        })
        .detach();
        self.compositor = Some(editor);
    }

    /// Crea el editor pedido y lo quita cuando avisa de que se cierra.
    fn crear_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.crear_compositor(window, cx);
        let Some(apertura) = self.editor_pedido.take() else {
            return;
        };
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorTarea::new(datos, apertura, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
    }

    /// Crea «Nueva subtarea» y la abre en el editor.
    fn crear_subtarea(&mut self, padre: &str, cx: &mut Context<Self>) {
        let mut nueva = String::new();
        self.cambiar(cx, |e| nueva = e.crear_subtarea(padre, "Nueva subtarea"));
        self.editar(&nueva, cx);
    }

    fn pedir_borrar(&mut self, id: &str, cx: &mut Context<Self>) {
        self.abrir_dialogo(dialogos::DialogoHoy::Borrar { ids: vec![id.to_owned()], seleccion: false }, cx);
    }

    /// Borra tras confirmar y ofrece deshacer (`_confirmAndDeleteTasks`).
    /// Si venía de la selección, además la cierra (`_deleteSelectedTasks`).
    fn borrar(&mut self, ids: Vec<String>, seleccion: bool, cx: &mut Context<Self>) {
        let mut borrado = Borrado::default();
        self.cambiar(cx, |e| borrado = e.borrar_tareas(&ids));
        if borrado.vacio() {
            cx.notify();
            return;
        }
        if seleccion {
            self.seleccionando = false;
            self.elegidas.clear();
            self.ver_completadas = false;
        }
        let texto = if ids.len() == 1 { "Tarea borrada.".to_owned() } else { format!("{} tareas borradas.", ids.len()) };
        self.aviso = Some(Deshacer { texto, borrado });
        self.avisos += 1;
        let numero = self.avisos;
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(DURACION_AVISO).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.avisos == numero {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn deshacer(&mut self, cx: &mut Context<Self>) {
        if let Some(aviso) = self.aviso.take() {
            self.cambiar(cx, |e| e.restaurar(aviso.borrado));
        }
    }

    fn marcada(&self, id: &str) -> bool {
        self.fantasmas.iter().any(|t| t.id == id)
    }
}

impl<'a> Vista<'a> {
    /// Tareas del tablero: las del día, filtradas, más las que se están completando.
    pub fn tareas(&self) -> Vec<&'a Tarea> {
        let filtro = self.pantalla.filtro.as_deref();
        let pasa = |t: &Tarea| filtro.is_none_or(|f| t.categorias.iter().any(|c| c == f));
        let mut lista: Vec<&Tarea> = self.espacio.tareas_del_dia(self.pantalla.dia).into_iter().filter(|t| pasa(t)).collect();
        if self.pantalla.fantasmas.is_empty() {
            return lista;
        }
        for fantasma in &self.pantalla.fantasmas {
            if !lista.iter().any(|t| t.id == fantasma.id) && pasa(fantasma) {
                lista.push(fantasma);
            }
        }
        lista.sort_by(|a, b| a.orden_manual.total_cmp(&b.orden_manual));
        lista
    }

    pub fn es_hoy(&self) -> bool {
        self.pantalla.dia == self.hoy
    }
}

impl Render for PantallaHoy {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.datos.read(cx).tarea_pedida.is_some() {
            if let Some(id) = self.datos.update(cx, |d, _| d.tarea_pedida.take()) {
                self.editar(&id, cx);
            }
        }
        self.crear_editor(window, cx);
        let editor = self.editor.clone();
        let compositor = self.compositor.clone();
        let datos = self.datos.read(cx);
        let espacio = &datos.espacio;
        let vista = Vista { espacio, pantalla: self, tema: Tema::actual(cx), hoy: espacio.dia_logico() };
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera::cabecera(&vista, cx))
            .child(div().h(px(14.0)).flex_none())
            .child(div().flex_1().min_h_0().flex().child(tablero::columna(&vista, cx)).child(div().w(px(16.0)).flex_none()).child(lateral::columna(&vista, cx)))
            .children(arrastre::capa(&vista, cx))
            .children(menus::abierto(&vista, cx))
            .children(dialogos::dialogo(&vista, cx))
            .children(self.aviso.as_ref().map(|a| Aviso::new(a.texto.clone()).accion("Deshacer", accion(cx, |p, cx| p.deshacer(cx)))))
            .children(editor)
            .children(compositor)
    }
}

/// Acción de un componente (menú, diálogo, aviso) que actúa sobre la pantalla.
fn accion(cx: &Context<PantallaHoy>, f: impl Fn(&mut PantallaHoy, &mut Context<PantallaHoy>) + 'static) -> impl Fn(&mut Window, &mut gpui_kit::App) + 'static {
    let pantalla = cx.weak_entity();
    move |_, cx| {
        let _ = pantalla.update(cx, |p, cx| f(p, cx));
    }
}

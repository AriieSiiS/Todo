//! Editor de proyectos (`_ProjectEditorDialog` de `project_editor.dart`).
//!
//! - `mod`: estado, guardado y marco del diálogo.
//! - `formulario`: nombre, estado, descripción, icono y color, fecha,
//!   prioridad, categorías, notas, recordatorios y calendario.
//! - `iniciales`: «Tareas iniciales».
//! - `lateral`: «Resumen», «Próximas tareas con fecha límite» y
//!   «Categorías vinculadas».
//!
//! Con la ventana estrecha (menos de 1180) el lateral no se ve.

mod formulario;
mod iniciales;
mod lateral;

use chrono::{Duration, NaiveDate};
use gpui_kit::{
    anchored, deferred, div, point, prelude::*, px, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, ScrollHandle,
    Window,
};
use todo_aplicacion::edicion_tarea::calendario_conectado;
use todo_aplicacion::proyectos::{AjustesIniciales, DatosProyecto, TareaInicial};
use todo_dominio::enumerados::{EstadoProyecto, PrioridadTarea};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::icono::Simbolo;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::{boton, iconos, Tema};

use crate::datos::Datos;
use crate::editores::aviso::{DialogoAviso, EventoAviso};
use crate::editores::piezas;
use crate::editores::selector_color::{tinta_rellena, ColorElegido, SelectorColor};
use crate::editores::{selector_icono, Cerrar};

const COLOR_INICIAL: u32 = 0xFFF2_A67A;
const ICONO_INICIAL: Simbolo = Simbolo::material(iconos::CELEBRATION_ROUNDED);
/// Aviso de las tareas iniciales: 24 horas antes.
const AVISO_INICIAL: i64 = 1440;
/// `barrierColor`: negro al 28 %.
const VELO: f32 = 0.28;
const ANCHO_AMPLIO: f32 = 1180.0;

/// Una tarea inicial: su campo y su día límite.
struct Borrador {
    titulo: Entity<Campo>,
    dia: NaiveDate,
}

/// Qué fecha se está eligiendo.
#[derive(Clone, Copy)]
enum Fecha {
    Objetivo,
    Borrador(usize),
}

pub struct EditorProyecto {
    datos: Entity<Datos>,
    foco: FocusHandle,
    /// Proyecto que se edita; `None` para uno nuevo.
    proyecto: Option<String>,
    nombre: Entity<Campo>,
    descripcion: Entity<Campo>,
    notas: Entity<Campo>,
    color: u32,
    icono: Simbolo,
    estado: EstadoProyecto,
    prioridad: PrioridadTarea,
    objetivo: NaiveDate,
    categorias: Vec<String>,
    borradores: Vec<Borrador>,
    minutos_aviso: i64,
    sincronizar: bool,
    elegir_icono: bool,
    selector_color: Option<Entity<SelectorColor>>,
    selector_fecha: Option<Entity<SelectorFecha>>,
    dialogo_aviso: Option<Entity<DialogoAviso>>,
    desplazamiento: ScrollHandle,
}

impl EventEmitter<Cerrar> for EditorProyecto {}

impl EditorProyecto {
    pub fn new(datos: Entity<Datos>, proyecto: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let espacio = &datos.read(cx).espacio;
        let guardado = proyecto.as_deref().and_then(|id| espacio.proyecto(id).cloned());
        let objetivo = (espacio.ahora() + Duration::days(3)).date();
        let estilo = Estilo::campo(&tema);
        let (nombre, descripcion) = guardado.as_ref().map_or((String::new(), String::new()), |p| (p.nombre.clone(), p.descripcion.clone()));
        let nombre = cx.new(|cx| Campo::new(nombre, estilo, window, cx).pista("Cumpleaños de Ana"));
        let descripcion = cx.new(|cx| Campo::new(descripcion, estilo, window, cx).lineas(3, Some(5)).pista("Planifica el proyecto, sus detalles y tareas."));
        let notas = cx.new(|cx| Campo::new("", estilo, window, cx).lineas(3, Some(5)).pista("Ideas, contexto o detalles importantes."));
        for campo in [&nombre, &descripcion, &notas] {
            vigilar(campo, cx);
        }
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        Self {
            datos,
            foco,
            color: guardado.as_ref().map_or(COLOR_INICIAL, |p| p.color),
            icono: guardado.as_ref().map_or(ICONO_INICIAL, |p| Simbolo::guardado(p.icono, iconos::FOLDER_OPEN_ROUNDED)),
            estado: guardado.as_ref().map_or(EstadoProyecto::Activo, |p| p.estado),
            categorias: guardado.as_ref().map_or_else(Vec::new, |p| p.categorias.clone()),
            proyecto,
            nombre,
            descripcion,
            notas,
            prioridad: PrioridadTarea::Media,
            objetivo,
            borradores: Vec::new(),
            minutos_aviso: AVISO_INICIAL,
            sincronizar: false,
            elegir_icono: false,
            selector_color: None,
            selector_fecha: None,
            dialogo_aviso: None,
            desplazamiento: ScrollHandle::new(),
        }
    }

    /// `initialName` e `initialDescription` (p. ej. «Crear un proyecto» desde una nota).
    pub fn rellenar(&mut self, nombre: &str, descripcion: &str, cx: &mut Context<Self>) {
        self.nombre.update(cx, |c, cx| c.poner_texto(nombre, cx));
        self.descripcion.update(cx, |c, cx| c.poner_texto(descripcion, cx));
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        cx.emit(Cerrar);
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Self)) {
        cambio(self);
        cx.notify();
    }

    /// «Tu proyecto» mientras no tenga nombre.
    fn titulo(&self, cx: &Context<Self>) -> String {
        let nombre = self.nombre.read(cx).texto().trim();
        if nombre.is_empty() {
            "Tu proyecto".to_owned()
        } else {
            nombre.to_owned()
        }
    }

    fn calendario_conectado(&self, cx: &Context<Self>) -> bool {
        calendario_conectado(&self.datos.read(cx).espacio.estado)
    }

    fn anadir_borrador(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tema = Tema::actual(cx);
        let titulo = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).pista("Tarea inicial"));
        vigilar(&titulo, cx);
        self.borradores.push(Borrador { titulo, dia: self.objetivo });
        cx.notify();
    }

    fn abrir_icono(&mut self, cx: &mut Context<Self>) {
        self.elegir_icono = true;
        cx.notify();
    }

    fn abrir_color(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let inicial = self.color;
        let selector = cx.new(|cx| SelectorColor::new(inicial, "Elegir color", "Escoge un color para este proyecto.", window, cx));
        cx.subscribe_in(&selector, window, |e, _, ColorElegido(color), window, cx| {
            if let Some(color) = color {
                e.color = *color;
            }
            e.selector_color = None;
            window.focus(&e.foco, cx);
            cx.notify();
        })
        .detach();
        self.selector_color = Some(selector);
        cx.notify();
    }

    /// `_showTodoDatePicker` entre 2020 y 2035.
    fn abrir_fecha(&mut self, cual: Fecha, window: &mut Window, cx: &mut Context<Self>) {
        let inicial = match cual {
            Fecha::Objetivo => self.objetivo,
            Fecha::Borrador(n) => self.borradores.get(n).map_or(self.objetivo, |b| b.dia),
        };
        let primera = NaiveDate::from_ymd_opt(2020, 1, 1).unwrap_or_default();
        let ultima = NaiveDate::from_ymd_opt(2035, 1, 1).unwrap_or_default();
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe_in(&selector, window, move |e, _, evento: &EventoFecha, window, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                match cual {
                    Fecha::Objetivo => e.objetivo = *dia,
                    Fecha::Borrador(n) => {
                        if let Some(b) = e.borradores.get_mut(n) {
                            b.dia = *dia;
                        }
                    }
                }
            }
            e.selector_fecha = None;
            window.focus(&e.foco, cx);
            cx.notify();
        })
        .detach();
        self.selector_fecha = Some(selector);
        cx.notify();
    }

    /// «Personalizar» del recordatorio.
    fn abrir_aviso(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let subtitulo = "Elige cuándo quieres que te avise antes de este proyecto.";
        let minutos = self.minutos_aviso;
        let dialogo = cx.new(|cx| DialogoAviso::new(minutos, "Recordatorio", subtitulo, window, cx));
        cx.subscribe_in(&dialogo, window, |e, _, evento: &EventoAviso, window, cx| {
            if let EventoAviso::Elegido(minutos) = evento {
                e.minutos_aviso = *minutos;
            }
            e.dialogo_aviso = None;
            window.focus(&e.foco, cx);
            cx.notify();
        })
        .detach();
        self.dialogo_aviso = Some(dialogo);
        cx.notify();
    }

    /// Tareas iniciales con título.
    fn iniciales(&self, cx: &Context<Self>) -> Vec<TareaInicial> {
        self.borradores
            .iter()
            .map(|b| TareaInicial { titulo: b.titulo.read(cx).texto().to_owned(), dia: b.dia })
            .filter(|t| !t.titulo.trim().is_empty())
            .collect()
    }

    /// `_saveProject`: sin nombre no hace nada. Al editar solo cambia el
    /// proyecto; al crear, también sus tareas iniciales. «Guardar y crear
    /// otro» hace lo mismo y también cierra, como en Flutter.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let nombre = self.nombre.read(cx).texto().trim().to_owned();
        if nombre.is_empty() {
            return;
        }
        let datos = DatosProyecto {
            nombre,
            descripcion: self.descripcion.read(cx).texto().trim().to_owned(),
            color: self.color,
            icono: self.icono.codigo as u32,
            categorias: self.categorias.clone(),
            estado: self.estado,
        };
        let iniciales = self.iniciales(cx);
        let ajustes = AjustesIniciales { notas: self.notas.read(cx).texto().to_owned(), prioridad: self.prioridad, minutos_aviso: self.minutos_aviso };
        let (id, categorias) = (self.proyecto.clone(), self.categorias.clone());
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match id {
                Some(id) => e.actualizar_proyecto(&id, datos),
                None => {
                    let id = e.crear_proyecto(datos);
                    e.crear_tareas_iniciales(&id, &iniciales, &categorias, &ajustes);
                }
            })
        });
        self.cerrar(cx);
    }
}

impl EditorProyecto {
    /// Esc cierra el selector de icono o, si no está, el editor.
    fn escape(&mut self, cx: &mut Context<Self>) {
        if self.elegir_icono {
            self.cambiar(cx, |e| e.elegir_icono = false);
        } else {
            self.cerrar(cx);
        }
    }

    fn selector_icono(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.elegir_icono.then(|| {
            let yo = cx.entity();
            selector_icono::dialogo(tema, move |icono, _, cx| {
                yo.update(cx, |e, cx| {
                    e.elegir_icono = false;
                    if let Some(icono) = icono {
                        e.icono = icono;
                    }
                    cx.notify();
                })
            })
        })
    }
}

/// La tarjeta del editor: cabecera, contenido con desplazamiento y pie.
fn panel(e: &mut EditorProyecto, (ancho, alto): (f32, f32), tema: &Tema, window: &mut Window, cx: &mut Context<EditorProyecto>) -> gpui_kit::Stateful<Div> {
    let nuevo = e.proyecto.is_none();
    let cuerpo = cuerpo(e, f32::from(window.viewport_size().width) >= ANCHO_AMPLIO, tema, window, cx);
    let contenido = div().id("contenido-proyecto").flex_1().min_h_0().overflow_y_scroll().track_scroll(&e.desplazamiento).child(cuerpo);
    let cerrar = piezas::boton_cerrar("cerrar-proyecto", tema).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let titulo = if nuevo { "Nuevo proyecto" } else { "Editar proyecto" };
    let cabecera = piezas::cabecera(titulo, "Crea un proyecto temporal y organiza sus tareas, fechas y detalles.", cerrar, tema);
    div()
        .id("editor-proyecto")
        .w(px(ancho))
        .h(px(alto))
        // 18/22 de Flutter menos el borde, que aquí ocupa sitio.
        .py(px(17.0))
        .px(px(21.0))
        .bg(tema.panel)
        .border_1()
        .border_color(argb(0xFFE2_D5C4))
        .rounded(px(28.0))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .child(cabecera)
        .child(div().h(px(14.0)).flex_none())
        .child(contenido)
        .child(div().h(px(16.0)).flex_none())
        .child(pie(nuevo, tema, cx))
}

/// Formulario y, si cabe, la columna lateral a su derecha.
fn cuerpo(e: &EditorProyecto, amplio: bool, tema: &Tema, window: &mut Window, cx: &mut Context<EditorProyecto>) -> Div {
    let formulario = formulario::formulario(e, tema, window, cx);
    if !amplio {
        return formulario;
    }
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(formulario))
        .child(div().w(px(18.0)).flex_none())
        .child(div().w(px(320.0)).flex_none().child(lateral::lateral(e, tema, cx)))
}

/// Redibuja el editor al escribir o al cambiar el foco de un campo.
fn vigilar(campo: &Entity<Campo>, cx: &mut Context<EditorProyecto>) {
    cx.subscribe(campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    cx.observe(campo, |_, _, cx| cx.notify()).detach();
}

impl Render for EditorProyecto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let ancho = (f32::from(ventana.width) - 64.0).min(1320.0);
        let alto = (f32::from(ventana.height) - 44.0).min(940.0);
        let panel = panel(self, (ancho, alto), &tema, window, cx);
        let barrera = div()
            .id("barrera-proyecto")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    e.escape(cx);
                }
            }))
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), VELO))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|e, _, _, cx| e.cerrar(cx)))
            .child(panel);
        div()
            .absolute()
            .child(deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(10))
            .children(self.selector_icono(&tema, cx))
            .children(self.selector_color.clone())
            .children(self.selector_fecha.clone())
            .children(self.dialogo_aviso.clone())
    }
}

/// `_dialogFooter`: Cancelar a la izquierda; el secundario y el principal a la derecha.
fn pie(nuevo: bool, tema: &Tema, cx: &mut Context<EditorProyecto>) -> impl IntoElement {
    let principal = if nuevo { "Guardar proyecto" } else { "Guardar cambios" };
    div()
        .flex()
        .items_center()
        .child(
            boton::contorno("cancelar-proyecto", tema).child(boton::etiqueta("Cancelar", tema.texto_fuerte)).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx))),
        )
        .child(div().flex_1())
        .child(
            boton::contorno("guardar-y-otro", tema)
                .child(boton::etiqueta("Guardar y crear otro", tema.texto_fuerte))
                .on_click(cx.listener(|e, _, _, cx| e.guardar(cx))),
        )
        .child(div().w(px(12.0)).flex_none())
        .child(boton::relleno_de_color("guardar-proyecto", principal, tema.acento, tinta_rellena(tema)).on_click(cx.listener(|e, _, _, cx| e.guardar(cx))))
}

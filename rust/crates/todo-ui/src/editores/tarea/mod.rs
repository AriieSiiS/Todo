//! Editor de tareas (`_TaskEditorDialog` de `task_editor.dart`).
//!
//! - `mod`: estado, apertura, guardado y marco del diálogo.
//! - `formulario`: título, categorías, proyecto, fecha, prioridad y repetición.
//! - `subtareas`: lista de subtareas y notas.
//! - `avisos`: recordatorios y Google Calendar.
//! - `selectores`: fecha y hora.

mod avisos;
mod formulario;
mod selectores;
mod subtareas;

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use gpui_kit::{
    anchored, deferred, div, point, prelude::*, px, App, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, ScrollHandle,
    Window,
};
use todo_aplicacion::edicion_tarea::{avisos_activos, DatosTarea};
use todo_aplicacion::Espacio;
use todo_dominio::enumerados::{OrigenTarea, PrioridadTarea, TipoRecurrencia};
use todo_dominio::tarea::Tarea;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::SelectorFecha;
use todo_ui_kit::selector_hora::SelectorHora;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::{boton, Tema};

use crate::datos::Datos;
use crate::editores::aviso::DialogoAviso;
use crate::editores::piezas;

/// Cuándo se abre el editor.
#[derive(Clone, Debug, Default)]
pub struct Apertura {
    /// Tarea que se edita; `None` para una nueva.
    pub tarea: Option<String>,
    /// Madre de una subtarea nueva.
    pub padre: Option<String>,
    /// Día propuesto para una nueva (si no, el día lógico).
    pub dia: Option<NaiveDate>,
    /// Hora propuesta para una nueva (si no, sin hora).
    pub hora: Option<NaiveTime>,
    /// Título y notas propuestos para una nueva (p. ej. desde una nota).
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
}

pub use crate::editores::Cerrar;

/// Lo que está abierto encima del formulario.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Abierto {
    Proyecto,
    Duracion,
    Repeticion,
}

#[derive(Default)]
struct Medidas {
    proyecto: Medida,
    duracion: Medida,
    repeticion: Medida,
}

pub struct EditorTarea {
    datos: Entity<Datos>,
    foco: FocusHandle,
    tarea: Option<String>,
    padre: Option<String>,
    de_planta: bool,
    titulo: Entity<Campo>,
    notas: Entity<Campo>,
    intervalo: Entity<Campo>,
    subtareas: Vec<Entity<Campo>>,
    fecha: NaiveDate,
    hora: NaiveTime,
    prioridad: PrioridadTarea,
    recurrencia: TipoRecurrencia,
    error_intervalo: Option<&'static str>,
    proyecto: Option<String>,
    categorias: Vec<String>,
    /// Minutos antes → importante.
    avisos: BTreeMap<i64, bool>,
    avisos_tocados: bool,
    sincronizar: bool,
    duracion: i64,
    abierto: Option<Abierto>,
    selector_fecha: Option<Entity<SelectorFecha>>,
    selector_hora: Option<Entity<SelectorHora>>,
    dialogo_aviso: Option<Entity<DialogoAviso>>,
    medidas: Medidas,
    desplazamiento: ScrollHandle,
}

impl EventEmitter<Cerrar> for EditorTarea {}

/// Lo que se lee de la tarea (o de la apertura, si es nueva) al abrir.
struct Inicial {
    tarea: Option<Tarea>,
    programada: NaiveDateTime,
    subtareas: Vec<String>,
    recurrencia: TipoRecurrencia,
    intervalo: i64,
    titulo_inicial: String,
    notas_iniciales: String,
}

fn inicial(apertura: &Apertura, espacio: &Espacio) -> Inicial {
    let tarea = apertura.tarea.as_deref().and_then(|id| espacio.estado.tarea(id)).cloned();
    let programada = tarea
        .as_ref()
        .and_then(|t| t.programada.as_ref())
        .map(|p| p.en_local())
        .unwrap_or_else(|| apertura.dia.unwrap_or_else(|| espacio.dia_logico()).and_time(apertura.hora.unwrap_or(NaiveTime::MIN)));
    let subtareas: Vec<String> = match &tarea {
        Some(t) if !espacio.subtareas(&t.id).is_empty() => espacio.subtareas(&t.id).iter().map(|s| s.titulo.clone()).collect(),
        Some(t) => t.lista.clone(),
        None => Vec::new(),
    };
    let recurrencia = tarea.as_ref().map(|t| t.recurrencia.tipo).unwrap_or_default();
    let mut intervalo = tarea.as_ref().map(|t| t.recurrencia.intervalo).unwrap_or(1);
    if recurrencia == TipoRecurrencia::CadaXDias && intervalo < 2 {
        intervalo = 2;
    }
    let titulo_inicial = tarea.as_ref().map(|t| t.titulo.clone()).or_else(|| apertura.titulo.clone()).unwrap_or_default();
    let notas_iniciales = tarea.as_ref().map_or_else(|| apertura.descripcion.clone(), |t| t.descripcion.clone()).unwrap_or_default();
    Inicial { tarea, programada, subtareas, recurrencia, intervalo, titulo_inicial, notas_iniciales }
}

impl EditorTarea {
    pub fn new(datos: Entity<Datos>, apertura: Apertura, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let espacio = &datos.read(cx).espacio;
        let Inicial { tarea, programada, subtareas, recurrencia, intervalo, titulo_inicial, notas_iniciales } = inicial(&apertura, espacio);
        let estilo = Estilo::campo(&tema);
        let titulo = cx.new(|cx| Campo::new(titulo_inicial, estilo, window, cx).pista("Limpiar baño").lineas(1, Some(2)));
        let notas = cx.new(|cx| Campo::new(notas_iniciales, estilo, window, cx).lineas(3, Some(5)));
        let intervalo_campo = cx.new(|cx| Campo::new(intervalo.to_string(), estilo, window, cx));
        let subtareas = subtareas.into_iter().map(|t| subtarea(t, &tema, window, cx)).collect();
        escuchar_campos([&titulo, &notas, &intervalo_campo], window, cx);
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        let avisos = tarea.as_ref().map(avisos_activos).unwrap_or_default();
        Self {
            datos,
            foco,
            padre: apertura.padre,
            de_planta: tarea.as_ref().is_some_and(|t| t.origen == OrigenTarea::Planta),
            titulo,
            notas,
            intervalo: intervalo_campo,
            subtareas,
            fecha: programada.date(),
            hora: programada.time().with_second(0).unwrap_or(NaiveTime::MIN),
            prioridad: tarea.as_ref().map(|t| t.prioridad).unwrap_or_default(),
            recurrencia,
            error_intervalo: None,
            proyecto: tarea.as_ref().and_then(|t| t.proyectos.first().cloned()),
            categorias: tarea.as_ref().map(|t| t.categorias.clone()).unwrap_or_default(),
            avisos_tocados: tarea.as_ref().is_some_and(|t| !t.avisos.is_empty()),
            avisos,
            sincronizar: tarea.as_ref().is_some_and(|t| t.enlace_calendario.is_some()),
            duracion: 30,
            abierto: None,
            selector_fecha: None,
            selector_hora: None,
            dialogo_aviso: None,
            medidas: Medidas::default(),
            desplazamiento: ScrollHandle::new(),
            tarea: tarea.map(|t| t.id),
        }
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        cx.emit(Cerrar);
    }

    /// Esc cierra lo de más arriba: selectores, menú o el editor.
    fn escape(&mut self, cx: &mut Context<Self>) {
        if self.selector_fecha.is_some() || self.selector_hora.is_some() {
            self.selector_fecha = None;
            self.selector_hora = None;
            cx.notify();
        } else if self.abierto.is_some() {
            self.abrir(None, cx);
        } else {
            self.cerrar(cx);
        }
    }

    fn abrir(&mut self, abierto: Option<Abierto>, cx: &mut Context<Self>) {
        self.abierto = abierto;
        cx.notify();
    }

    /// Mínimo del intervalo: 1 mes o 2 días.
    fn minimo_intervalo(&self) -> i64 {
        if self.recurrencia == TipoRecurrencia::Mensual {
            1
        } else {
            2
        }
    }

    fn error_de_intervalo(&self) -> &'static str {
        if self.recurrencia == TipoRecurrencia::Mensual {
            "Introduce un número de meses igual o superior a 1."
        } else {
            "Introduce un número de días igual o superior a 2."
        }
    }

    fn leer_intervalo(&self, cx: &App) -> Option<i64> {
        self.intervalo.read(cx).texto().trim().parse::<i64>().ok().filter(|n| *n >= self.minimo_intervalo())
    }

    fn validar_intervalo(&mut self, cx: &mut Context<Self>) {
        self.error_intervalo = if self.leer_intervalo(cx).is_some() { None } else { Some(self.error_de_intervalo()) };
        cx.notify();
    }

    fn con_intervalo(&self) -> bool {
        matches!(self.recurrencia, TipoRecurrencia::CadaXDias | TipoRecurrencia::Mensual)
    }

    /// `_saveTask`.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let titulo = self.titulo.read(cx).texto().trim().to_owned();
        if titulo.is_empty() {
            return;
        }
        let mut intervalo = 1;
        if self.con_intervalo() {
            match self.leer_intervalo(cx) {
                Some(n) => intervalo = n,
                None => {
                    self.error_intervalo = Some(self.error_de_intervalo());
                    cx.notify();
                    return;
                }
            }
        }
        let datos = DatosTarea {
            titulo,
            notas: self.notas.read(cx).texto().to_owned(),
            categorias: self.categorias.clone(),
            proyecto: self.proyecto.clone(),
            programada: self.fecha.and_time(self.hora),
            prioridad: self.prioridad,
            recurrencia: self.recurrencia,
            intervalo,
            avisos: self.avisos.iter().map(|(m, i)| (*m, *i)).collect(),
            subtareas: self.subtareas.iter().map(|c| c.read(cx).texto().to_owned()).collect(),
            sincronizar: self.sincronizar,
        };
        let (tarea, padre, de_planta, hora) = (self.tarea.clone(), self.padre.clone(), self.de_planta, self.hora);
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &tarea {
                Some(id) if de_planta => e.guardar_tarea_de_planta(id, hora, &datos.avisos),
                Some(id) => e.guardar_tarea(id, &datos),
                None => {
                    e.crear_tarea(&datos, padre.as_deref());
                }
            })
        });
        self.cerrar(cx);
    }
}

/// Redibuja el editor cuando un campo gana o pierde el foco (su borde cambia).
/// Título, notas e intervalo: foco, cambios de notas y validación.
fn escuchar_campos([titulo, notas, intervalo]: [&Entity<Campo>; 3], window: &mut Window, cx: &mut Context<EditorTarea>) {
    for campo in [titulo, notas, intervalo] {
        vigilar_foco(campo, window, cx);
    }
    cx.subscribe(notas, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    cx.subscribe(intervalo, |e: &mut EditorTarea, _, _: &EventoCampo, cx| e.validar_intervalo(cx)).detach();
}

fn vigilar_foco(campo: &Entity<Campo>, window: &mut Window, cx: &mut Context<EditorTarea>) {
    let foco = campo.read(cx).focus_handle(cx);
    cx.on_focus(&foco, window, |_, _, cx| cx.notify()).detach();
    cx.on_blur(&foco, window, |_, _, cx| cx.notify()).detach();
}

/// Campo de una subtarea (`InputDecoration.collapsed`).
fn subtarea(texto: String, tema: &Tema, window: &mut Window, cx: &mut Context<EditorTarea>) -> Entity<Campo> {
    let estilo = Estilo::campo(tema);
    cx.new(|cx| Campo::new(texto, estilo, window, cx).pista("Subtarea"))
}

use gpui_kit::Focusable;

impl Render for EditorTarea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ventana = window.viewport_size();
        let ancho = (f32::from(ventana.width) - 64.0).min(980.0);
        let alto = (f32::from(ventana.height) - 44.0).min(920.0);
        let panel = panel(self, (ancho, alto), window, cx);
        let barrera = div()
            .id("barrera-editor")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    e.escape(cx);
                }
            }))
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), 0.28))
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            // Flutter redondea el margen hacia arriba: el diálogo no queda en medio píxel.
            .pt(px(((f32::from(ventana.height) - alto) / 2.0).ceil()))
            .on_mouse_down(MouseButton::Left, cx.listener(|e, _, _, cx| e.cerrar(cx)))
            .child(panel);
        div()
            .absolute()
            .child(deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(10))
            .children(formulario::desplegable_abierto(self, cx))
            .children(self.selector_fecha.clone())
            .children(self.selector_hora.clone())
            .children(self.dialogo_aviso.clone())
    }
}

/// La tarjeta del editor: cabecera, formulario con desplazamiento y pie.
fn panel(e: &mut EditorTarea, (ancho, alto): (f32, f32), window: &mut Window, cx: &mut Context<EditorTarea>) -> gpui_kit::Stateful<Div> {
    let tema = Tema::actual(cx);
    let nueva = e.tarea.is_none();
    let formulario = div()
        .id("formulario-tarea")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&e.desplazamiento)
        .child(formulario::formulario(e, window, cx));
    let pie = pie(nueva, &tema, cx);
    div()
        .id("editor-tarea")
        .relative()
        .w(px(ancho))
        .h(px(alto))
        .bg(tema.panel)
        .rounded(px(28.0))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(todo_ui_kit::superficie::borde_de_color(tema.m3_divisor, 28.0))
        .child(
            div()
                .size_full()
                .pt(px(18.0))
                .pb(px(18.0))
                .px(px(22.0))
                .flex()
                .flex_col()
                .child(cabecera(nueva, &tema, cx))
                .child(div().h(px(14.0)).flex_none())
                .child(formulario)
                .child(div().h(px(16.0)).flex_none())
                .child(pie),
        )
}

/// «Cancelar» y «Guardar», a partes iguales.
fn pie(nueva: bool, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    div()
        .flex()
        .gap(px(12.0))
        .child(
            boton::contorno("cancelar-tarea", tema)
                .flex_1()
                .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
                .on_click(cx.listener(|e, _, _, cx| e.cerrar(cx))),
        )
        .child(
            boton::relleno_de_color(
                "guardar-tarea",
                if nueva { "Guardar tarea" } else { "Guardar cambios" },
                tema.acento,
                if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) },
            )
            .flex_1()
            .on_click(cx.listener(|e, _, _, cx| e.guardar(cx))),
        )
}

/// `_dialogHeader` del editor de tareas.
fn cabecera(nueva: bool, tema: &Tema, cx: &mut Context<EditorTarea>) -> impl IntoElement {
    let titulo = if nueva { "Nueva tarea" } else { "Editar tarea" };
    let cerrar = piezas::boton_cerrar("cerrar-editor", tema).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    piezas::cabecera(titulo, "Añade solo la información que necesites.", cerrar, tema)
}

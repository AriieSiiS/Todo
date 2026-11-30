//! «Nuevo evento» o «Editar evento» (`_showCalendarEventEditor`).

use chrono::{Duration, NaiveDate, NaiveTime};
use gpui_kit::{div, prelude::*, px, AppContext, Context, Div, Entity, Focusable, Window};
use todo_aplicacion::calendario::{es_de_todo_el_dia, fin_evento};
use todo_aplicacion::calendario_cambios::DatosEvento;
use todo_ui_kit::campo::{Campo, Estilo};
use todo_ui_kit::dialogo::{self, Dialogo as Marco};
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::{boton_con_icono, fecha_corta, tinta_rellena, Dialogo, Forma, Objetivo, PRIORIDAD_CONFIRMAR};
use crate::datos::Datos;

pub(super) struct Evento {
    /// Evento que se edita; `None` para uno nuevo.
    id: Option<String>,
    titulo_guardado: String,
    titulo: Entity<Campo>,
    descripcion: Entity<Campo>,
    todo_el_dia: bool,
    dia: NaiveDate,
    /// Último día de un evento de todo el día.
    ultimo: NaiveDate,
    desde: NaiveTime,
    hasta: NaiveTime,
    confirmar_borrado: bool,
}

impl Evento {
    /// Uno nuevo va de 10:00 a 11:00.
    pub fn new(datos: &Entity<Datos>, id: Option<String>, dia: NaiveDate, window: &mut Window, cx: &mut Context<Dialogo>) -> Self {
        let guardado = id.as_deref().and_then(|id| datos.read(cx).espacio.estado.eventos.iter().find(|e| e.id == id).cloned());
        let tema = Tema::actual(cx);
        let estilo = Estilo::campo(&tema);
        let (texto_titulo, texto_descripcion) =
            guardado.as_ref().map_or((String::new(), String::new()), |e| (e.titulo.clone(), e.descripcion.clone().unwrap_or_default()));
        let titulo = cx.new(|cx| Campo::new(texto_titulo.clone(), estilo, window, cx).lineas(1, Some(1)).etiqueta("Título"));
        let descripcion = cx.new(|cx| Campo::new(texto_descripcion, estilo, window, cx).lineas(2, Some(4)).etiqueta("Descripción"));
        for campo in [&titulo, &descripcion] {
            cx.observe(campo, |_, _, cx| cx.notify()).detach();
            let foco = campo.read(cx).focus_handle(cx);
            cx.on_focus(&foco, window, |_, _, cx| cx.notify()).detach();
            cx.on_blur(&foco, window, |_, _, cx| cx.notify()).detach();
        }
        let foco = titulo.read(cx).focus_handle(cx);
        window.focus(&foco, cx);
        let mut evento = Self {
            id,
            titulo_guardado: texto_titulo,
            titulo,
            descripcion,
            todo_el_dia: false,
            dia,
            ultimo: dia,
            desde: NaiveTime::from_hms_opt(10, 0, 0).unwrap_or_default(),
            hasta: NaiveTime::from_hms_opt(11, 0, 0).unwrap_or_default(),
            confirmar_borrado: false,
        };
        if let Some(e) = guardado {
            let (inicio, fin) = (e.inicio.componentes(), fin_evento(&e));
            evento.todo_el_dia = es_de_todo_el_dia(inicio, fin);
            evento.dia = inicio.date();
            let ultimo = if evento.todo_el_dia { fin - Duration::days(1) } else { fin };
            evento.ultimo = ultimo.date().max(evento.dia);
            evento.desde = inicio.time();
            evento.hasta = fin.time();
        }
        evento
    }

    pub fn poner_fecha(&mut self, objetivo: Objetivo, dia: NaiveDate) {
        if objetivo == Objetivo::UltimoDia {
            self.ultimo = dia;
            return;
        }
        self.dia = dia;
        self.ultimo = self.ultimo.max(dia);
    }

    pub fn poner_hora(&mut self, objetivo: Objetivo, hora: NaiveTime) {
        if objetivo == Objetivo::Hasta {
            self.hasta = hora;
        } else {
            self.desde = hora;
        }
    }

    /// Lo que se guarda: todo el día va de las 00:00 del primero a las 00:00
    /// del día siguiente al último.
    fn datos(&self, cx: &Context<Dialogo>) -> DatosEvento {
        let (inicio, fin) = if self.todo_el_dia {
            (self.dia.and_time(NaiveTime::MIN), (self.ultimo + Duration::days(1)).and_time(NaiveTime::MIN))
        } else {
            (self.dia.and_time(self.desde), self.dia.and_time(self.hasta))
        };
        DatosEvento { titulo: self.titulo.read(cx).texto().to_owned(), inicio, fin, descripcion: self.descripcion.read(cx).texto().to_owned() }
    }
}

/// El evento del diálogo, para los botones.
fn con_evento(d: &mut Dialogo, f: impl FnOnce(&mut Evento)) {
    if let Forma::Evento(e) = &mut d.forma {
        f(e);
    }
}

fn guardar(d: &mut Dialogo, cx: &mut Context<Dialogo>) {
    let Forma::Evento(e) = &d.forma else { return };
    let (id, datos) = (e.id.clone(), e.datos(cx));
    d.guardar(cx, move |espacio| match id {
        Some(id) => espacio.editar_evento(&id, &datos),
        None => {
            espacio.crear_evento(&datos);
        }
    });
}

fn borrar(d: &mut Dialogo, cx: &mut Context<Dialogo>) {
    let Forma::Evento(e) = &d.forma else { return };
    let Some(id) = e.id.clone() else { return };
    d.guardar(cx, move |espacio| espacio.borrar_evento(&id));
}

pub(super) fn dibujar(e: &Evento, tema: &Tema, window: &Window, cx: &mut Context<Dialogo>) -> Div {
    let titulo = if e.id.is_some() { "Editar evento" } else { "Nuevo evento" };
    let contenido = div()
        .w(px(460.0))
        .flex()
        .flex_col()
        .child(marco::con_etiqueta(tema, &e.titulo, None, window, cx))
        .child(div().h(px(12.0)))
        .child(todo_el_dia(e, tema, cx))
        .child(fechas(e, tema, cx))
        .children((!e.todo_el_dia).then(|| div().pt(px(10.0)).child(horas(e, tema, cx))))
        .child(div().h(px(12.0)))
        .child(marco::con_etiqueta(tema, &e.descripcion, None, window, cx));
    let mut marco_ = Marco::new(titulo, contenido, Dialogo::al_cerrar(cx));
    if e.id.is_some() {
        marco_ = marco_.accion(boton::texto("borrar-evento", "Borrar", tema).on_click(cx.listener(|d, _, _, cx| {
            con_evento(d, |e| e.confirmar_borrado = true);
            cx.notify();
        })));
    }
    let marco_ = marco_
        .accion(boton::texto("cancelar-evento", "Cancelar", tema).on_click(cx.listener(|d, _, _, cx| d.cerrar(cx))))
        .accion(boton::relleno_de_color("guardar-evento", "Guardar", tema.acento, tinta_rellena(tema)).on_click(cx.listener(|d, _, _, cx| guardar(d, cx))));
    div().child(marco_).children(e.confirmar_borrado.then(|| confirmacion(e, tema, cx)))
}

/// `SwitchListTile` «Todo el día».
fn todo_el_dia(e: &Evento, tema: &Tema, cx: &mut Context<Dialogo>) -> impl IntoElement {
    div()
        .id("todo-el-dia")
        .h(px(48.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(div().flex_1().child(Texto::new("Todo el día", tema.texto_fuerte).tam(16.0)))
        .child(interruptor("interruptor-todo-el-dia", e.todo_el_dia, tema))
        .on_click(cx.listener(|d, _, _, cx| {
            con_evento(d, |e| e.todo_el_dia = !e.todo_el_dia);
            cx.notify();
        }))
}

/// El día y, en los de todo el día, «Hasta».
fn fechas(e: &Evento, tema: &Tema, cx: &mut Context<Dialogo>) -> Div {
    let (dia, ultimo) = (e.dia, e.ultimo);
    let primero = boton_con_icono("dia-evento", i::CALENDAR_TODAY_OUTLINED, fecha_corta(dia), tema)
        .flex_1()
        .on_click(cx.listener(move |d, _, _, cx| d.abrir_fecha(Objetivo::Dia, dia, NaiveDate::from_ymd_opt(2020, 1, 1).unwrap_or(dia), cx)));
    let hasta = e.todo_el_dia.then(|| {
        let boton = boton_con_icono("ultimo-dia-evento", i::EVENT_AVAILABLE_ROUNDED, format!("Hasta {}", fecha_corta(ultimo)), tema)
            .flex_1()
            .on_click(cx.listener(move |d, _, _, cx| d.abrir_fecha(Objetivo::UltimoDia, ultimo, dia, cx)));
        [div().w(px(8.0)).flex_none().into_any_element(), boton.min_w_0().into_any_element()]
    });
    div().flex().child(primero.min_w_0()).children(hasta.into_iter().flatten())
}

/// «Desde» y «Hasta» de un evento con hora.
fn horas(e: &Evento, tema: &Tema, cx: &mut Context<Dialogo>) -> Div {
    let (desde, hasta) = (e.desde, e.hasta);
    let boton = |id: &'static str, texto: &str, hora: NaiveTime, objetivo: Objetivo| {
        boton_con_icono(id, i::SCHEDULE, format!("{texto} {}", hora.format("%H:%M")), tema)
            .flex_1()
            .on_click(cx.listener(move |d, _, _, cx| d.abrir_hora(objetivo, hora, cx)))
    };
    div().flex().child(boton("desde-evento", "Desde", desde, Objetivo::Desde)).child(div().w(px(8.0)).flex_none()).child(boton(
        "hasta-evento",
        "Hasta",
        hasta,
        Objetivo::Hasta,
    ))
}

/// «¿Borrar el evento?».
fn confirmacion(e: &Evento, tema: &Tema, cx: &mut Context<Dialogo>) -> impl IntoElement {
    let cancelar = cx.weak_entity();
    let texto = format!("«{}» también se borrará de Google Calendar.", e.titulo_guardado);
    Marco::new("¿Borrar el evento?", dialogo::texto(texto, tema), move |_, cx| {
        let _ = cancelar.update(cx, |d, cx| {
            con_evento(d, |e| e.confirmar_borrado = false);
            cx.notify();
        });
    })
    .prioridad(PRIORIDAD_CONFIRMAR)
    .accion(boton::texto("cancelar-borrar-evento", "Cancelar", tema).on_click(cx.listener(|d, _, _, cx| {
        con_evento(d, |e| e.confirmar_borrado = false);
        cx.notify();
    })))
    .accion(boton::relleno_de_color("confirmar-borrar-evento", "Borrar", tema.acento, tinta_rellena(tema)).on_click(cx.listener(|d, _, _, cx| borrar(d, cx))))
}

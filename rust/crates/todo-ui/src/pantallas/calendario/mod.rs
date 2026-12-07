//! Pantalla Calendario (`calendar_page.dart`).
//!
//! - `mes`: cuadrícula de las semanas del mes con entradas arrastrables.
//! - `semana`: franjas de una hora y la fila «Todo el día».
//! - `agenda`: grupos por fechas y las tarjetas de la derecha.
//! - `lateral`: el día elegido (en Mes y Semana).
//! - `dialogos`: «Nuevo evento» o editarlo y «Reservar bloque».
//!
//! Los cambios de eventos se envían a Google Calendar si está conectado
//! (ver `crate::google`).

mod agenda;
mod dialogos;
mod lateral;
mod mes;
mod piezas;
mod semana;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime};
use gpui_kit::{div, prelude::*, px, App, Context, Div, Entity, ScrollHandle, Window};
use todo_aplicacion::calendario::mover_mes;
use todo_aplicacion::edicion_tarea::calendario_conectado;
use todo_aplicacion::Espacio;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, pagina, Tema};

use crate::datos::Datos;
use crate::editores::tarea::{Apertura, EditorTarea};
use crate::editores::Cerrar;
use dialogos::Dialogo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Modo {
    Mes,
    Semana,
    Agenda,
}

impl Modo {
    fn de_pestana(p: &str) -> Option<Self> {
        match p {
            "month" => Some(Self::Mes),
            "week" => Some(Self::Semana),
            "agenda" => Some(Self::Agenda),
            _ => None,
        }
    }

    fn texto(self) -> &'static str {
        match self {
            Self::Mes => "Mes",
            Self::Semana => "Semana",
            Self::Agenda => "Agenda",
        }
    }
}

pub struct PantallaCalendario {
    datos: Entity<Datos>,
    modo: Modo,
    /// Primer día del mes que se ve.
    mes: NaiveDate,
    elegido: NaiveDate,
    /// Entrada que se está arrastrando (se ve al 35 %).
    arrastrando: Option<String>,
    /// Alto de la cuadrícula del mes (se mide al pintar).
    alto_semanas: f32,
    /// «Ver todos» de las listas de la agenda.
    todos_vencimientos: bool,
    todos_eventos: bool,
    horas: ScrollHandle,
    dialogo: Option<Entity<Dialogo>>,
    aviso: Option<&'static str>,
    avisos: u32,
    editor_tarea: Option<Entity<EditorTarea>>,
}

impl PantallaCalendario {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let hoy = datos.read(cx).espacio.dia_logico();
        Self {
            datos,
            modo: Modo::Mes,
            mes: primero(hoy),
            elegido: hoy,
            arrastrando: None,
            alto_semanas: 600.0,
            todos_vencimientos: false,
            todos_eventos: false,
            horas: semana::desplazamiento_inicial(),
            dialogo: None,
            aviso: None,
            avisos: 0,
            editor_tarea: None,
        }
    }

    fn hoy(&self, cx: &App) -> NaiveDate {
        self.datos.read(cx).espacio.dia_logico()
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// Elige un día y muestra su mes.
    fn elegir(&mut self, dia: NaiveDate, cx: &mut Context<Self>) {
        self.elegido = dia;
        self.mes = primero(dia);
        cx.notify();
    }

    /// Flechas del mes: en la vista Mes eligen el día 1; en la agenda solo
    /// cambian el mes del calendario pequeño.
    fn mover_mes(&mut self, meses: i32, elegir_primero: bool, cx: &mut Context<Self>) {
        self.mes = mover_mes(self.mes, meses);
        if elegir_primero {
            self.elegido = self.mes;
        }
        cx.notify();
    }

    fn mover_semana(&mut self, dias: i64, cx: &mut Context<Self>) {
        let dia = self.elegido + Duration::days(dias);
        self.elegir(dia, cx);
    }

    fn poner_modo(&mut self, modo: Modo, cx: &mut Context<Self>) {
        if modo == Modo::Semana && self.modo != Modo::Semana {
            let hoy = self.hoy(cx);
            self.elegido = hoy;
            self.mes = primero(hoy);
        }
        self.modo = modo;
        if modo == Modo::Mes {
            self.mes = primero(self.elegido);
        }
        cx.notify();
    }

    /// «Nueva tarea o evento»: editor de tarea con el día elegido a las 10.
    fn nueva_tarea(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let apertura = Apertura { dia: Some(self.elegido), hora: NaiveTime::from_hms_opt(10, 0, 0), ..Default::default() };
        let editor = cx.new(|cx| EditorTarea::new(self.datos.clone(), apertura, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor_tarea = None;
            cx.notify();
        })
        .detach();
        self.editor_tarea = Some(editor);
        cx.notify();
    }

    /// «Nuevo evento» (`id` vacío) o el editor del evento.
    fn editar_evento(&mut self, id: Option<String>, dia: Option<NaiveDate>, window: &mut Window, cx: &mut Context<Self>) {
        let dia = dia.unwrap_or(self.elegido);
        let dialogo = cx.new(|cx| Dialogo::evento(self.datos.clone(), id, dia, window, cx));
        self.abrir(dialogo, cx);
    }

    /// «Reservar bloque»: sin tareas activas avisa y no abre nada.
    fn reservar(&mut self, inicio: NaiveDateTime, cx: &mut Context<Self>) {
        if self.datos.read(cx).espacio.tareas_reservables().is_empty() {
            self.avisar("Crea una tarea antes de reservar un bloque.", cx);
            return;
        }
        let dialogo = cx.new(|cx| Dialogo::bloque(self.datos.clone(), inicio, cx));
        self.abrir(dialogo, cx);
    }

    /// `SnackBar` de 4 segundos.
    fn avisar(&mut self, texto: &'static str, cx: &mut Context<Self>) {
        self.avisos += 1;
        let numero = self.avisos;
        self.aviso = Some(texto);
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.avisos == numero {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn abrir(&mut self, dialogo: Entity<Dialogo>, cx: &mut Context<Self>) {
        cx.subscribe(&dialogo, |p, _, _: &Cerrar, cx| {
            p.dialogo = None;
            cx.notify();
        })
        .detach();
        self.dialogo = Some(dialogo);
        cx.notify();
    }

    /// Lleva lo arrastrado a un día o a una franja (`_CalendarDropZone`).
    fn soltar(&mut self, carga: &piezas::Arrastrada, destino: NaiveDateTime, conservar_hora: bool, cx: &mut Context<Self>) {
        self.arrastrando = None;
        let (id, es_tarea) = (carga.id.clone(), carga.es_tarea);
        self.cambiar(cx, |e| e.reprogramar(&id, es_tarea, destino, conservar_hora));
        self.elegir(destino.date(), cx);
    }
}

fn primero(dia: NaiveDate) -> NaiveDate {
    dia.with_day(1).unwrap_or(dia)
}

impl Render for PantallaCalendario {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !cx.has_active_drag() {
            self.arrastrando = None;
        }
        let tema = Tema::actual(cx);
        let modos: Vec<Modo> = self.datos.read(cx).espacio.pestanas_calendario().into_iter().filter_map(Modo::de_pestana).collect();
        if !modos.contains(&self.modo) {
            self.modo = modos.first().copied().unwrap_or(Modo::Mes);
        }
        if primero(self.elegido) != self.mes {
            self.elegido = self.mes;
        }
        let entradas = self.datos.read(cx).espacio.entradas_calendario();
        let cuerpo = match self.modo {
            Modo::Mes => mes::vista(self, &entradas, modos.contains(&Modo::Agenda), &tema, cx).into_any_element(),
            Modo::Semana => semana::vista(self, &entradas, &tema, cx).into_any_element(),
            Modo::Agenda => agenda::vista(self, &entradas, &tema, cx).into_any_element(),
        };
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera(&tema, cx))
            .child(div().h(px(12.0)).flex_none())
            .child(fila_modos(self, &modos, &tema, cx))
            .child(div().h(px(12.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(self.dialogo.clone())
            .children(self.editor_tarea.clone())
            .children(self.aviso.map(Aviso::new))
    }
}

/// Título y los tres botones de la derecha.
fn cabecera(tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let evento = boton::secundario_cabecera("nuevo-evento", i::EVENT_ROUNDED, "Nuevo evento", tema)
        .on_click(cx.listener(|p, _, window, cx| p.editar_evento(None, None, window, cx)));
    let bloque = boton::secundario_cabecera("reservar-bloque", i::SCHEDULE_ROUNDED, "Reservar bloque", tema).on_click(cx.listener(|p, _, _, cx| {
        let inicio = p.elegido.and_time(NaiveTime::MIN);
        p.reservar(inicio, cx);
    }));
    let nueva = boton::accion_cabecera("nueva-tarea-evento", i::ADD_ROUNDED, "Nueva tarea o evento")
        .on_click(cx.listener(|p, _, window, cx| p.nueva_tarea(window, cx)));
    let botones = div().flex().items_center().child(evento).child(div().w(px(10.0))).child(bloque).child(div().w(px(10.0))).child(nueva);
    pagina::cabecera("Calendario", botones, tema)
}

/// Pestañas, navegación mensual y las acciones «Hoy» y «Sincronizar ahora».
fn fila_modos(p: &PantallaCalendario, modos: &[Modo], tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let navegacion = (p.modo == Modo::Mes).then(|| mes::navegacion(p, tema, cx));
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(18.0))
        .gap_y(px(8.0))
        .child(pestanas_modos(p, modos, tema, cx))
        .children(navegacion)
        .child(div().flex_1())
        .child(acciones_modos(p, tema, cx))
}

fn pestanas_modos(p: &PantallaCalendario, modos: &[Modo], tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let pestanas = div()
        .relative()
        .w(px(390.0))
        .max_w_full()
        .h(px(48.0))
        .flex_none()
        .flex()
        .bg(tema.panel)
        .rounded(px(16.0))
        .child(todo_ui_kit::superficie::borde(tema, 16.0));
    pestanas.children(modos.iter().map(|&modo| {
        let elegida = modo == p.modo;
        let tinta = if elegida { argb(0xFFFF_FFFF) } else { tema.texto_fuerte };
        let velo = tema.velo_raton();
        div()
            .id(modo.texto())
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(14.0))
            .cursor_pointer()
            .when(elegida, |d| d.bg(argb(piezas::VERDE)))
            .when(!elegida, |d| d.hover(move |s| s.bg(velo)))
            .child(Texto::new(modo.texto(), tinta).peso(600))
            .on_click(cx.listener(move |p, _, _, cx| p.poner_modo(modo, cx)))
    }))
}

/// «Hoy» y, con Google Calendar conectado, «Sincronizar ahora».
fn acciones_modos(p: &PantallaCalendario, tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let conectado = calendario_conectado(&p.datos.read(cx).espacio.estado);
    let elegir_hoy = cx.listener(|p, _, _, cx| {
        let hoy = p.hoy(cx);
        p.elegir(hoy, cx);
    });
    let es_mes = p.modo == Modo::Mes;
    let hoy = boton::secundario_cabecera("hoy-calendario", i::CALENDAR_TODAY_OUTLINED, "Hoy", tema).when(es_mes, |b| b.min_w(px(0.0))).on_click(elegir_hoy);
    let sincronizando = p.datos.read(cx).google.sincronizando;
    let sincronizar = conectado.then(|| {
        let texto = if sincronizando { "Sincronizando…" } else { "Sincronizar ahora" };
        let datos = p.datos.clone();
        let boton = boton::secundario_cabecera("sincronizar", i::SYNC_ROUNDED, texto, tema)
            .w_full()
            .on_click(move |_, _, cx| datos.update(cx, |d, cx| d.sincronizar_google(cx)));
        div().w(px(190.0)).flex().child(boton)
    });
    div().flex().flex_none().gap(px(10.0)).child(hoy).children(sincronizar)
}

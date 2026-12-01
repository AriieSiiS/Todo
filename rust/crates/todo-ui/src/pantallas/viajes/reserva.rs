//! «Nueva reserva» o «Editar reserva» (`_TripReservationDialog`): tipo,
//! título, fecha y hora opcionales, localizador y nota.

use std::rc::Rc;

use chrono::{NaiveDate, NaiveTime, Timelike};
use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Div, Entity, EventEmitter, Window};
use todo_aplicacion::formato;
use todo_aplicacion::viajes::DatosReserva;
use todo_dominio::viajes::TipoReserva;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::dialogo::{Accion, Dialogo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::selector_hora::{EventoHora, SelectorHora};
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::{con_etiqueta, PRIORIDAD_ENCIMA};
use crate::datos::Datos;
use crate::editores::Cerrar;

pub struct EditorReserva {
    datos: Entity<Datos>,
    viaje: String,
    /// Reserva que se edita; `None` para una nueva.
    id: Option<String>,
    tipo: TipoReserva,
    titulo: Entity<Campo>,
    localizador: Entity<Campo>,
    nota: Entity<Campo>,
    fecha: Option<NaiveDate>,
    hora: Option<NaiveTime>,
    menu_tipo: bool,
    medida: Medida,
    selector_fecha: Option<Entity<SelectorFecha>>,
    selector_hora: Option<Entity<SelectorHora>>,
}

impl EventEmitter<Cerrar> for EditorReserva {}

impl EditorReserva {
    pub fn new(datos: Entity<Datos>, viaje: String, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let guardada = id.as_deref().and_then(|id| datos.read(cx).espacio.viaje(&viaje)?.reservas.iter().find(|r| r.id == id).cloned());
        let tema = Tema::actual(cx);
        let estilo = Estilo::campo(&tema);
        let (t_titulo, t_localizador, t_nota) = guardada.as_ref().map_or_else(Default::default, |r| (r.titulo.clone(), r.localizador.clone(), r.nota.clone()));
        let titulo = cx.new(|cx| Campo::new(t_titulo, estilo, window, cx).lineas(1, Some(1)).etiqueta("Título"));
        let localizador = cx.new(|cx| Campo::new(t_localizador, estilo, window, cx).lineas(1, Some(1)).etiqueta("Localizador o referencia"));
        let nota = cx.new(|cx| Campo::new(t_nota, estilo, window, cx).lineas(1, Some(4)).etiqueta("Nota"));
        for campo in [&titulo, &localizador, &nota] {
            cx.subscribe(campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        }
        titulo.update(cx, |c, cx| c.enfocar(window, cx));
        let momento = guardada.as_ref().and_then(|r| r.fecha.as_ref()).map(|f| f.componentes());
        let hora = momento.map(|m| m.time()).filter(|h| h.hour() != 0 || h.minute() != 0);
        Self {
            datos,
            viaje,
            id,
            tipo: guardada.as_ref().map_or(TipoReserva::Activity, |r| r.tipo),
            titulo,
            localizador,
            nota,
            fecha: momento.map(|m| m.date()),
            hora,
            menu_tipo: false,
            medida: Medida::default(),
            selector_fecha: None,
            selector_hora: None,
        }
    }

    /// Empieza en la fecha elegida o en la ida del viaje.
    fn abrir_fecha(&mut self, cx: &mut Context<Self>) {
        let espacio = &self.datos.read(cx).espacio;
        let hoy = espacio.ahora().date();
        let inicial = self.fecha.or_else(|| espacio.viaje(&self.viaje).map(|v| v.ida())).unwrap_or(hoy);
        let (primera, ultima) = (NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or(hoy), NaiveDate::from_ymd_opt(2100, 1, 1).unwrap_or(hoy));
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe(&selector, |e, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.fecha = Some(*dia);
            }
            e.selector_fecha = None;
            cx.notify();
        })
        .detach();
        self.selector_fecha = Some(selector);
        cx.notify();
    }

    /// Empieza en la hora elegida o a las 9:00.
    fn abrir_hora(&mut self, cx: &mut Context<Self>) {
        let ahora = self.datos.read(cx).espacio.ahora();
        let inicial = self.hora.or(NaiveTime::from_hms_opt(9, 0, 0));
        let selector = cx.new(|_| SelectorHora::new(inicial, ahora));
        cx.subscribe(&selector, |e, _, evento: &EventoHora, cx| {
            if let EventoHora::Elegida(hora) = evento {
                e.hora = *hora;
            }
            e.selector_hora = None;
            cx.notify();
        })
        .detach();
        self.selector_hora = Some(selector);
        cx.notify();
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        let leer = |c: &Entity<Campo>| c.read(cx).texto().to_owned();
        let fecha = self.fecha.map(|d| d.and_time(self.hora.unwrap_or(NaiveTime::MIN)));
        let datos = DatosReserva { tipo: self.tipo, titulo: leer(&self.titulo), fecha, localizador: leer(&self.localizador), nota: leer(&self.nota) };
        let (viaje, id) = (self.viaje.clone(), self.id.clone());
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.guardar_reserva(&viaje, id.as_deref(), datos)));
        cx.emit(Cerrar);
    }

    /// «Sin fecha» o la fecha, y «Sin hora» o la hora (solo con fecha).
    fn fecha_y_hora(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let texto_fecha = self.fecha.map_or_else(|| "Sin fecha".to_owned(), formato::fecha_numerica_cero);
        let fecha = boton::contorno_icono_tinta("reserva-fecha", i::EVENT_ROUNDED, texto_fecha, tema)
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(|e, _, _, cx| e.abrir_fecha(cx)));
        let texto_hora = self.hora.map_or_else(|| "Sin hora".to_owned(), |h| format!("{:02}:{:02}", h.hour(), h.minute()));
        let hora = boton::contorno_icono_tinta("reserva-hora", i::SCHEDULE_ROUNDED, texto_hora, tema).flex_1().min_w_0();
        let hora = if self.fecha.is_some() { hora.on_click(cx.listener(|e, _, _, cx| e.abrir_hora(cx))) } else { hora.opacity(0.38).cursor_default() };
        div().flex().child(fecha).child(div().w(px(10.0)).flex_none()).child(hora)
    }

    fn menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.menu_tipo {
            return None;
        }
        let (yo, yo2) = (cx.weak_entity(), cx.weak_entity());
        let cerrar = Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu_tipo = false;
                cx.notify();
            });
        });
        let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
            let _ = yo2.update(cx, |e, cx| {
                e.tipo = TipoReserva::TODOS[n];
                cx.notify();
            });
        });
        let opciones = TipoReserva::TODOS.iter().map(|t| Opcion::texto(t.etiqueta()).fuerte()).collect();
        let elegida = TipoReserva::TODOS.iter().position(|t| *t == self.tipo).unwrap_or(0);
        Some(desplegable::Menu::new(opciones, elegida, self.medida.limites(), al_elegir, cerrar).prioridad(PRIORIDAD_ENCIMA + 2))
    }
}

impl Render for EditorReserva {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let tipo = desplegable::campo("reserva-tipo", &Opcion::texto(self.tipo.etiqueta()).fuerte(), None, &self.medida, &tema).on_click(cx.listener(
            |e, _, _, cx| {
                e.menu_tipo = true;
                cx.notify();
            },
        ));
        let contenido = div()
            .id("editor-reserva")
            // La etiqueta flotante del primer campo sube 9 sobre su borde:
            // sitio para ella sin mover nada, o la recortaría el desplazamiento.
            .mt(px(-9.0))
            .pt(px(9.0))
            .w(px(460.0))
            .max_h(px(f32::from(window.viewport_size().height) - 260.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(con_etiqueta(tipo, "Tipo", &tema))
            .child(div().h(px(10.0)))
            .child(marco::con_etiqueta(&tema, &self.titulo, None, window, cx))
            .child(div().h(px(10.0)))
            .child(self.fecha_y_hora(&tema, cx))
            .child(div().h(px(10.0)))
            .child(marco::con_etiqueta(&tema, &self.localizador, None, window, cx))
            .child(div().h(px(10.0)))
            .child(marco::con_etiqueta(&tema, &self.nota, None, window, cx));
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("reserva-cancelar", "Cancelar", &tema).on_click(move |_, w, cx| no(w, cx));
        let guardar =
            boton::relleno_de_color("reserva-guardar", "Guardar", tema.acento, boton::tinta_relleno(&tema)).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let titulo = if self.id.is_none() { "Nueva reserva" } else { "Editar reserva" };
        let dialogo = Dialogo::new(titulo, contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(guardar).prioridad(PRIORIDAD_ENCIMA);
        div().child(dialogo).children(self.menu(cx)).children(self.selector_fecha.clone()).children(self.selector_hora.clone())
    }
}

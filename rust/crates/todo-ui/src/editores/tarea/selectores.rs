//! Selectores de fecha y hora, y el diálogo de «Personalizar» aviso.

use chrono::{NaiveDate, NaiveTime};
use gpui_kit::{AppContext, Context, Window};
use todo_aplicacion::edicion_tarea::minutos_aviso_por_defecto;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::selector_hora::{EventoHora, SelectorHora};

use super::EditorTarea;
use crate::editores::aviso::{DialogoAviso, EventoAviso};

/// Fechas que deja elegir el editor (`firstDate` y `lastDate`).
fn limites() -> (NaiveDate, NaiveDate) {
    (NaiveDate::from_ymd_opt(2020, 1, 1).unwrap_or_default(), NaiveDate::from_ymd_opt(2035, 1, 1).unwrap_or_default())
}

impl EditorTarea {
    pub(super) fn abrir_fecha(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (primera, ultima) = limites();
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let inicial = self.fecha;
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe_in(&selector, window, |e, _, evento: &EventoFecha, window, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.fecha = *dia;
            }
            e.selector_fecha = None;
            window.focus(&e.foco, cx);
            cx.notify();
        })
        .detach();
        self.selector_fecha = Some(selector);
        cx.notify();
    }

    /// `_showTodoTimePicker`: sin hora, las ruedas empiezan en la actual.
    pub(super) fn abrir_hora(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ahora = self.datos.read(cx).espacio.ahora();
        let inicial = (self.hora != NaiveTime::MIN).then_some(self.hora);
        let selector = cx.new(|_| SelectorHora::new(inicial, ahora));
        cx.subscribe_in(&selector, window, |e, _, evento: &EventoHora, window, cx| {
            if let EventoHora::Elegida(hora) = evento {
                e.elegir_hora(*hora);
            }
            e.selector_hora = None;
            window.focus(&e.foco, cx);
            cx.notify();
        })
        .detach();
        self.selector_hora = Some(selector);
        cx.notify();
    }

    /// «Personalizar»: parte del último aviso o, sin avisos, del de Ajustes.
    pub(super) fn abrir_aviso(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let minutos = match self.avisos.keys().next_back() {
            Some(m) => *m,
            None => minutos_aviso_por_defecto(&self.datos.read(cx).espacio.estado),
        };
        let subtitulo = "Elige cuándo quieres que te avise antes de esta tarea.";
        let dialogo = cx.new(|cx| DialogoAviso::new(minutos, "Recordatorio", subtitulo, window, cx));
        cx.subscribe_in(&dialogo, window, |e, _, evento: &EventoAviso, window, cx| {
            if let EventoAviso::Elegido(minutos) = evento {
                e.avisos.entry(*minutos).or_insert(false);
                e.avisos_tocados = true;
            }
            e.dialogo_aviso = None;
            window.focus(&e.foco, cx);
            cx.notify();
        })
        .detach();
        self.dialogo_aviso = Some(dialogo);
        cx.notify();
    }

    /// Sin hora quita los avisos; con hora, si no se han tocado, pone el de
    /// «a la hora exacta».
    fn elegir_hora(&mut self, hora: Option<NaiveTime>) {
        match hora {
            None => {
                self.hora = NaiveTime::MIN;
                self.avisos.clear();
                self.avisos_tocados = true;
            }
            Some(h) => {
                self.hora = h;
                if !self.avisos_tocados {
                    self.avisos.insert(0, false);
                }
            }
        }
    }
}

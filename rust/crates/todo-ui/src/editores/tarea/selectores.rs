//! Selectores de fecha y hora del editor y lo que hacen al elegir.

use chrono::{NaiveDate, NaiveTime};
use gpui_kit::{AppContext, Context};
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::selector_hora::{EventoHora, SelectorHora};

use super::EditorTarea;

/// Fechas que deja elegir el editor (`firstDate` y `lastDate`).
fn limites() -> (NaiveDate, NaiveDate) {
    (NaiveDate::from_ymd_opt(2020, 1, 1).unwrap_or_default(), NaiveDate::from_ymd_opt(2035, 1, 1).unwrap_or_default())
}

impl EditorTarea {
    pub(super) fn abrir_fecha(&mut self, cx: &mut Context<Self>) {
        let (primera, ultima) = limites();
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let inicial = self.fecha;
        let selector = cx.new(|_| SelectorFecha::new(inicial, primera, ultima, hoy));
        cx.subscribe(&selector, |e, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.fecha = *dia;
            }
            e.selector_fecha = None;
            cx.notify();
        })
        .detach();
        self.selector_fecha = Some(selector);
        cx.notify();
    }

    /// `_showTodoTimePicker`: sin hora, las ruedas empiezan en la actual.
    pub(super) fn abrir_hora(&mut self, cx: &mut Context<Self>) {
        let ahora = self.datos.read(cx).espacio.ahora();
        let inicial = (self.hora != NaiveTime::MIN).then_some(self.hora);
        let selector = cx.new(|_| SelectorHora::new(inicial, ahora));
        cx.subscribe(&selector, |e, _, evento: &EventoHora, cx| {
            if let EventoHora::Elegida(hora) = evento {
                e.elegir_hora(*hora);
            }
            e.selector_hora = None;
            cx.notify();
        })
        .detach();
        self.selector_hora = Some(selector);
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

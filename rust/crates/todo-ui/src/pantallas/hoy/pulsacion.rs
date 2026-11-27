//! Pulsación larga en las filas (`onLongPress` de `InkWell`).
//!
//! Mantener pulsada una fila 500 ms (`kLongPressTimeout`) sin moverla más de
//! 18 px (`kTouchSlop`) empieza la selección con ella, o la alterna si ya se
//! está seleccionando. El clic que llega al soltar ya no cuenta.

use std::time::Duration;

use gpui_kit::{prelude::*, Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point};

use super::PantallaHoy;

const ESPERA: Duration = Duration::from_millis(500);
const HOLGURA: f32 = 18.0;

pub(super) struct Pulsacion {
    id: String,
    inicio: Point<Pixels>,
    numero: u64,
}

/// Añade la pulsación larga a una fila.
pub(super) fn larga<E: InteractiveElement>(fila: E, id: &str, cx: &Context<PantallaHoy>) -> E {
    let id = id.to_owned();
    fila.on_mouse_down(MouseButton::Left, cx.listener(move |p, e: &MouseDownEvent, _, cx| p.pulsar(&id, e.position, cx)))
        .on_mouse_move(cx.listener(|p, e: &MouseMoveEvent, _, _| p.mover_pulsacion(e.position)))
        .on_mouse_up(MouseButton::Left, cx.listener(|p, _, _, _| p.pulsacion = None))
        .on_mouse_up_out(MouseButton::Left, cx.listener(|p, _, _, _| p.pulsacion = None))
}

impl PantallaHoy {
    fn pulsar(&mut self, id: &str, inicio: Point<Pixels>, cx: &mut Context<Self>) {
        self.tras_pulsacion_larga = false;
        self.pulsaciones += 1;
        let numero = self.pulsaciones;
        self.pulsacion = Some(Pulsacion { id: id.to_owned(), inicio, numero });
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(ESPERA).await;
            let _ = pantalla.update(cx, |p, cx| p.cumplir_pulsacion(numero, cx));
        })
        .detach();
    }

    fn mover_pulsacion(&mut self, raton: Point<Pixels>) {
        let lejos = self.pulsacion.as_ref().is_some_and(|p| {
            let (dx, dy) = (f32::from(raton.x - p.inicio.x), f32::from(raton.y - p.inicio.y));
            (dx * dx + dy * dy).sqrt() > HOLGURA
        });
        if lejos {
            self.pulsacion = None;
        }
    }

    /// El arrastre del asa gana a la pulsación larga, como en Flutter.
    pub(super) fn cancelar_pulsacion(&mut self) {
        self.pulsacion = None;
    }

    fn cumplir_pulsacion(&mut self, numero: u64, cx: &mut Context<Self>) {
        let Some(pulsacion) = self.pulsacion.take_if(|p| p.numero == numero) else {
            return;
        };
        self.tras_pulsacion_larga = true;
        if self.seleccionando {
            self.alternar_eleccion(&pulsacion.id, cx);
        } else {
            // `_startSelection`: entra en el modo y añade la fila.
            self.seleccionando = true;
            self.elegidas.insert(pulsacion.id);
            cx.notify();
        }
    }

    /// Un clic justo después de una pulsación larga no cuenta.
    pub(super) fn clic_tras_pulsacion_larga(&mut self) -> bool {
        std::mem::take(&mut self.tras_pulsacion_larga)
    }
}

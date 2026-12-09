//! Las portadas suben un poco mientras tienen el ratón encima.

use gpui_kit::AnimationExt as _;
use gpui_kit::{div, prelude::*, px, AnyElement, Context, SharedString};

use super::PantallaBiblioteca;

/// Lo que sube una portada al pasar el ratón.
const REALCE: f32 = 4.0;

impl PantallaBiblioteca {
    pub(super) fn sobre_portada(&self, id: &str) -> Option<bool> {
        if self.sobre.0.as_deref() == Some(id) {
            Some(true)
        } else if self.sobre.1.as_deref() == Some(id) {
            Some(false)
        } else {
            None
        }
    }

    pub(super) fn poner_sobre(&mut self, id: &str, entra: bool, cx: &mut Context<Self>) {
        if entra {
            if self.sobre.0.as_deref() == Some(id) {
                return;
            }
            self.sobre = (Some(id.to_owned()), self.sobre.0.take());
        } else if self.sobre.0.as_deref() == Some(id) {
            self.sobre = (None, Some(id.to_owned()));
        } else {
            return;
        }
        cx.notify();
    }
}

/// Envuelve una portada para que suba con una animación corta mientras el
/// ratón está encima (`sobre` viene de `sobre_portada`).
pub(super) fn realzada(tarjeta: impl IntoElement, clave: &str, sobre: Option<bool>) -> AnyElement {
    con_realce(div().flex_none().relative().child(tarjeta), clave, sobre)
}

/// Sube el elemento al entrar el ratón (`Some(true)`) y lo baja al salir (`Some(false)`).
pub(super) fn con_realce<E: IntoElement + Styled + 'static>(elemento: E, clave: &str, sobre: Option<bool>) -> AnyElement {
    let Some(sube) = sobre else { return elemento.into_any_element() };
    let animacion = gpui_kit::Animation::new(std::time::Duration::from_millis(140)).with_easing(gpui_kit::ease_out_quint());
    elemento
        .with_animation(SharedString::from(format!("realce-{clave}-{sube}")), animacion, move |d, t| {
            let t = if sube { t } else { 1.0 - t };
            d.top(px(-REALCE * t))
        })
        .into_any_element()
}

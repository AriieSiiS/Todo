//! Visor con zoom y arrastre (`InteractiveViewer` con `minScale: 1` y
//! `maxScale: 4`): la rueda acerca o aleja alrededor del ratón y arrastrar
//! mueve la imagen sin salirse de su marco.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{
    canvas, div, point, prelude::*, px, Bounds, Div, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollEvent, SharedString, Stateful,
};

/// Rueda de Flutter: la escala cambia `exp(-dy / 200)`.
const FACTOR_RUEDA: f32 = 200.0;
const ESCALA_MAXIMA: f32 = 4.0;
/// Píxeles por línea de rueda (Flutter mueve unos 100 por paso de 3 líneas).
const LINEA: f32 = 33.3;

#[derive(Clone, Copy, Default)]
struct Estado {
    escala: f32,
    x: f32,
    y: f32,
    /// Punto del contenido que quedó bajo el ratón al empezar a arrastrar.
    agarre: Option<(f32, f32)>,
    marco: Bounds<Pixels>,
    /// Escala máxima (0 = la de por defecto, 4).
    maximo: f32,
    /// Solo rueda, sin mover arrastrando (`panEnabled: false`).
    sin_arrastre: bool,
}

#[derive(Clone, Default)]
pub struct Visor(Rc<Cell<Estado>>);

impl Visor {
    /// Visor con otra escala máxima y, si `arrastre` es falso, sin mover.
    pub fn new(maximo: f32, arrastre: bool) -> Self {
        Self(Rc::new(Cell::new(Estado { maximo, sin_arrastre: !arrastre, ..Default::default() })))
    }

    pub fn escala(&self) -> f32 {
        self.0.get().escala.max(1.0)
    }

    /// Vuelve al tamaño normal.
    pub fn reiniciar(&self) {
        let e = self.0.get();
        self.0.set(Estado { escala: 1.0, x: 0.0, y: 0.0, agarre: None, ..e });
    }

    /// Si está ampliado vuelve al tamaño normal; si no, amplía `aumento`
    /// veces dejando quieto el punto `raton` (clic en `_MiniZoomable`).
    pub fn alternar(&self, aumento: f32, raton: Point<Pixels>) {
        let e = self.0.get();
        if e.escala > 1.01 {
            self.reiniciar();
        } else {
            self.0.set(acercar(e, aumento, raton));
        }
    }

    pub fn dibujar(&self, id: impl Into<SharedString>, contenido: impl IntoElement) -> Stateful<Div> {
        let interior = interior(self.0.get());
        let medir = self.0.clone();
        let (rueda, agarrar, mover, soltar) = (self.0.clone(), self.0.clone(), self.0.clone(), self.0.clone());
        div()
            .id(id.into())
            .relative()
            .size_full()
            .overflow_hidden()
            .child(canvas(move |limites, _, _| medir.set(Estado { marco: limites, ..medir.get() }), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .child(interior.child(contenido))
            .on_scroll(move |ev: &ScrollEvent, window, _| {
                let dy = f32::from(ev.delta.pixel_delta(px(LINEA)).y);
                if dy != 0.0 {
                    rueda.set(acercar(rueda.get(), (-dy / FACTOR_RUEDA).exp(), ev.position));
                    window.refresh();
                }
            })
            .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, _, _| {
                let mut e = agarrar.get();
                if e.sin_arrastre {
                    return;
                }
                e.agarre = Some((f32::from(ev.position.x) - e.x, f32::from(ev.position.y) - e.y));
                agarrar.set(e);
            })
            .on_mouse_move(move |ev: &MouseMoveEvent, window, _| {
                let mut e = mover.get();
                let Some((gx, gy)) = e.agarre.filter(|_| ev.pressed_button == Some(MouseButton::Left)) else { return };
                e.x = f32::from(ev.position.x) - gx;
                e.y = f32::from(ev.position.y) - gy;
                mover.set(limitar(e));
                window.refresh();
            })
            .on_mouse_up(MouseButton::Left, move |_, _, _| soltar.set(Estado { agarre: None, ..soltar.get() }))
    }
}

/// Capa del contenido, desplazada y escalada (sin medir aún, a pantalla
/// completa).
fn interior(e: Estado) -> Div {
    let (ancho, alto) = (f32::from(e.marco.size.width), f32::from(e.marco.size.height));
    let escala = e.escala.max(1.0);
    if ancho < 1.0 {
        div().absolute().top_0().left_0().size_full()
    } else {
        div().absolute().left(px(e.x)).top(px(e.y)).w(px(ancho * escala)).h(px(alto * escala))
    }
}

/// Cambia la escala dejando quieto el punto que está bajo el ratón.
fn acercar(mut e: Estado, factor: f32, raton: Point<Pixels>) -> Estado {
    let antes = e.escala.max(1.0);
    let maximo = if e.maximo > 0.0 { e.maximo } else { ESCALA_MAXIMA };
    let despues = (antes * factor).clamp(1.0, maximo);
    let local = point(f32::from(raton.x) - f32::from(e.marco.origin.x), f32::from(raton.y) - f32::from(e.marco.origin.y));
    e.x = local.x - (local.x - e.x) * despues / antes;
    e.y = local.y - (local.y - e.y) * despues / antes;
    e.escala = despues;
    limitar(e)
}

/// El contenido siempre cubre el marco (`boundaryMargin: EdgeInsets.zero`).
fn limitar(mut e: Estado) -> Estado {
    let escala = e.escala.max(1.0);
    let (ancho, alto) = (f32::from(e.marco.size.width), f32::from(e.marco.size.height));
    e.x = e.x.clamp(ancho - ancho * escala, 0.0);
    e.y = e.y.clamp(alto - alto * escala, 0.0);
    e
}

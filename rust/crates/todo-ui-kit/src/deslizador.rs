//! Deslizador de Material 3 (`Slider`): pista de 4 px (6 la parte activa),
//! bolita de 20 y 24 px de margen en cada extremo. Mide 48 de grueso; el
//! vertical (`RotatedBox` sin ancho fijo) mide 36 × 192, con el mínimo abajo.

use std::rc::Rc;

use gpui_kit::{
    canvas, div, prelude::*, px, relative, App, Bounds, DispatchPhase, ElementId, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    SharedString, Window,
};

use crate::sombra::elevacion_1;
use crate::tema::con_alfa;
use crate::Tema;

type AlCambiar = Rc<dyn Fn(f32, &mut Window, &mut App)>;

const MARGEN: f32 = 24.0;
const BOLITA: f32 = 20.0;
const HALO: f32 = 48.0;
const LARGO_VERTICAL: f32 = 144.0 + 2.0 * MARGEN;

#[derive(Default)]
struct Estado {
    arrastrando: bool,
    pista: Bounds<Pixels>,
}

#[derive(IntoElement)]
pub struct Deslizador {
    id: SharedString,
    valor: f32,
    min: f32,
    max: f32,
    vertical: bool,
    al_cambiar: AlCambiar,
}

impl Deslizador {
    pub fn new(id: impl Into<SharedString>, valor: f32, al_cambiar: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        Self { id: id.into(), valor, min: 0.0, max: 1.0, vertical: false, al_cambiar: Rc::new(al_cambiar) }
    }

    pub fn rango(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}

/// Valor bajo el ratón dentro de la pista.
fn valor_en(posicion: Point<Pixels>, pista: Bounds<Pixels>, vertical: bool, min: f32, max: f32) -> f32 {
    let fraccion = if vertical {
        f32::from(pista.bottom() - posicion.y) / f32::from(pista.size.height).max(1.0)
    } else {
        f32::from(posicion.x - pista.left()) / f32::from(pista.size.width).max(1.0)
    };
    min + fraccion.clamp(0.0, 1.0) * (max - min)
}

/// Pista inactiva, parte activa, halo y bolita, colocados según `fraccion`.
fn piezas(vertical: bool, fraccion: f32, arrastrando: bool, grupo: &SharedString, tema: &Tema) -> [gpui_kit::Div; 4] {
    let barra = |grueso: f32| {
        let d = div().absolute().rounded(px(grueso / 2.0));
        if vertical {
            d.w(px(grueso)).left(px(-grueso / 2.0))
        } else {
            d.h(px(grueso)).top(px(-grueso / 2.0))
        }
    };
    let inactiva = barra(4.0).bg(tema.m3_contenedor_maximo);
    let inactiva = if vertical { inactiva.top_0().bottom_0() } else { inactiva.left_0().right_0() };
    let activa = barra(6.0).bg(tema.m3_primario);
    let activa = if vertical { activa.bottom_0().h(relative(fraccion)) } else { activa.left_0().w(relative(fraccion)) };
    let punto = |lado: f32| {
        let d = div().absolute().size(px(lado)).rounded_full();
        if vertical {
            d.left(px(-lado / 2.0)).top(relative(1.0 - fraccion)).mt(px(-lado / 2.0))
        } else {
            d.top(px(-lado / 2.0)).left(relative(fraccion)).ml(px(-lado / 2.0))
        }
    };
    let primario = tema.m3_primario;
    let halo = punto(HALO);
    let halo = if arrastrando { halo.bg(con_alfa(primario, 0.12)) } else { halo.group_hover(grupo.clone(), move |s| s.bg(con_alfa(primario, 0.08))) };
    let bolita = punto(BOLITA).bg(primario).shadow(elevacion_1());
    [inactiva, activa, halo, bolita]
}

/// Mide la pista y, mientras se arrastra, sigue al ratón hasta soltarlo.
fn medidor(estado: Entity<Estado>, arrastrando: bool, al_cambiar: AlCambiar, vertical: bool, (min, max): (f32, f32)) -> impl IntoElement {
    let estado_pista = estado.clone();
    canvas(
        move |limites, _, cx| estado_pista.update(cx, |e, _| e.pista = limites),
        move |_, _, window, _| {
            if !arrastrando {
                return;
            }
            let (mover, soltar) = (estado.clone(), estado.clone());
            window.on_mouse_event(move |ev: &MouseMoveEvent, fase, window, cx| {
                if fase == DispatchPhase::Bubble {
                    let pista = mover.read(cx).pista;
                    al_cambiar(valor_en(ev.position, pista, vertical, min, max), window, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, fase, _, cx| {
                if fase == DispatchPhase::Bubble {
                    soltar.update(cx, |e, cx| {
                        e.arrastrando = false;
                        cx.notify();
                    });
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl RenderOnce for Deslizador {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let estado = window.use_keyed_state(ElementId::Name(self.id.clone()), cx, |_, _| Estado::default());
        let arrastrando = estado.read(cx).arrastrando;
        let (vertical, min, max) = (self.vertical, self.min, self.max);
        let fraccion = if max > min { ((self.valor - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
        let grupo = SharedString::from(format!("deslizador-{}", self.id));
        let medidor = medidor(estado.clone(), arrastrando, self.al_cambiar.clone(), vertical, (min, max));
        let pista = div().absolute().child(medidor).children(piezas(vertical, fraccion, arrastrando, &grupo, &tema));
        let pista = if vertical {
            pista.top(px(MARGEN)).bottom(px(MARGEN)).left(relative(0.5)).w(px(0.0))
        } else {
            pista.left(px(MARGEN)).right(px(MARGEN)).top(relative(0.5)).h(px(0.0))
        };
        let al_pulsar = self.al_cambiar.clone();
        let raiz = div()
            .id(ElementId::Name(self.id))
            .group(grupo)
            .relative()
            .flex_none()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
                let pista = estado.update(cx, |e, cx| {
                    e.arrastrando = true;
                    cx.notify();
                    e.pista
                });
                al_pulsar(valor_en(ev.position, pista, vertical, min, max), window, cx);
            })
            .child(pista);
        if vertical {
            raiz.w(px(36.0)).h(px(LARGO_VERTICAL))
        } else {
            raiz.w_full().h(px(48.0))
        }
    }
}

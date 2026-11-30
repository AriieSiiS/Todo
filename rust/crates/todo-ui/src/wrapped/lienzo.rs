//! Lienzo lógico de 360 × 640 de cada diapositiva (`wrapped_piezas.dart`):
//! todo tamaño pasa por `Lienzo::px`, que lo escala al hueco real, y las
//! animaciones dependen del avance `t` (0 → 1).

use gpui_kit::{div, prelude::*, px, AnyElement, Div, Pixels, Rgba};
use todo_ui_kit::fuentes;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;

pub const ANCHO: f32 = 360.0;
pub const ALTO: f32 = 640.0;

pub const BLANCO: Rgba = Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };

/// Blanco con opacidad (`Colors.white70` = 0,7…).
pub fn blanco(alfa: f32) -> Rgba {
    con_alfa(BLANCO, alfa)
}

pub fn color(valor: u32) -> Rgba {
    argb(valor)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curva {
    SalidaCubica,
    SalidaExpo,
    SalidaAtras,
    Lineal,
    EntradaSalida,
    /// `Curves.elasticOut` (periodo 0,4).
    Elastica,
}

impl Curva {
    pub fn aplicar(self, x: f32) -> f32 {
        match self {
            Curva::SalidaCubica => 1.0 - (1.0 - x).powi(3),
            Curva::SalidaExpo => {
                if x >= 1.0 {
                    1.0
                } else {
                    1.0 - 2f32.powf(-10.0 * x)
                }
            }
            Curva::SalidaAtras => {
                let (c1, c3) = (1.70158, 2.70158);
                1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
            }
            Curva::Lineal => x,
            Curva::Elastica => {
                if x <= 0.0 || x >= 1.0 {
                    x.clamp(0.0, 1.0)
                } else {
                    2f32.powf(-10.0 * x) * ((x - 0.1) * std::f32::consts::TAU / 0.4).sin() + 1.0
                }
            }
            Curva::EntradaSalida => {
                if x < 0.5 {
                    4.0 * x * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
                }
            }
        }
    }
}

/// Avance suavizado de `t` entre `desde` y `hasta` (0 → 1).
pub fn tramo(t: f32, desde: f32, hasta: f32, curva: Curva) -> f32 {
    if hasta <= desde {
        return if t >= hasta { 1.0 } else { 0.0 };
    }
    curva.aplicar(((t - desde) / (hasta - desde)).clamp(0.0, 1.0))
}

/// Movimiento de `Aparece`: duración y desplazamiento de partida.
#[derive(Clone, Copy, Debug)]
pub struct Mov {
    pub duracion: f32,
    pub dy: f32,
    pub dx: f32,
}

impl Default for Mov {
    fn default() -> Self {
        Mov { duracion: 0.16, dy: 26.0, dx: 0.0 }
    }
}

/// Escala y avance de una diapositiva mientras se dibuja.
#[derive(Clone, Copy, Debug)]
pub struct Lienzo {
    /// Píxeles reales por píxel lógico.
    pub k: f32,
    pub t: f32,
}

impl Lienzo {
    pub fn px(&self, v: f32) -> Pixels {
        px(v * self.k)
    }

    pub fn tramo(&self, desde: f32, hasta: f32) -> f32 {
        tramo(self.t, desde, hasta, Curva::SalidaCubica)
    }

    pub fn tramo_con(&self, desde: f32, hasta: f32, curva: Curva) -> f32 {
        tramo(self.t, desde, hasta, curva)
    }

    /// Un leve vaivén continuo para que nada quede del todo quieto.
    pub fn vaiven(&self, amplitud: f32) -> f32 {
        (self.t * std::f32::consts::PI * 2.0).sin() * amplitud
    }

    /// `Aparece`: fundido y desplazamiento a partir de `desde`.
    pub fn aparece(&self, desde: f32, hijo: impl IntoElement) -> Div {
        self.aparece_con(desde, Mov::default(), hijo)
    }

    pub fn aparece_con(&self, desde: f32, mov: Mov, hijo: impl IntoElement) -> Div {
        let v = self.tramo(desde, desde + mov.duracion);
        div().relative().top(self.px(mov.dy * (1.0 - v))).left(self.px(mov.dx * (1.0 - v))).opacity(v).child(hijo)
    }

    /// `TextoRevelado`: palabra a palabra, cada una con su `Aparece`.
    pub fn revelado(&self, texto: &str, desde: f32, paso: f32, estilo: impl Fn(String) -> Texto) -> Div {
        let palabras: Vec<&str> = texto.split(' ').collect();
        let ultima = palabras.len().saturating_sub(1);
        let mov = Mov { duracion: 0.12, dy: 14.0, dx: 0.0 };
        let piezas = palabras.iter().enumerate().map(|(i, p)| {
            let palabra = if i < ultima { format!("{p}\u{a0}") } else { (*p).to_owned() };
            self.aparece_con(desde + i as f32 * paso, mov, estilo(palabra))
        });
        div().flex().flex_wrap().children(piezas)
    }

    /// `Contador`: número que cuenta hacia arriba.
    pub fn contador(&self, desde: f32, valor: f64, formato: impl Fn(f64) -> String, estilo: impl Fn(String) -> Texto) -> Div {
        let v = self.tramo_con(desde, desde + 0.3, Curva::SalidaExpo);
        div().opacity(self.tramo(desde, desde + 0.05)).child(estilo(formato(valor * f64::from(v))))
    }

    /// Bricolage Grotesque (`TipografiaWrapped.titular`).
    pub fn titular(&self, texto: impl Into<gpui_kit::SharedString>, tam: f32) -> Texto {
        Texto::new(texto, BLANCO).familia(fuentes::BRICOLAGE).tam(tam * self.k).peso(800).alto(0.95).espaciado(-1.2 * self.k)
    }

    /// Fraunces en cursiva (`TipografiaWrapped.serif`).
    pub fn serif(&self, texto: impl Into<gpui_kit::SharedString>, tam: f32) -> Texto {
        Texto::new(texto, BLANCO).familia(fuentes::FRAUNCES).tam(tam * self.k).peso(500).alto(1.25).espaciado(0.0).cursiva()
    }

    /// Fraunces sin cursiva, de peso 600.
    pub fn serif_recta(&self, texto: impl Into<gpui_kit::SharedString>, tam: f32) -> Texto {
        Texto::new(texto, BLANCO).familia(fuentes::FRAUNCES).tam(tam * self.k).peso(600).alto(1.25).espaciado(0.0)
    }

    /// Plus Jakarta Sans (`TipografiaWrapped.texto`).
    pub fn texto(&self, texto: impl Into<gpui_kit::SharedString>, tam: f32) -> Texto {
        Texto::new(texto, BLANCO).familia(fuentes::SANS).tam(tam * self.k).peso(500).alto(1.3).espaciado(0.0)
    }

    /// Mayúsculas espaciadas (`TipografiaWrapped.etiqueta`).
    pub fn etiqueta(&self, texto: &str, color: Rgba) -> Texto {
        self.texto(texto.to_uppercase(), 11.0).peso(800).espaciado(2.6 * self.k).color(color)
    }

    /// Hueco vertical u horizontal.
    pub fn alto(&self, v: f32) -> Div {
        div().flex_none().h(self.px(v))
    }

    pub fn ancho(&self, v: f32) -> Div {
        div().flex_none().w(self.px(v))
    }
}

/// Atajo para dar a un elemento su tipo de lista.
pub fn cualquiera(e: impl IntoElement) -> AnyElement {
    e.into_any_element()
}

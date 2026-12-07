//! Elemento GPUI que dibuja un `Texto` como Flutter.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{
    fill, point, px, size, App, AvailableSpace, Bounds, Element, ElementId, FocusHandle, GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels, Size,
    Style, Window,
};

use super::forma::{maquetar, medir, minimo, tamano, Dato, Forma};
use super::maquetar::Glifo;
use super::seleccion::{Fila, Seleccion};
use super::{Alineacion, Texto};
use crate::campo::marcas::{SUBRAYADO, TACHADO};

pub struct ElementoTexto {
    texto: Texto,
    forma: Rc<RefCell<Option<Forma>>>,
    seleccion: Option<(Rc<RefCell<Seleccion>>, FocusHandle)>,
}

impl ElementoTexto {
    pub fn new(texto: Texto) -> Self {
        Self { texto, forma: Rc::new(RefCell::new(None)), seleccion: None }
    }

    pub(super) fn con_seleccion(texto: Texto, seleccion: Rc<RefCell<Seleccion>>, foco: FocusHandle) -> Self {
        let mut elemento = Self::new(texto);
        elemento.seleccion = Some((seleccion, foco));
        elemento
    }
}

impl Element for ElementoTexto {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, _: &mut App) -> (LayoutId, ()) {
        *self.forma.borrow_mut() = Some(medir(&self.texto, window));
        let (forma, texto) = (self.forma.clone(), self.texto.clone());
        let id = window.request_measured_layout(Style::default(), move |conocido, disponible, _, _| {
            let guardada = forma.borrow();
            let Some(f) = guardada.as_ref() else {
                return Size::default();
            };
            let ancho = conocido.width.map(f32::from).or(match disponible.width {
                AvailableSpace::Definite(a) => Some(f32::from(a)),
                AvailableSpace::MinContent => Some(minimo(&texto, f)),
                AvailableSpace::MaxContent => None,
            });
            let mut medida = tamano(f, &maquetar(&texto, f, ancho));
            if let Some(a) = ancho {
                medida.width = medida.width.min(px(a.ceil()));
            }
            medida
        });
        (id, ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, limites: Bounds<Pixels>, _: &mut (), _: &mut Window, _: &mut App) {
        if let Some(forma) = self.forma.borrow_mut().as_mut() {
            forma.lineas = maquetar(&self.texto, forma, Some(f32::from(limites.size.width)));
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        limites: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let guardada = self.forma.borrow();
        let Some(forma) = guardada.as_ref() else {
            return;
        };
        let mut seleccion = self.seleccion.as_ref().map(|(s, foco)| (s.borrow_mut(), foco.is_focused(window)));
        if let Some((s, _)) = &mut seleccion {
            s.filas.clear();
        }
        for (fila, (n, linea)) in forma.lineas.iter().enumerate() {
            let arriba = f32::from(limites.origin.y) + forma.alto_linea * fila as f32;
            let base = arriba + forma.ascenso;
            let libre = f32::from(limites.size.width) - linea.ancho;
            let izquierda = f32::from(limites.origin.x)
                + match self.texto.alineacion {
                    Alineacion::Inicio => 0.0,
                    Alineacion::Centro => libre / 2.0,
                    Alineacion::Fin => libre,
                };
            let glifos = &forma.parrafos[*n][linea.inicio..linea.fin];
            if let Some((s, enfocado)) = &mut seleccion {
                marcar_seleccion(s, *enfocado, glifos, (izquierda, arriba, forma.alto_linea), window);
            }
            let x = pintar(glifos, (izquierda, base), forma.engorde, &self.texto, window);
            if linea.puntos {
                pintar(&forma.puntos, (x, base), forma.engorde, &self.texto, window);
            }
            if self.texto.tachado {
                rayar(izquierda, base - self.texto.tam * 0.3, linea.ancho, &self.texto, window);
            }
            if self.texto.subrayado {
                rayar(izquierda, base + self.texto.tam * 0.12, linea.ancho, &self.texto, window);
            }
        }
    }
}

/// Guarda dónde cae cada carácter de la fila (para saber qué se pulsa) y
/// pinta el fondo de lo seleccionado si el texto tiene el foco.
fn marcar_seleccion(s: &mut Seleccion, enfocado: bool, glifos: &[Glifo<Dato>], (izquierda, arriba, alto): (f32, f32, f32), window: &mut Window) {
    let rango = s.rango();
    let mut x = izquierda;
    let mut puntos = Vec::with_capacity(glifos.len() + 1);
    for g in glifos {
        puntos.push((x, g.dato.indice));
        if enfocado && !rango.is_empty() && g.dato.indice < rango.end && g.dato.fin > rango.start {
            let limites = Bounds { origin: point(px(x), px(arriba)), size: size(px(g.avance.max(0.0)), px(alto)) };
            window.paint_quad(fill(limites, crate::tema::argb(0x8070_9FCE)));
        }
        x += g.avance;
    }
    if let Some(g) = glifos.last() {
        puntos.push((x, g.dato.fin));
        s.filas.push(Fila { arriba, alto, puntos });
    }
}

/// Pinta los glifos desde `x` sobre la línea base; con `engorde` repite cada uno desplazado a
/// ambos lados para engordar el trazo sin mover los avances.
fn pintar(glifos: &[Glifo<Dato>], (mut x, base): (f32, f32), engorde: f32, t: &Texto, window: &mut Window) -> f32 {
    let color: Hsla = t.color.into();
    let pasadas: &[(f32, f32)] = if engorde > 0.0 { &[(-0.5, 0.0), (0.5, 0.0), (0.0, -0.5), (0.0, 0.5)] } else { &[(0.0, 0.0)] };
    for g in glifos {
        for (dx, dy) in pasadas {
            let origen = point(px(x + dx * engorde), px(base + dy * engorde));
            let _ = if g.dato.emoji {
                window.paint_emoji(origen, g.dato.fuente, g.dato.id, px(t.tam))
            } else {
                window.paint_glyph(origen, g.dato.fuente, g.dato.id, px(t.tam), color)
            };
        }
        if g.dato.marcas & TACHADO != 0 && !t.tachado {
            rayar(x, base - t.tam * 0.3, g.avance, t, window);
        }
        if g.dato.marcas & SUBRAYADO != 0 && !t.subrayado {
            rayar(x, base + t.tam * 0.12, g.avance, t, window);
        }
        x += g.avance;
    }
    x
}

/// Raya del tachado (a media altura de las minúsculas) o del subrayado
/// (algo por debajo de la línea base), centrada en `y`.
fn rayar(x: f32, y: f32, ancho: f32, t: &Texto, window: &mut Window) {
    let grosor = (t.tam / 14.0).max(1.0);
    let limites = Bounds { origin: point(px(x), px(y - grosor / 2.0)), size: size(px(ancho), px(grosor)) };
    window.paint_quad(fill(limites, t.color));
}

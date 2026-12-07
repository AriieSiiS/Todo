//! Elemento GPUI que dibuja un `Texto` como Flutter.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{
    fill, point, px, size, App, AvailableSpace, Bounds, Element, ElementId, FontId, FontWeight, GlobalElementId, GlyphId, Hsla, InspectorElementId, LayoutId,
    FocusHandle, Pixels, Size, Style, TextRun, Window,
};

use super::maquetar::{self, Glifo, Linea};
use super::{Alineacion, Texto};
use super::seleccion::{Fila, Seleccion};
use crate::campo::marcas::{CURSIVA, NEGRITA, SUBRAYADO, TACHADO};
use crate::fuentes;

#[derive(Clone, Copy, Debug)]
struct Dato {
    fuente: FontId,
    id: GlyphId,
    emoji: bool,
    marcas: u8,
    indice: usize,
    fin: usize,
}

/// Glifos medidos una vez y líneas del último ancho maquetado.
struct Forma {
    parrafos: Vec<Vec<Glifo<Dato>>>,
    puntos: Vec<Glifo<Dato>>,
    /// Grosor extra de la negrita simulada (0 si no hay).
    engorde: f32,
    ascenso: f32,
    alto_linea: f32,
    lineas: Vec<(usize, Linea)>,
}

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

/// La fuente con que se mide: la familia «base» es el regular (y se engorda
/// al pintar).
fn fuente_de(t: &Texto) -> gpui_kit::Font {
    let base = t.familia == fuentes::SANS_BASE;
    let mut fuente = fuentes::fuente(if base { fuentes::SANS } else { fuentes::familia_real(t.familia) });
    fuente.weight = if base { FontWeight::NORMAL } else { t.peso };
    if t.cursiva {
        fuente.style = gpui_kit::FontStyle::Italic;
    }
    if t.tabular {
        fuente.features = gpui_kit::FontFeatures(std::sync::Arc::new(vec![("kern".into(), 1), ("tnum".into(), 1)]));
    }
    fuente
}

fn medir(t: &Texto, window: &mut Window) -> Forma {
    let base = t.familia == fuentes::SANS_BASE;
    let fuente = fuente_de(t);
    let engorde = if base && t.peso.0 >= 600.0 { engorde(t.tam) } else { 0.0 };
    let sistema = window.text_system().clone();
    let id = sistema.resolve_font(&fuente);
    let tam = px(t.tam);
    let ascenso = f32::from(sistema.ascent(id, tam));
    let descenso = f32::from(sistema.descent(id, tam)).abs();
    let natural = ascenso + descenso;
    // Flutter deja cada línea en píxeles enteros (redondeo al par: 22,5 → 22).
    let alto_linea = t.alto.map_or(natural, |a| a * t.tam).round_ties_even();
    let color: Hsla = t.color.into();
    let forma_glifos = |texto: &str, inicio: usize| -> Vec<Glifo<Dato>> {
        let marcas = |i| t.tramos.iter().find(|tramo| tramo.rango.contains(&i)).map_or(0, |tramo| tramo.formato.bits);
        let corrida = |len, bits| {
            let mut font = fuente.clone();
            if bits & NEGRITA != 0 {
                font.weight = FontWeight::BOLD;
            }
            if bits & CURSIVA != 0 {
                font.style = gpui_kit::FontStyle::Italic;
            }
            TextRun { len, font, color, background_color: None, underline: None, strikethrough: None }
        };
        let plana = [corrida(texto.len(), 0)];
        let mut corridas = Vec::new();
        if !t.tramos.is_empty() && inicio != usize::MAX {
            let mut desde = 0;
            let mut bits = marcas(inicio);
            for (indice, _) in texto.char_indices().skip(1) {
                let siguientes = marcas(inicio + indice);
                if bits != siguientes {
                    corridas.push(corrida(indice - desde, bits));
                    desde = indice;
                    bits = siguientes;
                }
            }
            corridas.push(corrida(texto.len() - desde, bits));
        }
        let estilos = if corridas.is_empty() { &plana[..] } else { &corridas[..] };
        let linea = sistema.layout_line(texto, tam, estilos, None);
        let mut glifos: Vec<(f32, usize, Dato)> = Vec::new();
        for run in &linea.runs {
            for g in &run.glyphs {
                let marcas = marcas(inicio.saturating_add(g.index));
                glifos.push((f32::from(g.position.x), g.index, Dato {
                    fuente: run.font_id, id: g.id, emoji: g.is_emoji, marcas, indice: inicio.saturating_add(g.index), fin: 0,
                }));
            }
        }
        let ancho = f32::from(linea.width);
        (0..glifos.len())
            .map(|i| {
                let (x, indice, mut dato) = glifos[i];
                let fin = glifos[i + 1..].iter().find(|g| g.1 > indice).map_or(texto.len(), |g| g.1);
                dato.fin = inicio.saturating_add(fin);
                let siguiente = glifos.get(i + 1).map_or(ancho, |g| g.0);
                let espacio = texto[indice..].starts_with(' ');
                Glifo { dato, avance: siguiente - x + t.espaciado, espacio }
            })
            .collect()
    };
    let mut inicio = 0;
    let parrafos = t
        .contenido
        .split('\n')
        .map(|texto| {
            let glifos = forma_glifos(texto, inicio);
            inicio += texto.len() + 1;
            glifos
        })
        .collect();
    let puntos = forma_glifos("…", usize::MAX);
    // La altura sobrante (o que falta) se reparte a partes iguales arriba y
    // abajo, como hace Flutter con estas fuentes.
    let ascenso = ascenso + (alto_linea - natural) / 2.0;
    Forma { parrafos, puntos, engorde, ascenso, alto_linea, lineas: Vec::new() }
}

/// Grosor que añade Skia a la negrita simulada: 1/24 del tamaño a 9 px y
/// 1/32 a 36 px, interpolado en medio.
pub(crate) fn engorde(tam: f32) -> f32 {
    let t = ((tam - 9.0) / 27.0).clamp(0.0, 1.0);
    tam * (1.0 / 24.0 + t * (1.0 / 32.0 - 1.0 / 24.0))
}

fn maquetar(t: &Texto, forma: &Forma, ancho: Option<f32>) -> Vec<(usize, Linea)> {
    let ancho_puntos: f32 = forma.puntos.iter().map(|g| g.avance).sum();
    let mut lineas = Vec::new();
    for (n, parrafo) in forma.parrafos.iter().enumerate() {
        let corte = if t.una_linea { None } else { ancho };
        lineas.extend(maquetar::partir(parrafo, corte).into_iter().map(|l| (n, l)));
    }
    let (Some(max), Some(ancho)) = (t.lineas, ancho) else {
        return lineas;
    };
    let ultima = max.max(1) - 1;
    let sobra = lineas.len() > max;
    let Some(&(n, linea)) = lineas.get(ultima) else {
        return lineas;
    };
    if sobra || linea.ancho > ancho + 0.01 {
        lineas.truncate(ultima);
        lineas.push((n, maquetar::recortar(&forma.parrafos[n], linea.inicio, ancho, ancho_puntos)));
    }
    lineas
}

/// Alto en `ancho` y si sobran líneas.
pub(crate) fn medida(t: &Texto, ancho: f32, window: &mut Window) -> (f32, bool) {
    let forma = medir(t, window);
    let lineas = maquetar(t, &forma, Some(ancho));
    let todas = forma.parrafos.iter().map(|p| maquetar::partir(p, (!t.una_linea).then_some(ancho)).len()).sum::<usize>();
    (forma.alto_linea * lineas.len() as f32, todas > lineas.len() || lineas.iter().any(|(_, l)| l.puntos))
}

/// Ancho de la línea más larga, cortando en `maximo` si se da.
pub(crate) fn ancho(t: &Texto, maximo: Option<f32>, window: &mut Window) -> f32 {
    let forma = medir(t, window);
    maquetar(t, &forma, maximo).iter().map(|(_, l)| l.ancho).fold(0.0, f32::max)
}

fn tamano(forma: &Forma, lineas: &[(usize, Linea)]) -> Size<Pixels> {
    let ancho = lineas.iter().map(|(_, l)| l.ancho).fold(0.0, f32::max);
    size(px(ancho.ceil()), px(forma.alto_linea * lineas.len() as f32))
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
                let rango = s.rango();
                let mut x = izquierda;
                let mut puntos = Vec::with_capacity(glifos.len() + 1);
                for g in glifos {
                    puntos.push((x, g.dato.indice));
                    if *enfocado && !rango.is_empty() && g.dato.indice < rango.end && g.dato.fin > rango.start {
                        let limites = Bounds { origin: point(px(x), px(arriba)), size: size(px(g.avance.max(0.0)), px(forma.alto_linea)) };
                        window.paint_quad(fill(limites, crate::tema::argb(0x8070_9FCE)));
                    }
                    x += g.avance;
                }
                if let Some(g) = glifos.last() {
                    puntos.push((x, g.dato.fin));
                    s.filas.push(Fila { arriba, alto: forma.alto_linea, puntos });
                }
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

/// Ancho mínimo: 0 si es de una línea (se recorta), si no la palabra más larga.
fn minimo(t: &Texto, forma: &Forma) -> f32 {
    if t.una_linea {
        return 0.0;
    }
    forma.parrafos.iter().map(|p| maquetar::palabra_mas_larga(p)).fold(0.0, f32::max)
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

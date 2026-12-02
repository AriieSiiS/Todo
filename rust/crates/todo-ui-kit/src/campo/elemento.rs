//! Elemento que dibuja el campo: selección, letras, pista y cursor.

use gpui_kit::{
    fill, point, px, relative, size, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Rgba, Size, Style, Window,
};

use super::forma::{self, Forma};
use super::marcas::{Tramo, CODIGO, SUBRAYADO, TACHADO};
use super::{Campo, Estilo};

pub struct ElementoCampo {
    campo: Entity<Campo>,
}

impl ElementoCampo {
    pub fn new(campo: Entity<Campo>) -> Self {
        Self { campo }
    }
}

/// Lo que hace falta para medir sin tocar la entidad.
#[derive(Clone)]
struct Datos {
    texto: String,
    pista: String,
    estilo: super::Estilo,
    tramos: Vec<Tramo>,
    min: usize,
    max: Option<usize>,
    recorte: bool,
    oculto: bool,
    /// Se ve la etiqueta dentro (vacío y sin foco): en un campo de varias
    /// líneas va centrada en vertical (`alignLabelWithHint: false`).
    etiqueta_dentro: bool,
}

impl Datos {
    fn de(campo: &Campo, window: &Window) -> Self {
        let pista = campo.pista_visible(window).to_string();
        Self {
            texto: campo.texto.clone(),
            pista,
            estilo: campo.estilo,
            tramos: campo.tramos.clone(),
            min: campo.min_lineas,
            max: campo.max_lineas,
            recorte: campo.recorte,
            oculto: campo.oculto,
            etiqueta_dentro: !campo.etiqueta.is_empty() && !campo.etiqueta_arriba(window),
        }
    }

    fn medir(&self, ancho: f32, window: &mut Window) -> (Forma, Option<Forma>) {
        let corte = (self.max != Some(1)).then_some(ancho);
        let forma = if self.oculto {
            forma::medir_oculto(&self.texto, &self.estilo, corte, window)
        } else {
            forma::medir(&self.texto, &self.estilo, &self.tramos, corte, window)
        };
        let pista = (self.texto.is_empty() && !self.pista.is_empty()).then(|| forma::medir(&self.pista, &self.estilo.de_pista(), &[], corte, window));
        (forma, pista)
    }

    /// Líneas visibles: las del texto (o la pista) entre el mínimo y el máximo.
    fn filas(&self, forma: &Forma, pista: Option<&Forma>) -> usize {
        let n = pista.map_or(forma.lineas.len(), |p| p.lineas.len().max(forma.lineas.len()));
        n.max(self.min).min(self.max.unwrap_or(usize::MAX))
    }

    /// Interlineado que se quita arriba y abajo con `recorte`.
    fn recorte(&self, forma: &Forma) -> f32 {
        if self.recorte {
            (forma.alto_linea - forma.natural).max(0.0)
        } else {
            0.0
        }
    }
}

pub struct Pintura {
    forma: Forma,
    pista: Option<Forma>,
    /// Cuánto se baja la pista (la etiqueta centrada).
    bajada_pista: f32,
}

impl Element for ElementoCampo {
    type RequestLayoutState = ();
    type PrepaintState = Pintura;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let datos = Datos::de(self.campo.read(cx), window);
        let mut estilo = Style::default();
        estilo.size.width = relative(1.0).into();
        let id = window.request_measured_layout(estilo, move |conocido, disponible, window, _| {
            let ancho = conocido.width.map(f32::from).unwrap_or(match disponible.width {
                AvailableSpace::Definite(a) => f32::from(a),
                _ => 0.0,
            });
            let (forma, pista) = datos.medir(ancho, window);
            let filas = datos.filas(&forma, pista.as_ref());
            Size { width: px(ancho), height: px(forma.alto_linea * filas as f32 - datos.recorte(&forma)) }
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        limites: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Pintura {
        let datos = Datos::de(self.campo.read(cx), window);
        let ancho = f32::from(limites.size.width);
        let (forma, pista) = datos.medir(ancho, window);
        let alto = f32::from(limites.size.height);
        let ajuste = datos.recorte(&forma) / 2.0;
        self.campo.update(cx, |c, _| {
            c.ajuste_y = ajuste;
            c.desplazamiento = desplazamiento(c, &forma, ancho, alto + ajuste * 2.0);
            c.forma = Some(forma.clone());
            c.limites = Some(limites);
        });
        let bajada_pista = match &pista {
            Some(p) if datos.etiqueta_dentro && datos.max != Some(1) => ((alto - p.alto_linea * p.lineas.len() as f32) / 2.0).max(0.0),
            _ => 0.0,
        };
        Pintura { forma, pista, bajada_pista }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        limites: Bounds<Pixels>,
        _: &mut (),
        pintura: &mut Pintura,
        window: &mut Window,
        cx: &mut App,
    ) {
        let campo = self.campo.read(cx);
        let foco = campo.foco.clone();
        let enfocado = foco.is_focused(window);
        let (dx, dy) = campo.desplazamiento;
        let origen = (f32::from(limites.left()) - dx, f32::from(limites.top()) - dy - campo.ajuste_y);
        let seleccion = campo.seleccion.clone();
        let marcado = campo.marcado.clone();
        let cursor = campo.cursor();
        let ver_cursor = enfocado && campo.cursor_visible && seleccion.is_empty();
        let estilo = campo.estilo;
        window.handle_input(&foco, ElementInputHandler::new(limites, self.campo.clone()), cx);
        window.with_content_mask(Some(ContentMask { bounds: limites }), |window| {
            let forma = &pintura.forma;
            if !seleccion.is_empty() {
                pintar_rango(forma, &seleccion, (origen.0, origen.1, forma.alto_linea), estilo.seleccion, window);
            }
            match &pintura.pista {
                Some(pista) => pintar_letras(pista, (origen.0, origen.1 + pintura.bajada_pista), &estilo.de_pista(), window),
                None => pintar_letras(forma, origen, &estilo, window),
            }
            if let Some(marcado) = marcado {
                pintar_rango(forma, &marcado, (origen.0, origen.1 + forma.alto_linea - 2.0, 1.0), estilo.color, window);
            }
            if ver_cursor {
                let fila = forma.linea_de(cursor);
                let x = origen.0 + forma.x_de(cursor);
                let y = origen.1 + forma.alto_linea * fila as f32;
                let caja = Bounds { origin: point(px(x), px(y)), size: size(px(2.0), px(forma.alto_linea)) };
                window.paint_quad(fill(caja, estilo.cursor));
            }
        });
    }
}

/// Mueve el texto para que el cursor se vea siempre (en horizontal si es de
/// una línea, en vertical si tiene más líneas de las que caben).
fn desplazamiento(c: &Campo, forma: &Forma, ancho: f32, alto: f32) -> (f32, f32) {
    let cursor = c.cursor();
    let (mut dx, mut dy) = c.desplazamiento;
    if c.una_linea() {
        let x = forma.x_de(cursor);
        let total = forma.lineas.first().map_or(0.0, |l| l.ancho);
        dx = dx.min(x).max(x + 2.0 - ancho).min((total + 2.0 - ancho).max(0.0)).max(0.0);
        dy = 0.0;
    } else {
        let arriba = forma.alto_linea * forma.linea_de(cursor) as f32;
        dy = dy.min(arriba).max(arriba + forma.alto_linea - alto).min((forma.alto() - alto).max(0.0)).max(0.0);
        dx = 0.0;
    }
    (dx, dy)
}

fn pintar_letras(forma: &Forma, origen: (f32, f32), estilo: &Estilo, window: &mut Window) {
    for (fila, linea) in forma.lineas.iter().enumerate() {
        let arriba = origen.1 + forma.alto_linea * fila as f32;
        let base = arriba + forma.ascenso;
        for (n, l) in linea.letras.iter().enumerate() {
            let ancho = linea.letras.get(n + 1).map_or(linea.ancho, |s| s.x) - l.x;
            let color = color_letra(l, estilo);
            if l.bits & CODIGO != 0 {
                let caja = Bounds {
                    origin: point(px(origen.0 + l.x), px(base - forma.ascenso + (forma.alto_linea - forma.natural) / 2.0)),
                    size: size(px(ancho), px(forma.natural)),
                };
                window.paint_quad(fill(caja, estilo.fondo_codigo));
            }
            pintar_letra(l, (origen.0 + l.x, base), color, estilo, window);
            pintar_rayas(l, (origen.0 + l.x, base, ancho), color, estilo, window);
        }
    }
}

/// Una letra; con la familia «de base» y 600 o más, la negrita simulada de
/// Skia: el regular repetido a los lados para engordar el trazo.
fn pintar_letra(l: &forma::Letra, (x, base): (f32, f32), color: Rgba, estilo: &Estilo, window: &mut Window) {
    if l.emoji {
        let _ = window.paint_emoji(point(px(x), px(base)), l.fuente, l.id, px(estilo.tam));
        return;
    }
    let simulada = estilo.familia == crate::fuentes::SANS_BASE && forma::peso(estilo, l.bits) >= 600;
    let engorde = if simulada { crate::texto::elemento::engorde(estilo.tam) } else { 0.0 };
    let pasadas: &[(f32, f32)] = if simulada { &[(-0.5, 0.0), (0.5, 0.0), (0.0, -0.5), (0.0, 0.5)] } else { &[(0.0, 0.0)] };
    for (dx, dy) in pasadas {
        let punto = point(px(x + dx * engorde), px(base + dy * engorde));
        let _ = window.paint_glyph(punto, l.fuente, l.id, px(estilo.tam), color.into());
    }
}

fn color_letra(l: &forma::Letra, estilo: &Estilo) -> Rgba {
    if l.enlace {
        estilo.enlace
    } else if l.bits & CODIGO != 0 {
        estilo.codigo
    } else {
        estilo.color
    }
}

/// Subrayado (y enlaces) y tachado de una letra.
fn pintar_rayas(l: &forma::Letra, (x, base, ancho): (f32, f32, f32), color: Rgba, estilo: &Estilo, window: &mut Window) {
    let grosor = (estilo.tam / 16.0).max(1.0);
    if l.enlace || l.bits & SUBRAYADO != 0 {
        window.paint_quad(fill(Bounds { origin: point(px(x), px(base + grosor * 2.0)), size: size(px(ancho), px(grosor)) }, color));
    }
    if estilo.tachado || l.bits & TACHADO != 0 {
        window.paint_quad(fill(Bounds { origin: point(px(x), px(base - estilo.tam * 0.3)), size: size(px(ancho), px(grosor)) }, color));
    }
}

/// Rectángulos de un rango, línea a línea, de `alto` píxeles.
fn pintar_rango(forma: &Forma, rango: &std::ops::Range<usize>, (x, y, alto): (f32, f32, f32), color: Rgba, window: &mut Window) {
    for (fila, linea) in forma.lineas.iter().enumerate() {
        let desde = rango.start.max(linea.inicio);
        let hasta = rango.end.min(linea.fin);
        let salta_linea = rango.end > linea.fin && rango.start <= linea.fin;
        if desde > hasta || (desde == hasta && !salta_linea) {
            continue;
        }
        let x0 = linea.x_de(desde);
        let x1 = if hasta >= linea.fin { linea.ancho } else { linea.x_de(hasta) };
        let arriba = y + forma.alto_linea * fila as f32;
        let caja = Bounds { origin: point(px(x + x0), px(arriba)), size: size(px((x1 - x0).max(0.0)), px(alto)) };
        window.paint_quad(fill(caja, color));
    }
}

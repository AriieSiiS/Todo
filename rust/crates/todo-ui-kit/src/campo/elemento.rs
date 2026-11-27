//! Elemento que dibuja el campo: selección, letras, pista y cursor.

use gpui_kit::{
    fill, point, px, relative, size, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId, Hsla,
    InspectorElementId, LayoutId, Pixels, Rgba, Size, Style, Window,
};

use super::forma::{self, Forma};
use super::Campo;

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
    min: usize,
    max: Option<usize>,
}

impl Datos {
    fn de(campo: &Campo, window: &Window) -> Self {
        let pista = campo.pista_visible(window).to_string();
        Self { texto: campo.texto.clone(), pista, estilo: campo.estilo, min: campo.min_lineas, max: campo.max_lineas }
    }

    fn medir(&self, ancho: f32, window: &mut Window) -> (Forma, Option<Forma>) {
        let corte = (self.max != Some(1)).then_some(ancho);
        let forma = forma::medir(&self.texto, &self.estilo, corte, window);
        let pista = (self.texto.is_empty() && !self.pista.is_empty()).then(|| forma::medir(&self.pista, &self.estilo, corte, window));
        (forma, pista)
    }

    /// Líneas visibles: las del texto (o la pista) entre el mínimo y el máximo.
    fn filas(&self, forma: &Forma, pista: Option<&Forma>) -> usize {
        let n = pista.map_or(forma.lineas.len(), |p| p.lineas.len().max(forma.lineas.len()));
        n.max(self.min).min(self.max.unwrap_or(usize::MAX))
    }
}

pub struct Pintura {
    forma: Forma,
    pista: Option<Forma>,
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
            Size { width: px(ancho), height: px(forma.alto_linea * filas as f32) }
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
        self.campo.update(cx, |c, _| {
            c.desplazamiento = desplazamiento(c, &forma, ancho, alto);
            c.forma = Some(forma.clone());
            c.limites = Some(limites);
        });
        Pintura { forma, pista }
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
        let origen = (f32::from(limites.left()) - dx, f32::from(limites.top()) - dy);
        let seleccion = campo.seleccion.clone();
        let marcado = campo.marcado.clone();
        let cursor = campo.cursor();
        let ver_cursor = enfocado && campo.cursor_visible && seleccion.is_empty();
        let estilo = campo.estilo;
        window.handle_input(&foco, ElementInputHandler::new(limites, self.campo.clone()), cx);
        window.with_content_mask(Some(ContentMask { bounds: limites }), |window| {
            let forma = &pintura.forma;
            if !seleccion.is_empty() {
                pintar_rango(forma, &seleccion, origen, estilo.seleccion, forma.alto_linea, window);
            }
            match &pintura.pista {
                Some(pista) => pintar_letras(pista, origen, estilo.pista, estilo.tam, window),
                None => pintar_letras(forma, origen, estilo.color, estilo.tam, window),
            }
            if let Some(marcado) = marcado {
                pintar_rango(forma, &marcado, (origen.0, origen.1 + forma.alto_linea - 2.0), estilo.color, 1.0, window);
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

fn pintar_letras(forma: &Forma, origen: (f32, f32), color: Rgba, tam: f32, window: &mut Window) {
    let color: Hsla = color.into();
    for (fila, linea) in forma.lineas.iter().enumerate() {
        let base = origen.1 + forma.alto_linea * fila as f32 + forma.ascenso;
        for l in &linea.letras {
            let punto = point(px(origen.0 + l.x), px(base));
            let _ = if l.emoji { window.paint_emoji(punto, l.fuente, l.id, px(tam)) } else { window.paint_glyph(punto, l.fuente, l.id, px(tam), color) };
        }
    }
}

/// Rectángulos de un rango, línea a línea, de `alto` píxeles.
fn pintar_rango(forma: &Forma, rango: &std::ops::Range<usize>, origen: (f32, f32), color: Rgba, alto: f32, window: &mut Window) {
    for (fila, linea) in forma.lineas.iter().enumerate() {
        let desde = rango.start.max(linea.inicio);
        let hasta = rango.end.min(linea.fin);
        let salta_linea = rango.end > linea.fin && rango.start <= linea.fin;
        if desde > hasta || (desde == hasta && !salta_linea) {
            continue;
        }
        let x0 = linea.x_de(desde);
        let x1 = if hasta >= linea.fin { linea.ancho } else { linea.x_de(hasta) };
        let y = origen.1 + forma.alto_linea * fila as f32;
        let caja = Bounds { origin: point(px(origen.0 + x0), px(y)), size: size(px((x1 - x0).max(0.0)), px(alto)) };
        window.paint_quad(fill(caja, color));
    }
}

//! Maquetación del texto de un campo: líneas, posición de cada letra y
//! paso de coordenadas a índices (para el ratón y el cursor).

use gpui_kit::{px, FontId, FontWeight, GlyphId, Hsla, TextRun, Window};

use crate::fuentes;
use crate::texto::maquetar::{self, Glifo};

use super::Estilo;

#[derive(Clone, Copy, Debug)]
pub struct Letra {
    pub fuente: FontId,
    pub id: GlyphId,
    pub emoji: bool,
    /// Byte del texto donde empieza la letra.
    pub indice: usize,
    /// Posición dentro de la línea.
    pub x: f32,
}

#[derive(Clone, Debug)]
pub struct Linea {
    /// Bytes del texto que ocupa la línea (sin el salto de línea).
    pub inicio: usize,
    pub fin: usize,
    pub letras: Vec<Letra>,
    pub ancho: f32,
}

#[derive(Clone, Debug)]
pub struct Forma {
    pub lineas: Vec<Linea>,
    pub alto_linea: f32,
    /// De lo alto de la línea a la línea base.
    pub ascenso: f32,
}

impl Linea {
    /// Posición x del índice `i` (que debe estar en la línea).
    pub fn x_de(&self, i: usize) -> f32 {
        self.letras.iter().find(|l| l.indice >= i).map_or(self.ancho, |l| l.x)
    }

    /// Índice más cercano a la posición `x`.
    pub fn indice_en(&self, x: f32) -> usize {
        let mut mejor = (self.fin, (self.ancho - x).abs());
        for l in &self.letras {
            let distancia = (l.x - x).abs();
            if distancia < mejor.1 {
                mejor = (l.indice, distancia);
            }
        }
        mejor.0
    }
}

impl Forma {
    /// Línea que contiene `i`. En un corte suave, el índice pertenece a la
    /// línea de abajo, como en Flutter.
    pub fn linea_de(&self, i: usize) -> usize {
        self.lineas.iter().rposition(|l| l.inicio <= i).unwrap_or(0)
    }

    pub fn x_de(&self, i: usize) -> f32 {
        self.lineas.get(self.linea_de(i)).map_or(0.0, |l| l.x_de(i))
    }

    /// Índice en el punto (relativo a la esquina del texto).
    pub fn indice_en(&self, x: f32, y: f32) -> usize {
        let fila = (y / self.alto_linea).floor().max(0.0) as usize;
        let fila = fila.min(self.lineas.len().saturating_sub(1));
        self.lineas.get(fila).map_or(0, |l| l.indice_en(x))
    }

    pub fn alto(&self) -> f32 {
        self.alto_linea * self.lineas.len().max(1) as f32
    }
}

/// Mide `texto` con `estilo` y lo corta a `ancho` (sin ancho, sin cortes).
pub fn medir(texto: &str, estilo: &Estilo, ancho: Option<f32>, window: &mut Window) -> Forma {
    let mut fuente = fuentes::fuente(estilo.familia);
    fuente.weight = FontWeight(f32::from(estilo.peso));
    let sistema = window.text_system().clone();
    let id = sistema.resolve_font(&fuente);
    let tam = px(estilo.tam);
    let ascenso = f32::from(sistema.ascent(id, tam));
    let natural = ascenso + f32::from(sistema.descent(id, tam)).abs();
    let alto_linea = (estilo.alto * estilo.tam).round_ties_even();
    let color: Hsla = estilo.color.into();
    let mut lineas = Vec::new();
    let mut inicio = 0;
    for parrafo in texto.split('\n') {
        let corrida = TextRun { len: parrafo.len(), font: fuente.clone(), color, background_color: None, underline: None, strikethrough: None };
        let maqueta = sistema.layout_line(parrafo, tam, &[corrida], None);
        let mut sueltas: Vec<(f32, Letra)> = Vec::new();
        for run in &maqueta.runs {
            for g in &run.glyphs {
                let letra = Letra { fuente: run.font_id, id: g.id, emoji: g.is_emoji, indice: inicio + g.index, x: 0.0 };
                sueltas.push((f32::from(g.position.x), letra));
            }
        }
        let total = f32::from(maqueta.width);
        let glifos: Vec<Glifo<Letra>> = (0..sueltas.len())
            .map(|i| {
                let siguiente = sueltas.get(i + 1).map_or(total, |s| s.0);
                let letra = sueltas[i].1;
                let espacio = texto[letra.indice..].starts_with(' ');
                Glifo { dato: letra, avance: siguiente - sueltas[i].0 + estilo.espaciado, espacio }
            })
            .collect();
        let fin_parrafo = inicio + parrafo.len();
        for corte in maquetar::partir(&glifos, ancho) {
            let mut x = 0.0;
            let letras: Vec<Letra> = glifos[corte.inicio..corte.fin]
                .iter()
                .map(|g| {
                    let letra = Letra { x, ..g.dato };
                    x += g.avance;
                    letra
                })
                .collect();
            let desde = glifos.get(corte.inicio).map_or(inicio, |g| g.dato.indice);
            let hasta = glifos.get(corte.fin).map_or(fin_parrafo, |g| g.dato.indice);
            lineas.push(Linea { inicio: desde, fin: hasta, letras, ancho: x });
        }
        inicio = fin_parrafo + 1;
    }
    Forma { lineas, alto_linea, ascenso: ascenso + (alto_linea - natural) / 2.0 }
}

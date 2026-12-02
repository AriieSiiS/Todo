//! Maquetación del texto de un campo: líneas, posición de cada letra y
//! paso de coordenadas a índices (para el ratón y el cursor).

use gpui_kit::{px, FontId, FontStyle, FontWeight, GlyphId, Hsla, TextRun, Window};

use crate::fuentes;
use crate::texto::maquetar::{self, Glifo};

use super::marcas::{Tramo, CURSIVA, NEGRITA};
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
    /// Marcas de formato (`marcas::NEGRITA`…) y si es parte de un enlace.
    pub bits: u8,
    pub enlace: bool,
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
    /// Alto propio de la letra (ascenso más descenso), sin interlineado.
    pub natural: f32,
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
/// `tramos` da la negrita y la cursiva de cada trozo.
pub fn medir(texto: &str, estilo: &Estilo, tramos: &[Tramo], ancho: Option<f32>, window: &mut Window) -> Forma {
    let sistema = window.text_system().clone();
    let base = fuente(estilo, 0);
    let id = sistema.resolve_font(&base);
    let tam = px(estilo.tam);
    let ascenso = f32::from(sistema.ascent(id, tam));
    let natural = ascenso + f32::from(sistema.descent(id, tam)).abs();
    let alto_linea = (estilo.alto * estilo.tam).round_ties_even();
    let mut lineas = Vec::new();
    let mut inicio = 0;
    for parrafo in texto.split('\n') {
        let corridas = corridas(estilo, tramos, inicio, parrafo.len());
        let maqueta = sistema.layout_line(parrafo, tam, &corridas, None);
        let mut sueltas: Vec<(f32, Letra)> = Vec::new();
        for run in &maqueta.runs {
            for g in &run.glyphs {
                let indice = inicio + g.index;
                let (bits, enlace) = formato_de(tramos, indice);
                let letra = Letra { fuente: run.font_id, id: g.id, emoji: g.is_emoji, indice, x: 0.0, bits, enlace };
                sueltas.push((f32::from(g.position.x), letra));
            }
        }
        let glifos = con_avance(&sueltas, f32::from(maqueta.width), texto, estilo.espaciado);
        let fin_parrafo = inicio + parrafo.len();
        lineas.extend(lineas_del_parrafo(&glifos, ancho, (inicio, fin_parrafo)));
        inicio = fin_parrafo + 1;
    }
    Forma { lineas, alto_linea, ascenso: ascenso + (alto_linea - natural) / 2.0, natural }
}

/// Cada letra con su avance: hasta la siguiente o, la última, hasta `total`.
fn con_avance(sueltas: &[(f32, Letra)], total: f32, texto: &str, espaciado: f32) -> Vec<Glifo<Letra>> {
    (0..sueltas.len())
        .map(|i| {
            let siguiente = sueltas.get(i + 1).map_or(total, |s| s.0);
            let letra = sueltas[i].1;
            let espacio = texto[letra.indice..].starts_with(' ');
            Glifo { dato: letra, avance: siguiente - sueltas[i].0 + espaciado, espacio }
        })
        .collect()
}

/// Corta un párrafo (de `inicio` a `fin` en el texto) en líneas de `ancho`.
fn lineas_del_parrafo(glifos: &[Glifo<Letra>], ancho: Option<f32>, (inicio, fin): (usize, usize)) -> Vec<Linea> {
    maquetar::partir(glifos, ancho)
        .into_iter()
        .map(|corte| {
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
            let hasta = glifos.get(corte.fin).map_or(fin, |g| g.dato.indice);
            Linea { inicio: desde, fin: hasta, letras, ancho: x }
        })
        .collect()
}

fn fuente(estilo: &Estilo, bits: u8) -> gpui_kit::Font {
    // Con la familia «de base» todo se mide con el regular (como Flutter).
    if estilo.familia == fuentes::SANS_BASE {
        let mut f = fuentes::fuente(fuentes::SANS);
        if bits & CURSIVA != 0 {
            f.style = FontStyle::Italic;
        }
        return f;
    }
    let mut f = fuentes::fuente(estilo.familia);
    f.weight = FontWeight(f32::from(peso(estilo, bits)));
    if bits & CURSIVA != 0 {
        f.style = FontStyle::Italic;
    }
    f
}

/// Peso que pide la letra según sus marcas.
pub fn peso(estilo: &Estilo, bits: u8) -> u16 {
    if bits & NEGRITA != 0 {
        estilo.peso_negrita
    } else {
        estilo.peso
    }
}

fn formato_de(tramos: &[Tramo], i: usize) -> (u8, bool) {
    tramos.iter().find(|t| t.rango.contains(&i)).map_or((0, false), |t| (t.formato.bits, t.formato.enlace.is_some()))
}

/// Corridas de fuente de un párrafo que empieza en `inicio` y mide `largo`.
fn corridas(estilo: &Estilo, tramos: &[Tramo], inicio: usize, largo: usize) -> Vec<TextRun> {
    let color: Hsla = estilo.color.into();
    let corrida = |len: usize, bits: u8| TextRun { len, font: fuente(estilo, bits), color, background_color: None, underline: None, strikethrough: None };
    let fin = inicio + largo;
    let mut cortes = vec![inicio, fin];
    for t in tramos {
        cortes.extend([t.rango.start, t.rango.end].into_iter().filter(|c| *c > inicio && *c < fin));
    }
    cortes.sort_unstable();
    cortes.dedup();
    let mut salida: Vec<TextRun> = Vec::new();
    for par in cortes.windows(2) {
        let bits = formato_de(tramos, par[0]).0 & (NEGRITA | CURSIVA);
        match salida.last_mut() {
            Some(ultima) if ultima.font == fuente(estilo, bits) => ultima.len += par[1] - par[0],
            _ => salida.push(corrida(par[1] - par[0], bits)),
        }
    }
    if salida.is_empty() {
        salida.push(corrida(0, 0));
    }
    salida
}

/// Puntos en lugar de letras (`obscureText`), con los índices del texto real
/// para que el cursor y la selección sigan funcionando igual.
pub fn medir_oculto(texto: &str, estilo: &Estilo, corte: Option<f32>, window: &mut Window) -> Forma {
    const PUNTO: char = '•';
    let puntos: String = std::iter::repeat_n(PUNTO, texto.chars().count()).collect();
    let mut forma = medir(&puntos, estilo, &[], corte, window);
    let indices: Vec<usize> = texto.char_indices().map(|(i, _)| i).chain(std::iter::once(texto.len())).collect();
    let real = |i: usize| indices.get(i / PUNTO.len_utf8()).copied().unwrap_or(texto.len());
    for linea in &mut forma.lineas {
        linea.inicio = real(linea.inicio);
        linea.fin = real(linea.fin);
        for letra in &mut linea.letras {
            letra.indice = real(letra.indice);
        }
    }
    forma
}

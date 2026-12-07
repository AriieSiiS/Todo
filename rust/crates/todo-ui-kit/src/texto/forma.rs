//! Medida y maquetación de un `Texto`: glifos de cada párrafo y líneas.

use gpui_kit::{px, size, Font, FontId, FontWeight, GlyphId, Hsla, Pixels, Size, TextRun, Window};

use super::maquetar::{self, Glifo, Linea};
use super::Texto;
use crate::campo::marcas::{CURSIVA, NEGRITA};
use crate::fuentes;

#[derive(Clone, Copy, Debug)]
pub(super) struct Dato {
    pub(super) fuente: FontId,
    pub(super) id: GlyphId,
    pub(super) emoji: bool,
    pub(super) marcas: u8,
    pub(super) indice: usize,
    pub(super) fin: usize,
}

/// Glifos medidos una vez y líneas del último ancho maquetado.
pub(super) struct Forma {
    pub(super) parrafos: Vec<Vec<Glifo<Dato>>>,
    pub(super) puntos: Vec<Glifo<Dato>>,
    /// Grosor extra de la negrita simulada (0 si no hay).
    pub(super) engorde: f32,
    pub(super) ascenso: f32,
    pub(super) alto_linea: f32,
    pub(super) lineas: Vec<(usize, Linea)>,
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

pub(super) fn medir(t: &Texto, window: &mut Window) -> Forma {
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
        let linea = sistema.layout_line(texto, tam, &corridas(t, &fuente, color, texto, inicio), None);
        let crudos = linea.runs.iter().flat_map(|run| {
            run.glyphs.iter().map(move |g| {
                let indice = inicio.saturating_add(g.index);
                let dato = Dato { fuente: run.font_id, id: g.id, emoji: g.is_emoji, marcas: marcas_en(t, indice), indice, fin: 0 };
                (f32::from(g.position.x), g.index, dato)
            })
        });
        con_avances(t, texto, inicio, &crudos.collect::<Vec<_>>(), f32::from(linea.width))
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

/// Marcas de formato (negrita, cursiva…) del carácter en `indice`.
fn marcas_en(t: &Texto, indice: usize) -> u8 {
    t.tramos.iter().find(|tramo| tramo.rango.contains(&indice)).map_or(0, |tramo| tramo.formato.bits)
}

fn corrida(fuente: &Font, color: Hsla, len: usize, bits: u8) -> TextRun {
    let mut font = fuente.clone();
    if bits & NEGRITA != 0 {
        font.weight = FontWeight::BOLD;
    }
    if bits & CURSIVA != 0 {
        font.style = gpui_kit::FontStyle::Italic;
    }
    TextRun { len, font, color, background_color: None, underline: None, strikethrough: None }
}

/// Tramos del párrafo con el mismo formato. `inicio` es su posición en el
/// texto entero (`usize::MAX` para los puntos suspensivos, que van sin formato).
fn corridas(t: &Texto, fuente: &Font, color: Hsla, texto: &str, inicio: usize) -> Vec<TextRun> {
    if t.tramos.is_empty() || inicio == usize::MAX {
        return vec![corrida(fuente, color, texto.len(), 0)];
    }
    let mut corridas = Vec::new();
    let mut desde = 0;
    let mut bits = marcas_en(t, inicio);
    for (indice, _) in texto.char_indices().skip(1) {
        let siguientes = marcas_en(t, inicio + indice);
        if bits != siguientes {
            corridas.push(corrida(fuente, color, indice - desde, bits));
            desde = indice;
            bits = siguientes;
        }
    }
    corridas.push(corrida(fuente, color, texto.len() - desde, bits));
    corridas
}

/// Glifos con su avance (hasta el siguiente) y el final de su carácter.
fn con_avances(t: &Texto, texto: &str, inicio: usize, glifos: &[(f32, usize, Dato)], ancho: f32) -> Vec<Glifo<Dato>> {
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
}

/// Grosor que añade Skia a la negrita simulada: 1/24 del tamaño a 9 px y
/// 1/32 a 36 px, interpolado en medio.
pub(crate) fn engorde(tam: f32) -> f32 {
    let t = ((tam - 9.0) / 27.0).clamp(0.0, 1.0);
    tam * (1.0 / 24.0 + t * (1.0 / 32.0 - 1.0 / 24.0))
}

pub(super) fn maquetar(t: &Texto, forma: &Forma, ancho: Option<f32>) -> Vec<(usize, Linea)> {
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

pub(super) fn tamano(forma: &Forma, lineas: &[(usize, Linea)]) -> Size<Pixels> {
    let ancho = lineas.iter().map(|(_, l)| l.ancho).fold(0.0, f32::max);
    size(px(ancho.ceil()), px(forma.alto_linea * lineas.len() as f32))
}

/// Ancho mínimo: 0 si es de una línea (se recorta), si no la palabra más larga.
pub(super) fn minimo(t: &Texto, forma: &Forma) -> f32 {
    if t.una_linea {
        return 0.0;
    }
    forma.parrafos.iter().map(|p| maquetar::palabra_mas_larga(p)).fold(0.0, f32::max)
}

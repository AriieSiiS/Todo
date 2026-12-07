//! Cálculos de edición sobre el texto, sin GPUI: límites de letra y de
//! palabra y conversión entre bytes (Rust) y UTF-16 (el sistema).

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use super::{marcas, Instantanea};

/// Rodea la selección sin reemplazar sus letras ni su formato.
pub(super) fn entre_comillas(estado: &mut Instantanea) {
    let inicio = estado.seleccion.start;
    let fin = estado.seleccion.end;
    let largo = estado.texto.len();
    let apertura = '«';
    let cierre = '»';
    if !estado.tramos.is_empty() {
        let liso = marcas::Formato::default();
        let tramos = marcas::reemplazar(&estado.tramos, largo, fin..fin, cierre.len_utf8(), &liso);
        estado.tramos = marcas::reemplazar(&tramos, largo + cierre.len_utf8(), inicio..inicio, apertura.len_utf8(), &liso);
    }
    estado.texto.insert(fin, cierre);
    estado.texto.insert(inicio, apertura);
    estado.seleccion = (inicio + apertura.len_utf8())..(fin + apertura.len_utf8());
}

/// Límite de letra anterior a `i` (una letra puede ocupar varios bytes).
pub fn anterior(texto: &str, i: usize) -> usize {
    texto.grapheme_indices(true).rev().find_map(|(j, _)| (j < i).then_some(j)).unwrap_or(0)
}

pub fn siguiente(texto: &str, i: usize) -> usize {
    texto.grapheme_indices(true).find_map(|(j, _)| (j > i).then_some(j)).unwrap_or(texto.len())
}

fn es_de_palabra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Inicio de la palabra a la izquierda (Ctrl+←).
pub fn palabra_anterior(texto: &str, i: usize) -> usize {
    let antes = texto[..i].trim_end_matches(|c: char| !es_de_palabra(c));
    antes.char_indices().rev().find(|(_, c)| !es_de_palabra(*c)).map_or(0, |(j, c)| j + c.len_utf8())
}

/// Final de la palabra a la derecha (Ctrl+→).
pub fn palabra_siguiente(texto: &str, i: usize) -> usize {
    let despues = &texto[i..];
    let salto = despues.find(es_de_palabra).unwrap_or(despues.len());
    let resto = &despues[salto..];
    i + salto + resto.find(|c: char| !es_de_palabra(c)).unwrap_or(resto.len())
}

/// Palabra (o hueco) que contiene `i`, para el doble clic.
pub fn palabra_en(texto: &str, i: usize) -> Range<usize> {
    texto.split_word_bound_indices().map(|(j, trozo)| j..j + trozo.len()).find(|r| r.contains(&i)).unwrap_or(texto.len()..texto.len())
}

/// Inicio y final de la línea lógica (entre saltos de línea) de `i`.
pub fn linea_en(texto: &str, i: usize) -> Range<usize> {
    let inicio = texto[..i].rfind('\n').map_or(0, |j| j + 1);
    let fin = texto[i..].find('\n').map_or(texto.len(), |j| i + j);
    inicio..fin
}

pub fn a_utf16(texto: &str, i: usize) -> usize {
    texto.char_indices().take_while(|(j, _)| *j < i).map(|(_, c)| c.len_utf16()).sum()
}

pub fn desde_utf16(texto: &str, u: usize) -> usize {
    let mut cuenta = 0;
    for (j, c) in texto.char_indices() {
        if cuenta >= u {
            return j;
        }
        cuenta += c.len_utf16();
    }
    texto.len()
}

pub fn rango_a_utf16(texto: &str, r: &Range<usize>) -> Range<usize> {
    a_utf16(texto, r.start)..a_utf16(texto, r.end)
}

pub fn rango_desde_utf16(texto: &str, r: &Range<usize>) -> Range<usize> {
    desde_utf16(texto, r.start)..desde_utf16(texto, r.end)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::campo::marcas::{Formato, Tramo, NEGRITA};

    #[test]
    fn las_comillas_conservan_el_formato_y_la_seleccion() {
        let formato = Formato { bits: NEGRITA, enlace: None };
        let mut estado = Instantanea { texto: "Una raíz viva".into(), tramos: vec![Tramo { rango: 4..9, formato: formato.clone() }], seleccion: 4..14 };
        entre_comillas(&mut estado);
        assert_eq!(estado.texto, "Una «raíz viva»");
        assert_eq!(&estado.texto[estado.seleccion], "raíz viva");
        assert_eq!(estado.tramos, [Tramo { rango: 6..11, formato }]);
    }

    #[test]
    fn sin_seleccion_el_cursor_queda_entre_las_comillas() {
        let mut estado = Instantanea { texto: "Sí".into(), tramos: Vec::new(), seleccion: 3..3 };
        entre_comillas(&mut estado);
        assert_eq!(estado.texto, "Sí«»");
        assert_eq!(estado.seleccion, 5..5);
    }

    #[test]
    fn letras_de_varios_bytes() {
        let t = "añ🙂b";
        assert_eq!(siguiente(t, 0), 1);
        assert_eq!(siguiente(t, 1), 3);
        assert_eq!(siguiente(t, 3), 7);
        assert_eq!(anterior(t, 7), 3);
        assert_eq!(a_utf16(t, 7), 4);
        assert_eq!(desde_utf16(t, 4), 7);
    }

    #[test]
    fn palabras() {
        let t = "hola, buen día";
        assert_eq!(palabra_anterior(t, t.len()), 11);
        assert_eq!(palabra_anterior(t, 11), 6);
        assert_eq!(palabra_anterior(t, 6), 0);
        assert_eq!(palabra_siguiente(t, 0), 4);
        assert_eq!(palabra_siguiente(t, 4), 10);
        assert_eq!(palabra_en(t, 7), 6..10);
    }

    #[test]
    fn lineas() {
        let t = "uno\ndos\ntres";
        assert_eq!(linea_en(t, 5), 4..7);
        assert_eq!(linea_en(t, 0), 0..3);
        assert_eq!(linea_en(t, t.len()), 8..12);
    }
}

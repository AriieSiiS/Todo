//! Formato dentro del texto de un campo (negrita, cursiva…), guardado como
//! tramos sobre los bytes del texto. Sin GPUI.

use std::ops::Range;

pub const NEGRITA: u8 = 1;
pub const CURSIVA: u8 = 2;
pub const SUBRAYADO: u8 = 4;
pub const TACHADO: u8 = 8;
pub const CODIGO: u8 = 16;

/// Formato de una letra: marcas y enlace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Formato {
    pub bits: u8,
    pub enlace: Option<String>,
}

impl Formato {
    pub fn tiene(&self, bit: u8) -> bool {
        self.bits & bit != 0
    }

    pub fn liso(&self) -> bool {
        self.bits == 0 && self.enlace.is_none()
    }
}

/// Trozo del texto con formato. Los tramos no se solapan y van en orden.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tramo {
    pub rango: Range<usize>,
    pub formato: Formato,
}

/// Formato letra a letra (un elemento por byte), para operar sin líos.
fn expandir(tramos: &[Tramo], largo: usize) -> Vec<Formato> {
    let mut letras = vec![Formato::default(); largo];
    for t in tramos {
        for f in letras.iter_mut().take(t.rango.end.min(largo)).skip(t.rango.start) {
            *f = t.formato.clone();
        }
    }
    letras
}

/// Tramos a partir del formato letra a letra.
pub fn comprimir(letras: &[Formato]) -> Vec<Tramo> {
    let mut tramos: Vec<Tramo> = Vec::new();
    for (i, f) in letras.iter().enumerate() {
        if f.liso() {
            continue;
        }
        match tramos.last_mut() {
            Some(t) if t.rango.end == i && t.formato == *f => t.rango.end = i + 1,
            _ => tramos.push(Tramo { rango: i..i + 1, formato: f.clone() }),
        }
    }
    tramos
}

/// Formato de la letra anterior a `i` (lo que hereda lo que se escribe).
pub fn formato_en(tramos: &[Tramo], i: usize) -> Formato {
    if i == 0 {
        return Formato::default();
    }
    tramos.iter().find(|t| t.rango.start < i && i <= t.rango.end).map(|t| t.formato.clone()).unwrap_or_default()
}

/// Cambia `rango` (de un texto de `largo` bytes) por `nuevo` bytes con
/// `formato`.
pub fn reemplazar(tramos: &[Tramo], largo: usize, rango: Range<usize>, nuevo: usize, formato: &Formato) -> Vec<Tramo> {
    let mut letras = expandir(tramos, largo);
    letras.splice(rango, std::iter::repeat_n(formato.clone(), nuevo));
    comprimir(&letras)
}

/// Todas las letras de `rango` tienen `bit` (un rango vacío no).
pub fn todo_con(tramos: &[Tramo], rango: &Range<usize>, bit: u8) -> bool {
    !rango.is_empty() && rango.clone().all(|i| tramos.iter().any(|t| t.rango.contains(&i) && t.formato.tiene(bit)))
}

/// Pone `bit` en todo el rango o, si ya lo tenía entero, lo quita.
pub fn alternar(tramos: &[Tramo], largo: usize, rango: Range<usize>, bit: u8) -> Vec<Tramo> {
    let poner = !todo_con(tramos, &rango, bit);
    let mut letras = expandir(tramos, largo);
    for f in &mut letras[rango] {
        f.bits = if poner { f.bits | bit } else { f.bits & !bit };
    }
    comprimir(&letras)
}

/// Tramos de `desde..hasta`, con los índices desde `desde`.
pub fn recortar(tramos: &[Tramo], desde: usize, hasta: usize) -> Vec<Tramo> {
    tramos
        .iter()
        .filter(|t| t.rango.end > desde && t.rango.start < hasta)
        .map(|t| Tramo { rango: t.rango.start.max(desde) - desde..t.rango.end.min(hasta) - desde, formato: t.formato.clone() })
        .collect()
}

/// Añade `otros` (de un texto que empieza en `desde`) al final.
pub fn unir(mut tramos: Vec<Tramo>, desde: usize, otros: &[Tramo]) -> Vec<Tramo> {
    tramos.extend(otros.iter().map(|t| Tramo { rango: t.rango.start + desde..t.rango.end + desde, formato: t.formato.clone() }));
    let largo = tramos.iter().map(|t| t.rango.end).max().unwrap_or(0);
    comprimir(&expandir(&tramos, largo))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn negrita(r: Range<usize>) -> Tramo {
        Tramo { rango: r, formato: Formato { bits: NEGRITA, enlace: None } }
    }

    #[test]
    fn escribir_dentro_y_borrar() {
        let t = vec![negrita(2..5)];
        let f = formato_en(&t, 4);
        assert!(f.tiene(NEGRITA));
        assert_eq!(reemplazar(&t, 8, 4..4, 2, &f), vec![negrita(2..7)]);
        assert_eq!(reemplazar(&t, 8, 0..3, 0, &Formato::default()), vec![negrita(0..2)]);
        assert!(!formato_en(&t, 2).tiene(NEGRITA));
    }

    #[test]
    fn alternar_y_partir() {
        let t = alternar(&[], 6, 1..4, NEGRITA);
        assert_eq!(t, vec![negrita(1..4)]);
        assert!(todo_con(&t, &(1..4), NEGRITA));
        assert_eq!(alternar(&t, 6, 1..4, NEGRITA), vec![]);
        assert_eq!(alternar(&t, 6, 0..2, NEGRITA), vec![negrita(0..4)]);
        assert_eq!(recortar(&t, 2, 6), vec![negrita(0..2)]);
        assert_eq!(unir(vec![negrita(0..1)], 1, &[negrita(0..2)]), vec![negrita(0..3)]);
    }
}

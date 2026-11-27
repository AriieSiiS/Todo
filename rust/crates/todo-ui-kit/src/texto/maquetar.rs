//! Reparto de un párrafo en líneas como lo hace Flutter: corta por palabras,
//! y si se pasa del máximo de líneas, la última acaba en «…».
//!
//! No depende de GPUI: trabaja con avances ya medidos, para poder probarlo.

#[derive(Clone, Copy, Debug)]
pub struct Glifo<D> {
    pub dato: D,
    /// Avance horizontal, con el espaciado entre letras ya sumado.
    pub avance: f32,
    pub espacio: bool,
}

/// Línea `[inicio, fin)` del párrafo. `ancho` no cuenta los espacios finales.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Linea {
    pub inicio: usize,
    pub fin: usize,
    pub ancho: f32,
    /// Lleva «…» al final.
    pub puntos: bool,
}

fn suma<D>(glifos: &[Glifo<D>]) -> f32 {
    glifos.iter().map(|g| g.avance).sum()
}

fn sin_espacios_finales<D>(glifos: &[Glifo<D>], inicio: usize, fin: usize) -> f32 {
    let mut fin_util = fin;
    while fin_util > inicio && glifos[fin_util - 1].espacio {
        fin_util -= 1;
    }
    suma(&glifos[inicio..fin_util])
}

/// Corta en líneas que no pasen de `maximo` (sin máximo, una sola línea).
pub fn partir<D>(glifos: &[Glifo<D>], maximo: Option<f32>) -> Vec<Linea> {
    let Some(maximo) = maximo else {
        return vec![linea(glifos, 0, glifos.len())];
    };
    let mut lineas = Vec::new();
    let (mut inicio, mut x, mut corte) = (0, 0.0_f32, None::<usize>);
    let mut i = 0;
    while i < glifos.len() {
        if glifos[i].espacio {
            while i < glifos.len() && glifos[i].espacio {
                x += glifos[i].avance;
                i += 1;
            }
            corte = Some(i);
            continue;
        }
        if i > inicio && x + glifos[i].avance > maximo + 0.01 {
            let fin = corte.filter(|c| *c > inicio).unwrap_or(i);
            lineas.push(linea(glifos, inicio, fin));
            inicio = fin;
            x = suma(&glifos[inicio..i]);
            corte = None;
            continue;
        }
        x += glifos[i].avance;
        i += 1;
    }
    lineas.push(linea(glifos, inicio, glifos.len()));
    lineas
}

fn linea<D>(glifos: &[Glifo<D>], inicio: usize, fin: usize) -> Linea {
    Linea { inicio, fin, ancho: sin_espacios_finales(glifos, inicio, fin), puntos: false }
}

/// Última línea permitida: el resto del párrafo desde `inicio`, recortado
/// letra a letra para que quepa con «…».
pub fn recortar<D>(glifos: &[Glifo<D>], inicio: usize, maximo: f32, ancho_puntos: f32) -> Linea {
    let (mut fin, mut x) = (inicio, 0.0_f32);
    while fin < glifos.len() && x + glifos[fin].avance + ancho_puntos <= maximo + 0.01 {
        x += glifos[fin].avance;
        fin += 1;
    }
    Linea { inicio, fin, ancho: x + ancho_puntos, puntos: true }
}

/// Ancho de la palabra más larga (tamaño mínimo de un texto que se parte).
pub fn palabra_mas_larga<D>(glifos: &[Glifo<D>]) -> f32 {
    glifos
        .split(|g| g.espacio)
        .map(suma)
        .fold(0.0, f32::max)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn glifos(texto: &str) -> Vec<Glifo<char>> {
        texto.chars().map(|c| Glifo { dato: c, avance: 10.0, espacio: c == ' ' }).collect()
    }

    #[test]
    fn corta_por_palabras() {
        let g = glifos("hola que tal");
        let lineas = partir(&g, Some(85.0));
        assert_eq!(lineas.len(), 2);
        assert_eq!((lineas[0].inicio, lineas[0].fin, lineas[0].ancho), (0, 9, 80.0));
        assert_eq!(lineas[1].inicio, 9);
    }

    #[test]
    fn palabra_larga_se_parte_por_letras() {
        let lineas = partir(&glifos("abcdefghij"), Some(45.0));
        assert_eq!(lineas.iter().map(|l| l.fin - l.inicio).collect::<Vec<_>>(), vec![4, 4, 2]);
    }

    #[test]
    fn recorta_con_puntos() {
        let linea = recortar(&glifos("hola que tal"), 0, 75.0, 10.0);
        assert!(linea.puntos);
        assert_eq!(linea.fin, 6);
    }
}

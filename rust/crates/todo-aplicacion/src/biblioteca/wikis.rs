//! Elegir la wiki de Obsidian de una obra: primero las notas que más se
//! parecen a su título; con una búsqueda, las que la contienen.

use crate::busqueda::normalizar;

/// Notas que se enseñan como mucho.
const MAXIMO: usize = 40;
/// Palabras demasiado comunes para emparejar.
const VACIAS: [&str; 12] = ["los", "las", "del", "una", "uno", "por", "con", "para", "the", "and", "les", "der"];

/// Índices de `notas` que se enseñan, de más a menos parecidas. `titulo`
/// es el de la obra y `extra` su universo o saga.
pub fn candidatas(notas: &[String], (titulo, extra): (&str, &str), consulta: &str) -> Vec<usize> {
    let consulta = normalizar(consulta.trim());
    let propias = palabras(titulo);
    let mut todas = propias.clone();
    todas.extend(palabras(extra));
    let completo = normalizar(titulo.trim());
    let mut lista: Vec<(usize, usize)> = notas
        .iter()
        .enumerate()
        .filter_map(|(n, nota)| {
            let puntos = if consulta.is_empty() { parecido(nota, &propias, &todas, &completo) } else { buscada(nota, &consulta) };
            puntos.map(|p| (p, n))
        })
        .collect();
    lista.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    lista.into_iter().take(MAXIMO).map(|(_, n)| n).collect()
}

fn palabras(texto: &str) -> Vec<String> {
    let normal = normalizar(texto);
    normal.split(|c: char| !c.is_alphanumeric()).filter(|p| p.chars().count() >= 3 && !VACIAS.contains(p)).map(str::to_owned).collect()
}

/// Nombre de la nota, sin carpeta ni `.md`.
pub fn nombre(nota: &str) -> &str {
    let archivo = nota.rsplit('/').next().unwrap_or(nota);
    archivo.strip_suffix(".md").unwrap_or(archivo)
}

/// Carpeta de la nota dentro del vault («» si está en la raíz).
pub fn carpeta(nota: &str) -> &str {
    nota.rsplit_once('/').map_or("", |(c, _)| c)
}

/// Nota índice: se llama como su carpeta (`Persona 3 Reload/Persona 3 Reload.md`).
fn es_indice(nota: &str) -> bool {
    carpeta(nota).rsplit('/').next() == Some(nombre(nota))
}

/// Sin búsqueda: palabras del título en el nombre (lo que más cuenta), en
/// la ruta, y las notas índice un poco por delante.
fn parecido(nota: &str, propias: &[String], todas: &[String], completo: &str) -> Option<usize> {
    let ruta = normalizar(nota);
    let propio = normalizar(nombre(nota));
    let en_nombre = propias.iter().filter(|p| propio.contains(p.as_str())).count();
    let en_ruta = todas.iter().filter(|p| ruta.contains(p.as_str())).count();
    let indice = usize::from(es_indice(nota));
    if en_ruta == 0 && indice == 0 {
        return None;
    }
    Some(usize::from(propio == completo) * 20 + en_nombre * 4 + en_ruta + indice * 2)
}

/// Con búsqueda: solo las que la contienen; antes si está en el nombre.
fn buscada(nota: &str, consulta: &str) -> Option<usize> {
    normalizar(nota).contains(consulta).then(|| usize::from(normalizar(nombre(nota)).contains(consulta)) * 4 + usize::from(es_indice(nota)) * 2)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn notas() -> Vec<String> {
        [
            "Libros/Libros.md",
            "Libros/Warhammer 40.000/Saga Herejía de Horus/Horus - Señor de la guerra/Horus, señor de la guerra.md",
            "Persona 3 Reload/Persona 3 Reload.md",
            "Persona 3 Reload/Personajes/Yukari Takeba.md",
            "Warhammer 40K/Warhammer 40K.md",
            "Warhammer 40K/Personajes/Horus Lupercal.md",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    #[test]
    fn primero_la_nota_que_se_llama_como_la_obra() {
        let notas = notas();
        let libro = candidatas(&notas, ("Horus, señor de la guerra", "Warhammer 40.000"), "");
        assert_eq!(libro.first(), Some(&1));
        let juego = candidatas(&notas, ("Persona 3 Reload", ""), "");
        assert_eq!(juego.first(), Some(&2));
        assert!(juego.contains(&3));
    }

    #[test]
    fn la_busqueda_ignora_tildes() {
        let notas = notas();
        assert_eq!(candidatas(&notas, ("Otra cosa", ""), "herejia"), [1]);
        assert_eq!(nombre(&notas[2]), "Persona 3 Reload");
    }
}

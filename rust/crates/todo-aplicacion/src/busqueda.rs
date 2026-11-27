//! Búsquedas que ignoran mayúsculas y tildes (`texto_busqueda.dart`).

/// Minúsculas y sin tildes ni diéresis: «Canción» y «cancion» son iguales.
pub fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            'ý' | 'ÿ' => 'y',
            otra => otra,
        })
        .collect()
}

/// `coincideBusqueda`: una consulta vacía coincide siempre.
pub fn coincide(texto: &str, consulta: &str) -> bool {
    let consulta = normalizar(consulta.trim());
    consulta.is_empty() || normalizar(texto).contains(&consulta)
}

#[cfg(test)]
mod pruebas {
    use super::coincide;

    #[test]
    fn ignora_tildes_y_mayusculas() {
        assert!(coincide("Baño", "BANO"));
        assert!(coincide("Cocina", " co "));
        assert!(coincide("Otros", ""));
        assert!(!coincide("Otros", "x"));
    }
}

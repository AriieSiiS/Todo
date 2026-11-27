//! Categorías, colores, temporadas y ocasiones de la ropa
//! (`wardrobe_taxonomy.dart`).

use std::cmp::Ordering;

pub const CATEGORIAS: [&str; 21] = [
    "Camisetas",
    "Camisas",
    "Pantalones",
    "Vaqueros",
    "Pantalones cortos",
    "Calzado",
    "Sudaderas",
    "Jerséis y cárdigans",
    "Chaquetas",
    "Abrigos",
    "Polos",
    "Vestidos",
    "Faldas",
    "Ropa interior",
    "Pijamas",
    "Bañadores",
    "Trajes y americanas",
    "Chalecos",
    "Monos",
    "Accesorios",
    "Otros",
];

pub const COLORES: [&str; 21] = [
    "negro",
    "blanco",
    "gris",
    "azul",
    "azul marino",
    "celeste",
    "verde",
    "verde oliva",
    "rojo",
    "granate",
    "rosa",
    "morado",
    "lila",
    "amarillo",
    "naranja",
    "beige",
    "crema",
    "marrón",
    "dorado",
    "plateado",
    "multicolor",
];

pub const TEMPORADAS: [&str; 5] = ["todo el año", "primavera", "verano", "otoño", "invierno"];

pub const OCASIONES: [&str; 9] = ["diario", "informal", "trabajo", "formal", "fiesta", "deporte", "casa", "viaje", "playa"];

pub const MATERIALES: [&str; 13] =
    ["algodón", "poliéster", "lana", "lino", "denim", "cuero", "sintético", "viscosa", "seda", "nylon", "elastano", "ante", "punto"];

const ALIAS_CATEGORIAS: [(&str, &str); 59] = [
    ("camiseta", "Camisetas"),
    ("camisetas", "Camisetas"),
    ("t-shirt", "Camisetas"),
    ("t-shirts", "Camisetas"),
    ("tee", "Camisetas"),
    ("camisa", "Camisas"),
    ("camisas", "Camisas"),
    ("pantalón", "Pantalones"),
    ("pantalones", "Pantalones"),
    ("jean", "Vaqueros"),
    ("jeans", "Vaqueros"),
    ("vaquero", "Vaqueros"),
    ("vaqueros", "Vaqueros"),
    ("bermuda", "Pantalones cortos"),
    ("bermudas", "Pantalones cortos"),
    ("short", "Pantalones cortos"),
    ("shorts", "Pantalones cortos"),
    ("zapatilla", "Calzado"),
    ("zapatillas", "Calzado"),
    ("zapato", "Calzado"),
    ("zapatos", "Calzado"),
    ("bota", "Calzado"),
    ("botas", "Calzado"),
    ("sudadera", "Sudaderas"),
    ("sudaderas", "Sudaderas"),
    ("hoodie", "Sudaderas"),
    ("jersey", "Jerséis y cárdigans"),
    ("jerseys", "Jerséis y cárdigans"),
    ("suéter", "Jerséis y cárdigans"),
    ("cárdigan", "Jerséis y cárdigans"),
    ("chaqueta", "Chaquetas"),
    ("chaquetas", "Chaquetas"),
    ("jacket", "Chaquetas"),
    ("jackets", "Chaquetas"),
    ("cazadora", "Chaquetas"),
    ("bomber", "Chaquetas"),
    ("abrigo", "Abrigos"),
    ("abrigos", "Abrigos"),
    ("parka", "Abrigos"),
    ("polo", "Polos"),
    ("polos", "Polos"),
    ("vestido", "Vestidos"),
    ("vestidos", "Vestidos"),
    ("falda", "Faldas"),
    ("faldas", "Faldas"),
    ("pijama", "Pijamas"),
    ("pijamas", "Pijamas"),
    ("bañador", "Bañadores"),
    ("bañadores", "Bañadores"),
    ("traje", "Trajes y americanas"),
    ("americana", "Trajes y americanas"),
    ("chaleco", "Chalecos"),
    ("chalecos", "Chalecos"),
    ("mono", "Monos"),
    ("monos", "Monos"),
    ("accesorio", "Accesorios"),
    ("accesorios", "Accesorios"),
    ("otro", "Otros"),
    ("otros", "Otros"),
];

const ALIAS_COLORES: [(&str, &str); 8] = [
    ("burdeos", "granate"),
    ("borgoña", "granate"),
    ("lavanda", "lila"),
    ("oliva", "verde oliva"),
    ("gris carbón", "gris"),
    ("gris carbon", "gris"),
    ("caramelo", "marrón"),
    ("taupe", "marrón"),
];

fn clave(texto: &str) -> String {
    texto.trim().to_lowercase()
}

fn alias(tabla: &[(&str, &'static str)], texto: &str) -> Option<&'static str> {
    let k = clave(texto);
    tabla.iter().find(|(a, _)| *a == k).map(|(_, v)| *v)
}

/// `normalizeCategory`: vacía es «Otros»; los alias van a su categoría.
pub fn normalizar_categoria(texto: &str) -> String {
    let limpio = texto.trim();
    if limpio.is_empty() {
        return "Otros".into();
    }
    if let Some(c) = CATEGORIAS.iter().find(|c| clave(c) == clave(limpio)) {
        return (*c).into();
    }
    alias(&ALIAS_CATEGORIAS, limpio).map_or_else(|| limpio.to_owned(), str::to_owned)
}

pub fn normalizar_colores<'a>(valores: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    unicos(valores.into_iter().map(|v| {
        let limpio = v.trim().to_lowercase();
        if let Some(a) = alias(&ALIAS_COLORES, &limpio) {
            return a.to_owned();
        }
        COLORES.iter().find(|c| clave(c) == clave(&limpio)).map_or(limpio, |c| (*c).to_owned())
    }))
}

pub fn normalizar_temporadas<'a>(valores: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    controlados(valores, &TEMPORADAS)
}

pub fn normalizar_ocasiones<'a>(valores: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    controlados(valores, &OCASIONES)
}

/// `categoriesWithLegacy`: una categoría antigua se añade antes de «Otros».
pub fn categorias_con_antigua(actual: Option<&str>) -> Vec<String> {
    let mut todas: Vec<String> = CATEGORIAS.iter().map(|c| (*c).to_owned()).collect();
    let valor = actual.map(str::trim).unwrap_or_default();
    if valor.is_empty() || CATEGORIAS.contains(&normalizar_categoria(valor).as_str()) {
        return todas;
    }
    todas.insert(todas.len() - 1, valor.to_owned());
    todas
}

fn indice_categoria(texto: &str) -> usize {
    let normal = normalizar_categoria(texto);
    CATEGORIAS.iter().position(|c| *c == normal).unwrap_or(CATEGORIAS.len() - 1)
}

/// `compareCategories`: el orden de la lista y luego alfabético.
pub fn comparar_categorias(a: &str, b: &str) -> Ordering {
    indice_categoria(a).cmp(&indice_categoria(b)).then_with(|| a.to_lowercase().cmp(&b.to_lowercase()))
}

fn controlados<'a>(valores: impl IntoIterator<Item = &'a str>, permitidos: &[&str]) -> Vec<String> {
    unicos(valores.into_iter().map(|v| {
        let limpio = v.trim().to_lowercase();
        permitidos.iter().find(|p| clave(p) == clave(&limpio)).map_or(limpio, |p| (*p).to_owned())
    }))
}

fn unicos(valores: impl Iterator<Item = String>) -> Vec<String> {
    let mut vistos = std::collections::HashSet::new();
    valores.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty() && vistos.insert(clave(v))).collect()
}

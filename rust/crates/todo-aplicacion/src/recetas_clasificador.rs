//! Clasificador de ingredientes (`recipe_ingredient_classifier.dart`):
//! distingue los condimentos de despensa de lo que hay que comprar y da
//! los nombres que van a la lista de la compra.

use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};
use todo_dominio::recetas::{IngredienteReceta, TipoIngrediente};

/// Nombre del condimento y las formas de escribirlo (sin tildes).
const CONDIMENTOS: &[(&str, &[&str])] = &[
    ("Sal", &["flor de sal", "escamas de sal", "sal marina", "sal gruesa", "sal fina", "sal"]),
    ("Pimienta negra", &["pimienta negra"]),
    ("Pimienta blanca", &["pimienta blanca"]),
    ("Pimienta", &["pimienta"]),
    ("Comino", &["comino", "comino en polvo"]),
    ("Jengibre", &["jengibre"]),
    ("Cúrcuma", &["curcuma"]),
    ("Pimentón", &["pimenton de la vera", "pimenton dulce", "pimenton picante", "pimenton", "paprika"]),
    ("Orégano", &["oregano"]),
    ("Tomillo", &["tomillo"]),
    ("Romero", &["romero"]),
    ("Albahaca", &["albahaca"]),
    ("Perejil", &["perejil"]),
    ("Cilantro", &["cilantro"]),
    ("Eneldo", &["eneldo"]),
    ("Laurel", &["hoja de laurel", "laurel"]),
    ("Canela", &["canela"]),
    ("Nuez moscada", &["nuez moscada"]),
    ("Clavo", &["clavo de olor", "clavos de olor"]),
    ("Cardamomo", &["cardamomo"]),
    ("Curry", &["curry en polvo", "curry"]),
    ("Garam masala", &["garam masala"]),
    ("Ras el hanout", &["ras el hanout"]),
    ("Chile", &["copos de chile", "chile en polvo", "chili flakes", "chile", "guindilla"]),
    ("Cayena", &["pimienta de cayena", "cayena"]),
    ("Ajo en polvo", &["ajo en polvo"]),
    ("Cebolla en polvo", &["cebolla en polvo"]),
    ("Aceite de oliva", &["aceite de oliva virgen extra", "aceite de oliva", "aove"]),
    ("Aceite de sésamo", &["aceite de sesamo"]),
    ("Aceite de girasol", &["aceite de girasol"]),
    ("Aceite de coco", &["aceite de coco"]),
    ("Vinagre de manzana", &["vinagre de manzana"]),
    ("Vinagre balsámico", &["vinagre balsamico", "aceto balsamico"]),
    ("Vinagre de arroz", &["vinagre de arroz"]),
    ("Vinagre", &["vinagre de vino", "vinagre"]),
    ("Mostaza", &["mostaza dijon", "mostaza"]),
    ("Salsa de soja", &["salsa de soja", "soja"]),
    ("Tamari", &["tamari"]),
    ("Sriracha", &["sriracha"]),
    ("Tabasco", &["tabasco"]),
    ("Salsa Worcestershire", &["salsa worcestershire", "salsa perrins"]),
    ("Salsa de pescado", &["salsa de pescado"]),
    ("Tahini", &["tahini"]),
    ("Crema de cacahuete", &["mantequilla de cacahuete", "crema de cacahuete"]),
    ("Miel", &["miel"]),
    ("Sirope de arce", &["sirope de arce"]),
    ("Esencia de vainilla", &["extracto de vainilla", "esencia de vainilla"]),
    ("Levadura química", &["polvo de hornear", "levadura quimica"]),
    ("Bicarbonato", &["bicarbonato sodico", "bicarbonato"]),
];

/// Palabras de medida o relleno que no hacen que algo deje de ser condimento.
const RUIDO: &[&str] = &[
    "a",
    "al",
    "aprox",
    "aproximadamente",
    "cda",
    "cdas",
    "cds",
    "cdta",
    "cdtas",
    "chorrito",
    "chorritos",
    "cocinar",
    "cucharada",
    "cucharadas",
    "cucharadita",
    "cucharaditas",
    "cuatro",
    "de",
    "decorar",
    "del",
    "dos",
    "el",
    "en",
    "fina",
    "fino",
    "fresca",
    "fresco",
    "g",
    "gr",
    "gramo",
    "gramos",
    "gruesa",
    "grueso",
    "gusto",
    "hoja",
    "hojas",
    "kg",
    "la",
    "las",
    "l",
    "litro",
    "litros",
    "los",
    "manojo",
    "manojos",
    "media",
    "medio",
    "ml",
    "molida",
    "molido",
    "o",
    "para",
    "pellizco",
    "pellizcos",
    "picada",
    "picado",
    "pizca",
    "pizcas",
    "polvo",
    "rallada",
    "rallado",
    "rama",
    "ramas",
    "ramita",
    "ramitas",
    "seca",
    "seco",
    "servir",
    "taza",
    "tazas",
    "tres",
    "trocito",
    "trocitos",
    "un",
    "una",
    "unas",
    "unos",
    "y",
];

/// Cada condimento con sus patrones: palabra completa (`\b` de ASCII,
/// como en Dart) y de la forma más larga a la más corta para quitarlos.
struct Patrones {
    nombre: &'static str,
    detectar: Vec<Regex>,
    quitar: Vec<Regex>,
}

static PATRONES: LazyLock<Vec<Patrones>> = LazyLock::new(|| {
    CONDIMENTOS
        .iter()
        .map(|(nombre, alias)| {
            let detectar: Vec<Regex> = alias.iter().filter_map(|a| patron(a)).collect();
            let mut largos: Vec<&&str> = alias.iter().collect();
            largos.sort_by_key(|a| std::cmp::Reverse(a.len()));
            Patrones { nombre, detectar, quitar: largos.into_iter().filter_map(|a| patron(a)).collect() }
        })
        .collect()
});

fn patron(alias: &str) -> Option<Regex> {
    RegexBuilder::new(&format!(r"(?-u:\b){}(?-u:\b)", regex::escape(&normalizar(alias)))).case_insensitive(true).build().ok()
}

static CANTIDAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    RegexBuilder::new(r"^\s*(?:\d+(?:[\.,/]\d+)?|[¼½¾⅓⅔⅛⅜⅝⅞]|un(?:a|os|as)?|media?|medio|dos|tres|cuatro)\s*").case_insensitive(true).build().ok()
});

static UNIDAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    let unidades = r"^(?:cucharaditas?|cucharadas?|cdas?|cdtas?|cds|gramos?|g|kg|ml|litros?|l|pizcas?|pellizcos?|chorritos?|trocitos?|manojos?)\s+(?:de\s+)?";
    RegexBuilder::new(unidades).case_insensitive(true).build().ok()
});

/// Minúsculas y sin tildes (`_normalize`).
fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            otro => otro,
        })
        .collect()
}

/// `detectedCondiments`: los condimentos que aparecen en el texto.
pub fn condimentos(texto: &str) -> Vec<&'static str> {
    let normal = normalizar(texto);
    let mut lista: Vec<&'static str> = PATRONES.iter().filter(|p| p.detectar.iter().any(|r| r.is_match(&normal))).map(|p| p.nombre).collect();
    if lista.iter().any(|n| matches!(*n, "Pimienta negra" | "Pimienta blanca" | "Cayena")) {
        lista.retain(|n| *n != "Pimienta");
    }
    if lista.iter().any(|n| n.starts_with("Vinagre de") || *n == "Vinagre balsámico") {
        lista.retain(|n| *n != "Vinagre");
    }
    lista
}

/// `_containsOnlyCondiments`: tras quitar condimentos, números y palabras
/// de medida no queda nada.
fn solo_condimentos(texto: &str) -> bool {
    let mut resto = normalizar(texto);
    for p in PATRONES.iter() {
        for r in &p.quitar {
            resto = r.replace_all(&resto, " ").into_owned();
        }
    }
    let letras: String = resto.chars().map(|c| if c.is_ascii_lowercase() { c } else { ' ' }).collect();
    letras.split_whitespace().all(|w| RUIDO.contains(&w))
}

/// `classify`: condimento si solo lleva condimentos.
pub fn clasificar(mut ingrediente: IngredienteReceta) -> IngredienteReceta {
    let condimento = !condimentos(&ingrediente.texto).is_empty() && solo_condimentos(&ingrediente.texto);
    ingrediente.tipo = if condimento { TipoIngrediente::Condimento } else { TipoIngrediente::Ingrediente };
    ingrediente
}

/// `shoppingLabels`: lo que se apunta en la lista de la compra.
pub fn para_comprar(ingrediente: &IngredienteReceta) -> Vec<String> {
    if !clasificar(ingrediente.clone()).es_condimento() {
        return vec![ingrediente.texto.trim().to_owned()];
    }
    let detectados = condimentos(&ingrediente.texto);
    if detectados.is_empty() {
        vec![sin_medida(&ingrediente.texto)]
    } else {
        detectados.into_iter().map(str::to_owned).collect()
    }
}

/// `_stripMeasurement`: quita la cantidad y la unidad del principio.
fn sin_medida(texto: &str) -> String {
    let mut resultado = texto.trim().to_owned();
    for r in [&*CANTIDAD, &*UNIDAD].into_iter().flatten() {
        resultado = r.replace(&resultado, "").into_owned();
    }
    let limpio = resultado.trim();
    let mut letras = limpio.chars();
    match letras.next() {
        None => texto.trim().to_owned(),
        Some(primera) => primera.to_uppercase().chain(letras).collect(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tipo(texto: &str) -> TipoIngrediente {
        clasificar(IngredienteReceta::nuevo(texto)).tipo
    }

    #[test]
    fn distingue_condimentos() {
        assert_eq!(tipo("Sal y pimienta negra"), TipoIngrediente::Condimento);
        assert_eq!(tipo("1 cucharada de aceite de oliva virgen extra"), TipoIngrediente::Condimento);
        assert_eq!(tipo("Un trocito de jengibre y cúrcuma"), TipoIngrediente::Condimento);
        assert_eq!(tipo("2 zanahorias"), TipoIngrediente::Ingrediente);
        assert_eq!(tipo("200 g de salmón con sal"), TipoIngrediente::Ingrediente);
        assert_eq!(tipo("Salsa de tomate"), TipoIngrediente::Ingrediente);
    }

    #[test]
    fn nombres_para_la_compra() {
        assert_eq!(para_comprar(&IngredienteReceta::nuevo("Sal y pimienta negra")), vec!["Sal", "Pimienta negra"]);
        assert_eq!(para_comprar(&IngredienteReceta::nuevo("Vinagre de manzana")), vec!["Vinagre de manzana"]);
        assert_eq!(para_comprar(&IngredienteReceta::nuevo(" 2 huevos ")), vec!["2 huevos"]);
    }

    #[test]
    fn quita_la_medida() {
        assert_eq!(sin_medida("2 cucharadas de miel"), "Miel");
        assert_eq!(sin_medida("½ pizca de sal"), "Sal");
    }
}

//! Lectura y escritura del Markdown de las notas, como lo hacía
//! `appflowy_editor` (`markdownToDocument` y `documentToMarkdown`): cada
//! línea no vacía es un bloque y el formato dentro de la línea son tramos.

use crate::campo::marcas::{comprimir, Formato, Tramo, CODIGO, CURSIVA, NEGRITA, SUBRAYADO, TACHADO};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tipo {
    Parrafo,
    /// Nivel de 1 a 6.
    Titulo(u8),
    Vineta,
    /// Número con el que empieza (los siguientes de la lista se cuentan).
    Numerada(u32),
    Tarea(bool),
    Cita,
    Imagen(String),
    Divisor,
}

impl Tipo {
    /// Bloques sin texto que editar.
    pub fn sin_texto(&self) -> bool {
        matches!(self, Self::Imagen(_) | Self::Divisor)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bloque {
    pub tipo: Tipo,
    pub texto: String,
    pub tramos: Vec<Tramo>,
}

impl Bloque {
    pub fn parrafo(texto: &str) -> Self {
        Self { tipo: Tipo::Parrafo, texto: texto.to_owned(), tramos: Vec::new() }
    }
}

/// Bloques de un texto en Markdown (las líneas vacías no cuentan).
pub fn leer(markdown: &str) -> Vec<Bloque> {
    markdown.lines().map(str::trim).filter(|l| !l.is_empty()).flat_map(leer_bloque).collect()
}

/// Como `leer`, pero cada tanda de líneas en blanco entre bloques es un
/// párrafo vacío (lo que hacía `markdownToDocument` en el diálogo).
pub fn leer_con_huecos(markdown: &str) -> Vec<Bloque> {
    let mut bloques = Vec::new();
    let mut hueco = false;
    for linea in markdown.trim().lines().map(str::trim) {
        if linea.is_empty() {
            hueco = true;
            continue;
        }
        if hueco {
            bloques.push(Bloque::parrafo(""));
            hueco = false;
        }
        bloques.extend(leer_bloque(linea));
    }
    bloques
}

fn leer_bloque(linea: &str) -> Vec<Bloque> {
    if let Some(piezas) = partir_imagenes(linea) {
        return piezas;
    }
    if es_divisor(linea) {
        return vec![Bloque { tipo: Tipo::Divisor, texto: String::new(), tramos: Vec::new() }];
    }
    let (tipo, resto) = prefijo(linea);
    let (texto, tramos) = leer_linea(resto);
    vec![Bloque { tipo, texto, tramos }]
}

fn es_divisor(linea: &str) -> bool {
    let sin_espacios: String = linea.chars().filter(|c| !c.is_whitespace()).collect();
    sin_espacios.len() >= 3 && ['-', '*', '_'].iter().any(|c| sin_espacios.chars().all(|x| x == *c))
}

/// Tipo de bloque según el principio de la línea y lo que queda de texto.
fn prefijo(linea: &str) -> (Tipo, &str) {
    let almohadillas = linea.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&almohadillas) && (linea.len() == almohadillas || linea[almohadillas..].starts_with(' ')) {
        return (Tipo::Titulo(almohadillas as u8), linea[almohadillas..].trim_start());
    }
    if let Some(resto) = linea.strip_prefix("> ").or_else(|| linea.strip_prefix('>')) {
        return (Tipo::Cita, resto.trim_start());
    }
    // Las líneas llegan recortadas: «- » vacío es una viñeta sin texto.
    if matches!(linea, "-" | "*" | "+") {
        return (Tipo::Vineta, "");
    }
    if let Some(resto) = linea.strip_prefix(['-', '*', '+']).filter(|r| r.starts_with(' ')).map(str::trim_start) {
        for (marca, hecha) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
            if let Some(texto) = resto.strip_prefix(marca).filter(|t| t.is_empty() || t.starts_with(' ')) {
                return (Tipo::Tarea(hecha), texto.trim_start());
            }
        }
        return (Tipo::Vineta, resto);
    }
    let cifras = linea.chars().take_while(char::is_ascii_digit).count();
    if (1..=9).contains(&cifras) {
        if let Some(resto) = linea[cifras..].strip_prefix(". ").or_else(|| linea[cifras..].strip_prefix(") ")) {
            return (Tipo::Numerada(linea[..cifras].parse().unwrap_or(1)), resto.trim_start());
        }
    }
    (Tipo::Parrafo, linea)
}

/// Una imagen `![](ruta)` en la línea la parte en bloques (texto, imagen,
/// texto), como `_formatMarkdown`. Las rutas de Windows pasan a `/`.
fn partir_imagenes(linea: &str) -> Option<Vec<Bloque>> {
    let inicio = linea.find("![")?;
    let cierre = inicio + linea[inicio..].find("](")?;
    let fin = cierre + linea[cierre..].find(')')?;
    let ruta = linea[cierre + 2..fin].trim().replace('\\', "/");
    let mut bloques = Vec::new();
    if !linea[..inicio].trim().is_empty() {
        bloques.extend(leer_bloque(linea[..inicio].trim()));
    }
    bloques.push(Bloque { tipo: Tipo::Imagen(ruta), texto: String::new(), tramos: Vec::new() });
    if !linea[fin + 1..].trim().is_empty() {
        bloques.extend(leer_bloque(linea[fin + 1..].trim()));
    }
    Some(bloques)
}

/// Markdown de los bloques, una línea por bloque (los párrafos vacíos no se
/// escriben, como en `documentToMarkdown`).
pub fn escribir(bloques: &[Bloque]) -> String {
    let mut lineas = Vec::new();
    let mut numero = 0;
    for b in bloques {
        numero = match b.tipo {
            Tipo::Numerada(inicio) if numero == 0 => inicio,
            Tipo::Numerada(_) => numero + 1,
            _ => 0,
        };
        let texto = escribir_linea(&b.texto, &b.tramos);
        let linea = match &b.tipo {
            Tipo::Parrafo if texto.is_empty() => continue,
            Tipo::Parrafo => texto,
            Tipo::Titulo(n) => format!("{} {texto}", "#".repeat(usize::from(*n))),
            Tipo::Vineta => format!("* {texto}"),
            Tipo::Numerada(_) => format!("{numero}. {texto}"),
            Tipo::Tarea(hecha) => format!("- [{}] {texto}", if *hecha { 'x' } else { ' ' }),
            Tipo::Cita => format!("> {texto}"),
            Tipo::Imagen(ruta) => format!("![]({ruta})"),
            Tipo::Divisor => "---".to_owned(),
        };
        lineas.push(linea);
    }
    lineas.join("\n")
}

/// Número que se ve en cada bloque de lista numerada (0 en los demás).
pub fn numeros(bloques: &[Bloque]) -> Vec<u32> {
    let mut actual = 0;
    bloques
        .iter()
        .map(|b| {
            actual = match b.tipo {
                Tipo::Numerada(inicio) if actual == 0 => inicio,
                Tipo::Numerada(_) => actual + 1,
                _ => 0,
            };
            actual
        })
        .collect()
}

/// Texto y formato de una línea con marcas de Markdown.
pub fn leer_linea(markdown: &str) -> (String, Vec<Tramo>) {
    let mut lector = Lector { texto: String::new(), letras: Vec::new() };
    lector.analizar(markdown, &Formato::default());
    (lector.texto, comprimir(&lector.letras))
}

struct Lector {
    texto: String,
    letras: Vec<Formato>,
}

/// Delimitadores que envuelven texto con formato.
const PARES: [(&str, &str, u8); 7] = [
    ("***", "***", NEGRITA | CURSIVA),
    ("**", "**", NEGRITA),
    ("__", "__", NEGRITA),
    ("~~", "~~", TACHADO),
    ("<u>", "</u>", SUBRAYADO),
    ("*", "*", CURSIVA),
    ("_", "_", CURSIVA),
];

impl Lector {
    fn poner(&mut self, trozo: &str, formato: &Formato) {
        self.texto.push_str(trozo);
        self.letras.extend(std::iter::repeat_n(formato.clone(), trozo.len()));
    }

    fn analizar(&mut self, md: &str, formato: &Formato) {
        let mut i = 0;
        while i < md.len() {
            let resto = &md[i..];
            if let Some(avance) = self.especial(md, i, formato) {
                i += avance;
                continue;
            }
            let letra = resto.chars().next().map_or(1, char::len_utf8);
            self.poner(&resto[..letra], formato);
            i += letra;
        }
    }

    /// Intenta leer una marca en `i`; devuelve cuántos bytes ha consumido.
    fn especial(&mut self, md: &str, i: usize, formato: &Formato) -> Option<usize> {
        let resto = &md[i..];
        if let Some(c) = resto.strip_prefix('\\').and_then(|r| r.chars().next()).filter(char::is_ascii_punctuation) {
            self.poner(&c.to_string(), formato);
            return Some(2);
        }
        if let Some(fin) = resto.strip_prefix('`').and_then(|r| r.find('`')).filter(|f| *f > 0) {
            let codigo = Formato { bits: formato.bits | CODIGO, enlace: formato.enlace.clone() };
            self.poner(&resto[1..=fin], &codigo);
            return Some(fin + 2);
        }
        if resto.starts_with('[') {
            if let Some(avance) = self.enlace(resto, formato) {
                return Some(avance);
            }
        }
        if (resto.starts_with("http://") || resto.starts_with("https://")) && formato.enlace.is_none() && limite_antes(md, i) {
            let largo = largo_url(resto);
            let enlazado = Formato { bits: formato.bits, enlace: Some(resto[..largo].to_owned()) };
            self.poner(&resto[..largo], &enlazado);
            return Some(largo);
        }
        PARES.iter().find_map(|par| self.par(md, i, *par, formato))
    }

    fn par(&mut self, md: &str, i: usize, (abre, cierra, bit): (&str, &str, u8), formato: &Formato) -> Option<usize> {
        let resto = md[i..].strip_prefix(abre)?;
        if resto.starts_with(char::is_whitespace) || (abre.starts_with('_') && !limite_antes(md, i)) {
            return None;
        }
        let fin = resto.find(cierra).filter(|f| *f > 0)?;
        let interior = &resto[..fin];
        if interior.ends_with(char::is_whitespace) {
            return None;
        }
        let despues = &resto[fin + cierra.len()..];
        if abre.starts_with('_') && despues.chars().next().is_some_and(char::is_alphanumeric) {
            return None;
        }
        let dentro = Formato { bits: formato.bits | bit, enlace: formato.enlace.clone() };
        self.analizar(interior, &dentro);
        Some(abre.len() + fin + cierra.len())
    }

    fn enlace(&mut self, resto: &str, formato: &Formato) -> Option<usize> {
        let cierre = resto.find("](")?;
        let fin = cierre + resto[cierre..].find(')')?;
        let destino = resto[cierre + 2..fin].trim().to_owned();
        let dentro = Formato { bits: formato.bits, enlace: Some(destino) };
        self.analizar(&resto[1..cierre], &dentro);
        Some(fin + 1)
    }
}

fn limite_antes(md: &str, i: usize) -> bool {
    md[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric())
}

/// Largo de una dirección suelta, sin la puntuación final.
fn largo_url(texto: &str) -> usize {
    let hasta = texto.find(char::is_whitespace).unwrap_or(texto.len());
    texto[..hasta].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '»', '"', '\'']).len()
}

/// Markdown de un texto con formato (`DeltaMarkdownEncoder`).
pub fn escribir_linea(texto: &str, tramos: &[Tramo]) -> String {
    let mut salida = String::new();
    let mut i = 0;
    for t in tramos {
        salida.push_str(&texto[i..t.rango.start]);
        salida.push_str(&envolver(&texto[t.rango.clone()], &t.formato));
        i = t.rango.end;
    }
    salida.push_str(&texto[i.min(texto.len())..]);
    salida
}

fn envolver(trozo: &str, f: &Formato) -> String {
    let enfasis = match (f.tiene(NEGRITA), f.tiene(CURSIVA)) {
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "_",
        _ => "",
    };
    let mut abre = enfasis.to_owned();
    let mut cierra = String::new();
    if f.tiene(TACHADO) {
        abre.push_str("~~");
        cierra.insert_str(0, "~~");
    }
    if f.tiene(SUBRAYADO) {
        abre.push_str("<u>");
        cierra.insert_str(0, "</u>");
    }
    if f.tiene(CODIGO) {
        abre.push('`');
        cierra.insert(0, '`');
    }
    let centro = match &f.enlace {
        Some(destino) if destino != trozo => format!("[{trozo}]({destino})"),
        _ => trozo.to_owned(),
    };
    format!("{abre}{centro}{cierra}{enfasis}")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn bloques_de_vuelta() {
        let md = "# Título\n\nTexto **negrita** y _cursiva_\n* uno\n- [x] hecho\n- [ ] por hacer\n3. tres\n7. cuatro\n> cita\n---\n![](C:\\fotos\\a.png)";
        let bloques = leer(md);
        assert_eq!(bloques[0].tipo, Tipo::Titulo(1));
        assert_eq!(bloques[1].texto, "Texto negrita y cursiva");
        assert_eq!(bloques[3].tipo, Tipo::Tarea(true));
        assert_eq!(numeros(&bloques)[6], 4);
        assert_eq!(bloques[9].tipo, Tipo::Imagen("C:/fotos/a.png".into()));
        assert_eq!(
            escribir(&bloques),
            "# Título\nTexto **negrita** y _cursiva_\n* uno\n- [x] hecho\n- [ ] por hacer\n3. tres\n4. cuatro\n> cita\n---\n![](C:/fotos/a.png)"
        );
    }

    #[test]
    fn formato_dentro_de_la_linea() {
        let (texto, tramos) = leer_linea("a ***b*** `c_d` snake_case ~~e~~ <u>f</u> [g](http://x) https://y.es/z.");
        assert_eq!(texto, "a b c_d snake_case e f g https://y.es/z.");
        assert_eq!(tramos.len(), 6);
        assert_eq!(escribir_linea(&texto, &tramos), "a ***b*** `c_d` snake_case ~~e~~ <u>f</u> [g](http://x) https://y.es/z.");
        assert_eq!(leer_linea("2 * 3 * 4").0, "2 * 3 * 4");
        assert_eq!(leer_linea("ruta C:\\\\Users").0, "ruta C:\\Users");
    }

    #[test]
    fn huecos() {
        let b = leer_con_huecos("## A\n\n\n## B\n- x");
        assert_eq!(b.len(), 4);
        assert_eq!(b[1], Bloque::parrafo(""));
        assert_eq!(escribir(&b), "## A\n## B\n* x");
    }

    #[test]
    fn vineta_vacia_de_plantilla() {
        let b = leer("## Temas\n- \n- [ ] ");
        assert_eq!(b[1], Bloque { tipo: Tipo::Vineta, texto: String::new(), tramos: Vec::new() });
        assert_eq!(b[2].tipo, Tipo::Tarea(false));
    }

    #[test]
    fn imagen_en_medio() {
        let b = leer("antes ![](https://x/y.png) después");
        assert_eq!(b.len(), 3);
        assert_eq!(b[1].tipo, Tipo::Imagen("https://x/y.png".into()));
    }
}

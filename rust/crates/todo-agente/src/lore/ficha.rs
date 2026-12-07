//! Una ficha de Obsidian en HTML para el diccionario del Kindle
//! (`_card` de `kindle_lore_markdown.dart`): propiedades principales, la
//! nota sin imágenes, el resto de propiedades, relaciones y navegación.

use std::sync::LazyLock;

use pulldown_cmark::{html, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use regex::{Captures, Regex};
use serde_json::{Map, Value};

use super::texto::{patron, ENLACE_WIKI};

/// Devuelve el nombre de la ficha a la que apunta un enlace, si existe.
pub type Resolver<'a> = &'a dyn Fn(&str) -> Option<String>;

const PRINCIPALES: [(&str, &str); 6] =
    [("tipo", "Tipo"), ("cargo", "Cargo"), ("legión", "Legión"), ("organizaciones", "Organizaciones"), ("unidad", "Unidad"), ("aliases", "Alias")];

static IMAGEN: LazyLock<Regex> = LazyLock::new(|| patron(r"(?i)\.(?:avif|bmp|gif|heic|ico|jpe?g|png|svg|tiff?|webp|base)$"));
static IMAGENES_HTML: LazyLock<Regex> =
    LazyLock::new(|| patron(r#"(?i)<(?:picture|svg)\b[^>]*>[\s\S]*?</(?:picture|svg)\s*>|<(?:img|image)\b(?:[^"'<>]|"[^"]*"|'[^']*')*>"#));
static MIGAS: LazyLock<Regex> = LazyLock::new(|| patron(r"(?m)^[ \t]*\[\[[^\]\n]*\|←[^\]\n]*\]\][ \t]*$"));
static COMENTARIOS: LazyLock<Regex> = LazyLock::new(|| patron(r"%%[\s\S]*?%%"));
static WIKI_EN_LINEA: LazyLock<Regex> = LazyLock::new(|| patron(r"!?\[\[([^\[\]\n]+)\]\]"));

/// `HtmlEscapeMode.element`: solo `&`, `<` y `>`.
pub fn escapar(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `bword://<nombre>` para saltar a otra entrada del diccionario.
pub fn enlace_entrada(nombre: Option<String>) -> Option<String> {
    let nombre = nombre.filter(|n| !n.is_empty() && n.len() < 256)?;
    let mut salida = String::from("bword://");
    for byte in nombre.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            salida.push(char::from(byte));
        } else {
            salida.push_str(&format!("%{byte:02X}"));
        }
    }
    Some(salida)
}

pub fn ficha(nombre: &str, propiedades: &Map<String, Value>, cuerpo: &str, resolver: Resolver<'_>) -> String {
    let mut navegacion = Vec::new();
    let sin_comentarios = COMENTARIOS.replace_all(cuerpo, "");
    let sin_imagenes = IMAGENES_HTML.replace_all(&sin_comentarios, "");
    let texto = MIGAS.replace_all(&sin_imagenes, |c: &Captures<'_>| {
        navegacion.push(c[0].to_owned());
        String::new()
    });
    let contenido = bloques(&wiki_a_markdown(&texto, resolver), &nombre.to_lowercase());
    let principales = parrafo(PRINCIPALES.iter().map(|(clave, etiqueta)| campo(etiqueta, propiedades.get(*clave), resolver)));
    let otras = propiedades.iter().filter(|(clave, _)| clave.as_str() != "relaciones" && !PRINCIPALES.iter().any(|(p, _)| p == clave));
    let detalles = parrafo(otras.map(|(clave, valor)| campo(&if clave == "tags" { "Etiquetas".to_owned() } else { etiqueta(clave) }, Some(valor), resolver)));
    let relaciones = valor(propiedades.get("relaciones"), true, resolver);
    let relaciones = if relaciones.is_empty() { String::new() } else { format!("<p>Relaciones: {relaciones}</p>") };
    let pie = parrafo(navegacion.iter().map(|linea| en_linea(linea, resolver)));
    [principales, contenido, detalles, relaciones, pie].concat()
}

/// Los `[[enlaces]]` de Obsidian como enlaces de Markdown (`_WikiSyntax`).
fn wiki_a_markdown(texto: &str, resolver: Resolver<'_>) -> String {
    WIKI_EN_LINEA
        .replace_all(texto, |c: &Captures<'_>| {
            let partes: Vec<String> = c[1].replace("\\|", "|").split('|').map(str::to_owned).collect();
            let destino = partes.first().map_or("", |p| p.trim());
            let ruta = destino.split('#').next().unwrap_or_default();
            if c[0].starts_with('!') && IMAGEN.is_match(ruta) {
                return String::new();
            }
            let rotulo = match partes.last().filter(|_| partes.len() > 1) {
                Some(ultima) => ultima.clone(),
                None => destino.strip_prefix('#').unwrap_or_else(|| destino.rsplit('/').next().unwrap_or_default()).to_owned(),
            };
            let rotulo = escapar_markdown(&rotulo);
            match enlace_entrada(resolver(ruta)) {
                Some(href) if !rotulo.is_empty() => format!("[{rotulo}](<{href}>)"),
                _ => rotulo,
            }
        })
        .into_owned()
}

/// Escapa los signos de puntuación para que se lean tal cual.
fn escapar_markdown(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for letra in texto.chars() {
        if letra.is_ascii_punctuation() {
            salida.push('\\');
        }
        salida.push(letra);
    }
    salida
}

fn opciones() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS
}

/// Eventos sin imágenes y con el HTML de la nota como texto.
fn eventos(texto: &str) -> Vec<Event<'_>> {
    let mut salida = Vec::new();
    let mut en_imagen = 0usize;
    for evento in Parser::new_ext(texto, opciones()) {
        match evento {
            Event::Start(Tag::Image { .. }) => en_imagen += 1,
            Event::End(TagEnd::Image) => en_imagen = en_imagen.saturating_sub(1),
            _ if en_imagen > 0 => {}
            Event::Html(h) | Event::InlineHtml(h) => salida.push(Event::Text(h)),
            otro => salida.push(otro),
        }
    }
    salida
}

/// La nota en HTML sin el título repetido ni párrafos vacíos.
fn bloques(texto: &str, titulo: &str) -> String {
    let mut salida = String::new();
    for bloque in partir(eventos(texto)) {
        let visible = texto_de(&bloque);
        let repetido = matches!(bloque.first(), Some(Event::Start(Tag::Heading { level: HeadingLevel::H1, .. }))) && visible.trim().to_lowercase() == titulo;
        let vacio = matches!(bloque.first(), Some(Event::Start(Tag::Paragraph))) && visible.trim().is_empty();
        if !repetido && !vacio {
            html::push_html(&mut salida, bloque.into_iter());
        }
    }
    salida
}

/// Separa los eventos en bloques de primer nivel.
fn partir(eventos: Vec<Event<'_>>) -> Vec<Vec<Event<'_>>> {
    let mut bloques = Vec::new();
    let mut actual = Vec::new();
    let mut nivel = 0usize;
    for evento in eventos {
        match &evento {
            Event::Start(_) => nivel += 1,
            Event::End(_) => nivel = nivel.saturating_sub(1),
            _ => {}
        }
        actual.push(evento);
        if nivel == 0 {
            bloques.push(std::mem::take(&mut actual));
        }
    }
    bloques
}

fn texto_de(bloque: &[Event<'_>]) -> String {
    bloque.iter().filter_map(|e| if let Event::Text(t) | Event::Code(t) = e { Some(t.as_ref()) } else { None }).collect()
}

/// Un texto corto en HTML de línea (`parseInline`).
fn en_linea(texto: &str, resolver: Resolver<'_>) -> String {
    let limpio = IMAGENES_HTML.replace_all(texto, "");
    let mut salida = String::new();
    html::push_html(&mut salida, eventos(&wiki_a_markdown(&limpio, resolver)).into_iter());
    let salida = salida.trim();
    salida.strip_prefix("<p>").and_then(|s| s.strip_suffix("</p>")).unwrap_or(salida).to_owned()
}

/// `_label`: la clave con la primera letra en mayúscula.
fn etiqueta(clave: &str) -> String {
    let texto = clave.replace('_', " ");
    let texto = texto.trim();
    let mut letras = texto.chars();
    let Some(primera) = letras.next() else { return String::new() };
    escapar(&format!("{}{}", primera.to_uppercase(), letras.as_str()))
}

fn campo(etiqueta: &str, propiedad: Option<&Value>, resolver: Resolver<'_>) -> String {
    let texto = valor(propiedad, false, resolver);
    if texto.is_empty() {
        String::new()
    } else {
        format!("{etiqueta}: {texto}")
    }
}

fn parrafo(lineas: impl Iterator<Item = String>) -> String {
    let lineas: Vec<String> = lineas.filter(|l| !l.is_empty()).collect();
    if lineas.is_empty() {
        String::new()
    } else {
        format!("<p>{}</p>", lineas.join("<br/>"))
    }
}

/// Una propiedad en HTML; en las relaciones, los nombres sueltos enlazan.
fn valor(propiedad: Option<&Value>, relacion: bool, resolver: Resolver<'_>) -> String {
    match propiedad {
        None | Some(Value::Null) => String::new(),
        Some(Value::Bool(b)) => if *b { "Sí" } else { "No" }.to_owned(),
        Some(Value::Array(lista)) => {
            let mut partes: Vec<String> = Vec::new();
            for parte in lista.iter().map(|v| valor(Some(v), relacion, resolver)).filter(|p| !p.is_empty()) {
                if !partes.contains(&parte) {
                    partes.push(parte);
                }
            }
            partes.join(", ")
        }
        Some(Value::Object(mapa)) => mapa.iter().map(|(k, v)| format!("{}: {}", etiqueta(k), valor(Some(v), false, resolver))).collect::<Vec<_>>().join(", "),
        Some(Value::String(texto)) => valor_texto(texto.trim(), relacion, resolver),
        Some(otro) => valor_texto(&otro.to_string(), relacion, resolver),
    }
}

fn valor_texto(texto: &str, relacion: bool, resolver: Resolver<'_>) -> String {
    if relacion && !ENLACE_WIKI.is_match(texto) {
        if let Some(href) = enlace_entrada(resolver(texto)) {
            return format!("<a href=\"{href}\">{}</a>", escapar(texto));
        }
    }
    en_linea(texto, resolver)
}

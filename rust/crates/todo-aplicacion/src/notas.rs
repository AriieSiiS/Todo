//! Consultas de notas rápidas (`inbox_page.dart`): título y cuerpo,
//! filtros, orden y fechas. Los cambios están en `notas_cambios`.

use chrono::{Duration, NaiveDateTime};
use todo_dominio::enumerados::EstadoNota;
use todo_dominio::organizacion::Nota;

use crate::{busqueda, formato, Espacio};

/// Orden de la lista (`_InboxSort`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OrdenNotas {
    #[default]
    Manual,
    Recientes,
    Antiguas,
}

impl OrdenNotas {
    pub const TODOS: [Self; 3] = [Self::Manual, Self::Recientes, Self::Antiguas];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Manual => "Orden manual",
            Self::Recientes => "Última edición",
            Self::Antiguas => "Más antiguas",
        }
    }
}

/// `effectiveUpdatedAt` en hora local.
pub fn editada(nota: &Nota) -> NaiveDateTime {
    nota.actualizada.as_ref().unwrap_or(&nota.creada).en_local()
}

/// `_formatInboxCreatedAt`: «Hoy, 10:30», «Ayer, 9:05» o «Dom 25 oct».
pub fn texto_editada(momento: NaiveDateTime, ahora: NaiveDateTime) -> String {
    let dia = momento.date();
    if dia == ahora.date() {
        return format!("Hoy, {}", formato::hora(momento));
    }
    if dia == ahora.date() - Duration::days(1) {
        return format!("Ayer, {}", formato::hora(momento));
    }
    formato::fecha_corta(dia)
}

/// `_collapseNoteText`: el cuerpo en una línea, sin marcas de Markdown.
pub fn resumen_cuerpo(cuerpo: &str) -> String {
    cuerpo.split('\n').map(|l| limpiar_linea(l.trim())).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
}

fn limpiar_linea(linea: &str) -> String {
    let sin_prefijo = quitar_titulo(linea);
    let sin_prefijo = quitar_tarea(sin_prefijo).or_else(|| quitar_vineta(sin_prefijo)).or_else(|| quitar_numero(sin_prefijo)).unwrap_or(sin_prefijo);
    sin_prefijo.replace("**", "").replace("__", "").replace("~~", "").replace('`', "").trim().to_owned()
}

fn quitar_titulo(linea: &str) -> &str {
    let almohadillas = linea.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&almohadillas) && linea[almohadillas..].starts_with(char::is_whitespace) {
        linea[almohadillas..].trim_start()
    } else {
        linea
    }
}

fn quitar_tarea(linea: &str) -> Option<&str> {
    let resto = linea.strip_prefix(['-', '*'])?.trim_start();
    let resto = resto.strip_prefix('[')?;
    let resto = resto.strip_prefix([' ', 'x', 'X'])?.strip_prefix(']')?;
    resto.starts_with(char::is_whitespace).then(|| resto.trim_start())
}

fn quitar_vineta(linea: &str) -> Option<&str> {
    let resto = linea.strip_prefix(['-', '*'])?;
    resto.starts_with(char::is_whitespace).then(|| resto.trim_start())
}

fn quitar_numero(linea: &str) -> Option<&str> {
    let cifras = linea.chars().take_while(char::is_ascii_digit).count();
    let resto = linea[cifras..].strip_prefix('.')?;
    (cifras > 0 && resto.starts_with(char::is_whitespace)).then(|| resto.trim_start())
}

/// Filtro y orden de la lista de Notas.
#[derive(Clone, Debug, Default)]
pub struct FiltroNotas {
    pub categoria: Option<String>,
    pub consulta: String,
    pub orden: OrdenNotas,
}

impl Espacio {
    pub fn nota(&self, id: &str) -> Option<&Nota> {
        self.estado.notas.iter().find(|n| n.id == id)
    }

    /// `archivedNotes`: de la editada más recientemente a la más antigua.
    pub fn notas_archivadas(&self) -> Vec<&Nota> {
        let mut notas: Vec<&Nota> = self.estado.notas.iter().filter(|n| n.estado == EstadoNota::Archivada).collect();
        notas.sort_by_key(|n| std::cmp::Reverse(editada(n)));
        notas
    }

    /// Notas de la bandeja que pasan el filtro, en el orden elegido (las
    /// fijadas primero si no es el orden manual).
    pub fn notas_filtradas(&self, filtro: &FiltroNotas) -> Vec<&Nota> {
        let mut notas: Vec<&Nota> = self
            .notas_bandeja()
            .into_iter()
            .filter(|n| filtro.categoria.as_ref().is_none_or(|c| n.categorias.contains(c)))
            .filter(|n| busqueda::coincide(&n.contenido, &filtro.consulta))
            .collect();
        match filtro.orden {
            OrdenNotas::Manual => {}
            OrdenNotas::Recientes => notas.sort_by_key(|n| (!n.fijada, std::cmp::Reverse(editada(n)))),
            OrdenNotas::Antiguas => notas.sort_by_key(|n| (!n.fijada, editada(n))),
        }
        notas
    }
}

/// Título y cuerpo de una nota (`_splitNoteContent` en Dart): el título es la
/// primera línea no vacía, cortada a 72 caracteres por un espacio.
pub fn partes(contenido: &str) -> (String, Option<String>) {
    let mut lineas: Vec<&str> = contenido.split('\n').map(str::trim).filter(|l| !l.is_empty()).collect();
    if lineas.is_empty() {
        return ("Nota vacía".to_owned(), None);
    }
    let primera = lineas.remove(0);
    let mut cuerpo: Vec<String> = lineas.into_iter().map(str::to_owned).collect();
    let mut titulo = primera.to_owned();
    if largo(primera) > 72 {
        let corte = corte_titulo(primera);
        cuerpo.insert(0, primera[corte..].trim().to_owned());
        titulo = primera[..corte].trim().to_owned();
    }
    let cuerpo = (!cuerpo.is_empty()).then(|| cuerpo.join("\n\n"));
    (titulo, cuerpo)
}

/// Longitud en unidades UTF-16, como `String.length` en Dart.
fn largo(texto: &str) -> usize {
    texto.encode_utf16().count()
}

/// Byte donde cortar: último espacio hasta la posición 72; si queda antes de
/// la 36, se corta en la 72.
fn corte_titulo(texto: &str) -> usize {
    let mut unidades = 0;
    let mut byte_72 = texto.len();
    let mut espacio = None;
    for (byte, caracter) in texto.char_indices() {
        if unidades > 72 {
            break;
        }
        if unidades == 72 {
            byte_72 = byte;
        }
        if caracter == ' ' {
            espacio = Some((byte, unidades));
        }
        unidades += caracter.len_utf16();
    }
    match espacio {
        Some((byte, posicion)) if posicion >= 36 => byte,
        _ => byte_72,
    }
}

#[cfg(test)]
mod pruebas {
    use super::partes;

    #[test]
    fn titulo_y_cuerpo() {
        assert_eq!(partes("  \n"), ("Nota vacía".to_owned(), None));
        assert_eq!(partes("Hola\n\nmundo\nfin"), ("Hola".to_owned(), Some("mundo\n\nfin".to_owned())));
        let largo = format!("{} final", "palabra ".repeat(10).trim_end());
        let (titulo, cuerpo) = partes(&format!("{largo} {}", "x".repeat(10)));
        assert!(titulo.len() <= 72);
        assert!(cuerpo.is_some());
    }
}

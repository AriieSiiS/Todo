//! Consultas y cambios de notas rápidas.

use todo_dominio::enumerados::EstadoNota;

use crate::Espacio;

impl Espacio {
    /// `archiveNote`.
    pub fn archivar_nota(&mut self, id: &str) {
        if let Some(nota) = self.estado.notas.iter_mut().find(|n| n.id == id) {
            nota.estado = EstadoNota::Archivada;
        }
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

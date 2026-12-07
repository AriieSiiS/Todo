//! Orden de la vista «Todas» de «Citas de tus libros».

use std::cmp::Reverse;

use todo_dominio::biblioteca::ElementoBiblioteca;

use super::Cita;
use crate::busqueda;

/// Cómo se ordenan todas las citas juntas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OrdenTodas {
    /// Por título del libro y, dentro, por página (el orden de `de_todos`).
    #[default]
    Libro,
    Recientes,
    Antiguas,
    Autor,
}

impl OrdenTodas {
    pub const TODOS: [Self; 4] = [Self::Libro, Self::Recientes, Self::Antiguas, Self::Autor];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Libro => "Por título",
            Self::Recientes => "Más recientes",
            Self::Antiguas => "Más antiguas",
            Self::Autor => "Por autor",
        }
    }
}

/// Ordena sin perder el orden de `de_todos` entre iguales; las citas sin
/// fecha van al final en los dos órdenes por fecha.
pub fn ordenar_todas<T: std::ops::Deref<Target = ElementoBiblioteca>>(citas: &mut [(T, Cita)], orden: OrdenTodas) {
    match orden {
        OrdenTodas::Libro => {}
        OrdenTodas::Recientes => citas.sort_by_key(|(_, c)| Reverse(c.fecha)),
        OrdenTodas::Antiguas => citas.sort_by_key(|(_, c)| (c.fecha.is_none(), c.fecha)),
        OrdenTodas::Autor => citas.sort_by_cached_key(|(e, _)| busqueda::normalizar(e.ficha.author.as_deref().unwrap_or("\u{10FFFF}"))),
    }
}

#[cfg(test)]
mod pruebas {
    use serde_json::json;

    use super::*;
    use crate::biblioteca::citas::de_todos;

    fn libro(id: &str, titulo: &str, autor: &str, fechas: &[Option<&str>]) -> ElementoBiblioteca {
        let citas: Vec<_> =
            fechas.iter().enumerate().map(|(n, f)| json!({"id": format!("{id}{n}"), "text": format!("{titulo} {n}"), "created_at": f})).collect();
        let ficha = json!({"id": id, "type": "book", "title": titulo, "status": "inProgress", "author": autor, "reading": {
            "progress": 0.5, "observedAt": 1, "page": "1", "position": "", "documents": [], "cursors": {}, "quotes": citas
        }});
        serde_json::from_value(ficha).unwrap_or_else(|e| panic!("{e}"))
    }

    fn ids(citas: &[(&ElementoBiblioteca, Cita)]) -> Vec<String> {
        citas.iter().map(|(_, c)| c.id.clone()).collect()
    }

    #[test]
    fn ordena_por_fecha_por_autor_o_deja_el_de_libro() {
        let obras = [
            libro("a", "Alfa", "Zoe", &[Some("2026-11-02T10:00:00Z"), None]),
            libro("b", "Beta", "Ana", &[Some("2026-11-05T10:00:00Z"), Some("2026-10-01T10:00:00Z")]),
        ];
        let mut citas = de_todos(&obras);
        assert_eq!(ids(&citas), ["a0", "a1", "b0", "b1"]);
        ordenar_todas(&mut citas, OrdenTodas::Recientes);
        assert_eq!(ids(&citas), ["b0", "a0", "b1", "a1"]);
        ordenar_todas(&mut citas, OrdenTodas::Antiguas);
        assert_eq!(ids(&citas), ["b1", "a0", "b0", "a1"]);
        let mut citas = de_todos(&obras);
        ordenar_todas(&mut citas, OrdenTodas::Autor);
        assert_eq!(ids(&citas), ["b0", "b1", "a0", "a1"]);
    }
}

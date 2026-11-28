//! Citas de un libro (`orderedBookQuotes`, `updateBookQuote`,
//! `deleteBookQuote`).

use serde_json::{json, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;

use crate::{busqueda, Espacio};

/// Una cita guardada del Kindle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cita {
    pub id: String,
    pub texto: String,
    pub pagina: String,
    pub capitulo: String,
    pub nota: String,
    /// «Página», «Pantalla» o «Posición en KOReader» (`bookQuotePageLabel`).
    pub etiqueta_pagina: &'static str,
}

fn cadena(v: &Value, clave: &str) -> String {
    v.get(clave).and_then(Value::as_str).unwrap_or("").to_owned()
}

impl Cita {
    fn de(v: &Value) -> Self {
        let etiqueta_pagina = match v.get("page_unit").and_then(Value::as_str) {
            Some("screen") => "Pantalla",
            Some("page" | "estimated_page") => "Página",
            _ if v.get("document_id").is_none_or(Value::is_null) => "Página",
            _ => "Posición en KOReader",
        };
        Self {
            id: cadena(v, "id"),
            texto: cadena(v, "text"),
            pagina: cadena(v, "page"),
            capitulo: cadena(v, "chapter"),
            nota: cadena(v, "note"),
            etiqueta_pagina,
        }
    }
}

/// Las citas por página (si las dos la tienen) y, si no, en su orden.
pub fn ordenadas(e: &ElementoBiblioteca) -> Vec<Cita> {
    let Some(l) = e.lectura() else { return Vec::new() };
    let mut citas: Vec<(usize, Cita)> = l.citas().into_iter().map(Cita::de).enumerate().collect();
    citas.sort_by(|(a, x), (b, y)| match (x.pagina.parse::<i64>(), y.pagina.parse::<i64>()) {
        (Ok(p), Ok(q)) if p != q => p.cmp(&q),
        _ => a.cmp(b),
    });
    citas.into_iter().map(|(_, c)| c).collect()
}

/// Citas con texto de todos los libros, por título (`LibraryQuotesDialog`).
pub fn de_todos(obras: &[ElementoBiblioteca]) -> Vec<(&ElementoBiblioteca, Cita)> {
    let mut libros: Vec<&ElementoBiblioteca> = obras.iter().filter(|e| e.tipo == TipoBiblioteca::Libro).collect();
    libros.sort_by_cached_key(|e| busqueda::normalizar(&e.titulo));
    libros.into_iter().flat_map(|e| ordenadas(e).into_iter().filter(|c| !c.texto.trim().is_empty()).map(move |c| (e, c))).collect()
}

/// Busca en el libro, su autor y la cita.
pub fn coincide(libro: &ElementoBiblioteca, c: &Cita, consulta: &str) -> bool {
    let autor = libro.ficha.author.as_deref().unwrap_or("");
    busqueda::coincide(&[libro.titulo.as_str(), autor, &c.texto, &c.nota, &c.pagina, &c.capitulo].join(" "), consulta)
}

/// Reparte las citas en páginas que quepan en `alto` (`BookQuotesPanel`):
/// si no caben todas, se reservan 48 para las flechas; 8 entre citas.
pub fn repartir(alturas: &[f32], alto: f32) -> Vec<Vec<usize>> {
    let total: f32 = alturas.iter().sum::<f32>() + alturas.len().saturating_sub(1) as f32 * 8.0;
    let presupuesto = (alto - if total > alto { 48.0 } else { 0.0 }).max(1.0);
    let mut paginas: Vec<Vec<usize>> = vec![Vec::new()];
    let mut usado = 0.0;
    for (n, alto) in alturas.iter().enumerate() {
        let llena = paginas.last().is_some_and(|p| !p.is_empty());
        if llena && usado + 8.0 + alto > presupuesto {
            paginas.push(Vec::new());
            usado = 0.0;
        }
        if let Some(pagina) = paginas.last_mut() {
            usado += if pagina.is_empty() { 0.0 } else { 8.0 } + alto;
            pagina.push(n);
        }
    }
    paginas
}

/// Lo que se escribe en «Editar cita».
#[derive(Clone, Debug, Default)]
pub struct CambioCita {
    pub texto: String,
    pub pagina: String,
    pub capitulo: String,
    pub nota: String,
}

impl Espacio {
    fn lectura_de_libro(&self, obra: &str) -> Option<ElementoBiblioteca> {
        self.obra(obra).filter(|e| e.tipo == TipoBiblioteca::Libro && e.lectura().is_some()).cloned()
    }

    /// `updateBookQuote`: sin texto no se guarda.
    pub fn editar_cita(&mut self, obra: &str, cita: &str, cambio: &CambioCita) -> bool {
        let texto = cambio.texto.trim();
        let Some(mut e) = self.lectura_de_libro(obra).filter(|_| !texto.is_empty()) else { return false };
        let Some(citas) = e.reading.as_mut().and_then(|r| r.get_mut("quotes")).and_then(Value::as_array_mut) else { return false };
        let Some(c) = citas.iter_mut().find(|c| c.get("id").and_then(Value::as_str) == Some(cita)).and_then(Value::as_object_mut) else { return false };
        c.insert("text".into(), json!(texto));
        c.insert("page".into(), json!(cambio.pagina.trim()));
        c.insert("chapter".into(), json!(cambio.capitulo.trim()));
        c.insert("note".into(), json!(cambio.nota.trim()));
        c.insert("manual_edit".into(), json!(true));
        c.insert("observed_at".into(), json!(chrono::Utc::now().timestamp()));
        self.actualizar_obra(e);
        true
    }

    /// `deleteBookQuote`: la quita y la apunta como borrada para que el
    /// Kindle no la vuelva a traer.
    pub fn borrar_cita(&mut self, obra: &str, cita: &str) -> bool {
        let Some(mut e) = self.lectura_de_libro(obra) else { return false };
        let Some(lectura) = e.reading.as_mut().and_then(Value::as_object_mut) else { return false };
        let Some(citas) = lectura.get_mut("quotes").and_then(Value::as_array_mut) else { return false };
        let antes = citas.len();
        citas.retain(|c| c.get("id").and_then(Value::as_str) != Some(cita));
        if citas.len() == antes {
            return false;
        }
        let borradas = lectura.entry("deletedQuoteIds").or_insert_with(|| json!([]));
        if let Some(lista) = borradas.as_array_mut() {
            if !lista.iter().any(|v| v.as_str() == Some(cita)) {
                lista.push(json!(cita));
            }
        }
        self.actualizar_obra(e);
        true
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn libro() -> ElementoBiblioteca {
        serde_json::from_value(json!({"id": "l", "type": "book", "title": "L", "status": "inProgress", "reading": {
            "progress": 0.5, "observedAt": 1, "page": "10", "position": "", "documents": [], "cursors": {},
            "quotes": [{"id": "b", "text": "Dos", "page": "20"}, {"id": "a", "text": "Uno", "page": "5", "document_id": "d"}, {"id": "c", "text": "Tres"}]
        }}))
        .unwrap()
    }

    #[test]
    fn reparte_en_paginas() {
        assert_eq!(repartir(&[100.0, 100.0], 300.0), vec![vec![0, 1]]);
        assert_eq!(repartir(&[100.0, 100.0, 100.0], 300.0), vec![vec![0, 1], vec![2]]);
        assert_eq!(repartir(&[], 300.0), vec![Vec::<usize>::new()]);
    }

    #[test]
    fn ordena_por_pagina() {
        let ids: Vec<String> = ordenadas(&libro()).into_iter().map(|c| c.id).collect();
        assert_eq!(ids, ["a", "b", "c"]);
        assert_eq!(ordenadas(&libro())[0].etiqueta_pagina, "Posición en KOReader");
    }
}

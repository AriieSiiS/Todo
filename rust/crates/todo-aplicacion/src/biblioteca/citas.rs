//! Citas de un libro (`orderedBookQuotes`, `updateBookQuote`,
//! `deleteBookQuote`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_dominio::fecha::FechaHora;

use crate::{busqueda, Espacio};

mod orden_libros;
mod orden_todas;
pub use orden_libros::{orden_libros, OrdenLibros};
pub use orden_todas::{ordenar_todas, OrdenTodas};

/// Una cita guardada del Kindle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cita {
    pub id: String,
    pub texto: String,
    pub pagina: String,
    pub capitulo: String,
    pub nota: String,
    pub formato_texto: Vec<TramoCita>,
    pub formato_nota: Vec<TramoCita>,
    pub fecha: Option<DateTime<Utc>>,
    /// «Página», «Pantalla» o «Posición en KOReader» (`bookQuotePageLabel`).
    pub etiqueta_pagina: &'static str,
}

/// Intervalo en bytes UTF-8 y marcas tipográficas sobre el texto original.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct TramoCita {
    pub inicio: usize,
    pub fin: usize,
    pub marcas: u8,
}

fn leer_formato(v: &Value, clave: &str, texto: &str) -> Vec<TramoCita> {
    let tramos: Vec<TramoCita> = v.get(clave).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    tramos.into_iter().filter(|t| t.inicio < t.fin && texto.get(t.inicio..t.fin).is_some()).collect()
}

fn cadena(v: &Value, clave: &str) -> String {
    v.get(clave).and_then(Value::as_str).unwrap_or("").to_owned()
}

impl Cita {
    fn de(v: &Value) -> Self {
        let texto = cadena(v, "text");
        let nota = cadena(v, "note");
        let etiqueta_pagina = match v.get("page_unit").and_then(Value::as_str) {
            Some("screen") => "Pantalla",
            Some("page" | "estimated_page") => "Página",
            _ if v.get("document_id").is_none_or(Value::is_null) => "Página",
            _ => "Posición en KOReader",
        };
        Self {
            id: cadena(v, "id"),
            formato_texto: leer_formato(v, "text_format", &texto),
            formato_nota: leer_formato(v, "note_format", &nota),
            fecha: v.get("created_at").and_then(Value::as_str).and_then(FechaHora::leer).map(|fecha| fecha.instante()),
            texto,
            pagina: cadena(v, "page"),
            capitulo: cadena(v, "chapter"),
            nota,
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
    pub formato_texto: Vec<TramoCita>,
    pub formato_nota: Vec<TramoCita>,
}

fn guardar_formato(c: &mut serde_json::Map<String, Value>, clave: &str, texto: &str, tramos: &[TramoCita]) {
    let inicio = texto.len() - texto.trim_start().len();
    let fin = inicio + texto.trim().len();
    let ajustados: Vec<TramoCita> = tramos
        .iter()
        .filter_map(|t| {
            let desde = t.inicio.max(inicio);
            let hasta = t.fin.min(fin);
            let marcas = t.marcas & 15;
            (desde < hasta && marcas != 0 && texto.get(desde..hasta).is_some()).then(|| TramoCita { inicio: desde - inicio, fin: hasta - inicio, marcas })
        })
        .collect();
    if ajustados.is_empty() {
        c.remove(clave);
    } else {
        c.insert(clave.into(), json!(ajustados));
    }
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
        guardar_formato(c, "text_format", &cambio.texto, &cambio.formato_texto);
        guardar_formato(c, "note_format", &cambio.nota, &cambio.formato_nota);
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

    #[test]
    fn usa_la_fecha_del_subrayado_y_no_la_de_edicion() {
        let cita = Cita::de(&json!({"created_at": "2026-11-20T23:59:00Z", "observed_at": 1796300000, "manual_edit": true}));
        assert_eq!(cita.fecha.map(|f| f.to_rfc3339()).as_deref(), Some("2026-11-20T23:59:00+00:00"));
        assert!(Cita::de(&json!({"observed_at": 1796300000})).fecha.is_none());
    }

    fn libro() -> ElementoBiblioteca {
        serde_json::from_value(json!({"id": "l", "type": "book", "title": "L", "status": "inProgress", "reading": {
            "progress": 0.5, "observedAt": 1, "page": "10", "position": "", "documents": [], "cursors": {},
            "quotes": [{"id": "b", "text": "Dos", "page": "20"}, {"id": "a", "text": "Uno", "page": "5", "document_id": "d"}, {"id": "c", "text": "Tres"}]
        }}))
        .unwrap()
    }

    #[test]
    fn editar_cita_sin_formato_retira_las_marcas_anteriores() {
        let mut libro = libro();
        libro.reading.as_mut().unwrap()["quotes"][1]["text_format"] = json!([{"inicio": 0, "fin": 3, "marcas": 1}]);
        let mut espacio = Espacio::new(serde_json::from_value(json!({"libraryItems": [libro]})).unwrap());
        assert!(espacio.editar_cita("l", "a", &CambioCita { texto: "Otra cita".into(), ..Default::default() }));
        let cita = espacio.obra("l").unwrap().lectura().unwrap().citas().into_iter().find(|c| c["id"] == "a").unwrap();
        assert!(cita.get("text_format").is_none());
    }

    #[test]
    fn guarda_el_formato_junto_al_texto_y_ajusta_los_margenes() {
        let mut espacio = Espacio::new(serde_json::from_value(json!({"libraryItems": [libro()]})).unwrap());
        let cambio = CambioCita {
            texto: "  Árbol y raíz ".into(),
            nota: " Una nota ".into(),
            formato_texto: vec![TramoCita { inicio: 2, fin: 8, marcas: 3 }],
            formato_nota: vec![TramoCita { inicio: 1, fin: 9, marcas: 12 }],
            ..Default::default()
        };
        assert!(espacio.editar_cita("l", "a", &cambio));
        let estado = serde_json::to_value(&espacio.estado).unwrap();
        let nuevo = Espacio::new(serde_json::from_value(estado).unwrap());
        let cita = ordenadas(nuevo.obra("l").unwrap()).into_iter().find(|c| c.id == "a").unwrap();
        assert_eq!(cita.texto, "Árbol y raíz");
        assert_eq!(cita.nota, "Una nota");
        assert_eq!(cita.formato_texto, [TramoCita { inicio: 0, fin: 6, marcas: 3 }]);
        assert_eq!(cita.formato_nota, [TramoCita { inicio: 0, fin: 8, marcas: 12 }]);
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

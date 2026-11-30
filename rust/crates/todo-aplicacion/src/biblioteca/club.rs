//! Club de lectura (`readingClubMeetings` de `visibilitySettings` y
//! `library_club_lectura.dart`): libros de cada club con su sesión.

use chrono::NaiveDate;
use serde_json::{json, Map, Value};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};

use super::editor::DatosObra;
use crate::busqueda::normalizar;
use crate::Espacio;

/// Una sesión: un libro que un club lee para un día.
#[derive(Clone, Debug, PartialEq)]
pub struct SesionClub {
    pub id: String,
    /// Libro de Biblioteca o, si no está, el de la ficha guardada.
    pub libro: String,
    pub club: String,
    pub dia: NaiveDate,
    pub por_confirmar: bool,
    pub nota: Option<String>,
    /// Ficha del libro en el formato de Biblioteca, sin estado de lectura.
    pub ficha: Option<Map<String, Value>>,
}

impl SesionClub {
    /// `ReadingClubMeeting.fromJson`: sin id, libro, club o fecha no vale.
    fn leer(valor: &Value) -> Option<Self> {
        let texto = |clave: &str| valor.get(clave).and_then(Value::as_str).map(str::to_owned);
        let fecha = texto("date")?;
        Some(Self {
            id: texto("id")?,
            libro: texto("bookId")?,
            club: texto("club")?,
            dia: NaiveDate::parse_from_str(fecha.get(..10)?, "%Y-%m-%d").ok()?,
            por_confirmar: valor.get("pendingConfirmation") == Some(&Value::Bool(true)),
            nota: texto("note"),
            ficha: valor.get("book").and_then(Value::as_object).cloned(),
        })
    }

    fn json(&self) -> Value {
        let mut v = json!({ "id": self.id, "bookId": self.libro, "club": self.club, "date": self.dia.format("%Y-%m-%d").to_string() });
        if self.por_confirmar {
            v["pendingConfirmation"] = Value::Bool(true);
        }
        if let Some(nota) = self.nota.as_ref().filter(|n| !n.trim().is_empty()) {
            v["note"] = json!(nota);
        }
        if let Some(ficha) = &self.ficha {
            v["book"] = Value::Object(ficha.clone());
        }
        v
    }
}

/// Un club con sus sesiones por fecha.
pub struct Club {
    pub nombre: String,
    pub sesiones: Vec<SesionClub>,
}

impl Espacio {
    pub fn sesiones_club(&self) -> Vec<SesionClub> {
        let lista = self.estado.visibilidad.get("readingClubMeetings").and_then(Value::as_array);
        lista.into_iter().flatten().filter_map(SesionClub::leer).collect()
    }

    /// `_clubsOrdenados`: los clubs, por su primera sesión y luego por nombre.
    pub fn clubs(&self) -> Vec<Club> {
        let mut clubs: Vec<Club> = Vec::new();
        for sesion in self.sesiones_club() {
            match clubs.iter_mut().find(|c| c.nombre == sesion.club) {
                Some(club) => club.sesiones.push(sesion),
                None => clubs.push(Club { nombre: sesion.club.clone(), sesiones: vec![sesion] }),
            }
        }
        for club in &mut clubs {
            club.sesiones.sort_by_key(|s| s.dia);
        }
        clubs.sort_by(|a, b| a.sesiones[0].dia.cmp(&b.sesiones[0].dia).then_with(|| normalizar(&a.nombre).cmp(&normalizar(&b.nombre))));
        clubs
    }

    /// La primera sesión de hoy en adelante.
    pub fn proxima_sesion(&self) -> Option<SesionClub> {
        let hoy = self.ahora().date();
        self.sesiones_club().into_iter().filter(|s| s.dia >= hoy).min_by_key(|s| s.dia)
    }

    /// `_libroDeSesion`: la obra de Biblioteca o la ficha guardada en el club.
    pub fn libro_de_sesion(&self, sesion: &SesionClub) -> Option<ElementoBiblioteca> {
        if let Some(obra) = self.libro_en_biblioteca(sesion) {
            return Some(obra.clone());
        }
        let mut ficha = sesion.ficha.clone()?;
        ficha.insert("id".into(), json!(sesion.libro));
        serde_json::from_value(Value::Object(ficha)).ok()
    }

    /// El libro ya se añadió a Biblioteca (y por eso tiene estado).
    pub fn libro_en_biblioteca(&self, sesion: &SesionClub) -> Option<&ElementoBiblioteca> {
        self.obra(&sesion.libro).filter(|o| o.tipo == TipoBiblioteca::Libro)
    }

    /// Nombres de club ya usados, para sugerirlos.
    pub fn nombres_de_club(&self) -> Vec<String> {
        let mut nombres: Vec<String> = self.sesiones_club().into_iter().map(|s| s.club).collect();
        nombres.sort_by_key(|n| normalizar(n));
        nombres.dedup();
        nombres
    }

    pub fn club_por_fecha(&self) -> bool {
        self.estado.visibilidad.get("readingClubByDate") == Some(&Value::Bool(true))
    }

    /// `setReadingClubByDate` (solo se guarda cuando es `true`).
    pub fn poner_club_por_fecha(&mut self, por_fecha: bool) {
        if self.club_por_fecha() == por_fecha {
            return;
        }
        let v = self.visibilidad_mut();
        if por_fecha {
            v.insert("readingClubByDate".into(), Value::Bool(true));
        } else {
            v.remove("readingClubByDate");
        }
        self.marcar_cambio();
    }

    /// `saveReadingClubMeeting`: sustituye la del mismo id o la añade al final.
    pub fn guardar_sesion_club(&mut self, sesion: &SesionClub) {
        let mut lista: Vec<Value> = self.sesiones_club().iter().filter(|s| s.id != sesion.id).map(SesionClub::json).collect();
        lista.push(sesion.json());
        self.poner_sesiones(lista);
    }

    pub fn quitar_sesion_club(&mut self, id: &str) {
        let lista = self.sesiones_club().iter().filter(|s| s.id != id).map(SesionClub::json).collect();
        self.poner_sesiones(lista);
    }

    fn poner_sesiones(&mut self, lista: Vec<Value>) {
        let v = self.visibilidad_mut();
        if lista.is_empty() {
            v.remove("readingClubMeetings");
        } else {
            v.insert("readingClubMeetings".into(), Value::Array(lista));
        }
        self.marcar_cambio();
    }

    /// `_anadirLibroClubABiblioteca`: crea la obra con ese estado y enlaza la
    /// sesión con ella, conservando la ficha del club por si se borra.
    pub fn anadir_libro_de_club(&mut self, sesion: &SesionClub, estado: EstadoBiblioteca) {
        let Some(libro) = self.libro_de_sesion(sesion) else { return };
        let mut datos = DatosObra::de(&libro);
        datos.tipo = TipoBiblioteca::Libro;
        datos.estado = estado;
        datos.completado = None;
        datos.valoracion.clear();
        datos.pagina.clear();
        let id = self.crear_obra(&datos);
        let ficha = sesion.ficha.clone().or_else(|| serde_json::to_value(&libro).ok().and_then(|v| v.as_object().cloned()));
        self.guardar_sesion_club(&SesionClub { libro: id, ficha, ..sesion.clone() });
    }
}

#[cfg(test)]
#[path = "club_pruebas.rs"]
mod pruebas;

/// «jueves, 14 de enero de 2027» (`_fechaSesionClub`).
pub fn fecha_sesion(dia: NaiveDate) -> String {
    use chrono::Datelike;
    format!("{}, {} de {} de {}", crate::formato::dia_largo(dia).to_lowercase(), dia.day(), crate::formato::mes_largo(dia), dia.year())
}

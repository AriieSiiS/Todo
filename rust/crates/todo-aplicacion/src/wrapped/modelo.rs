//! Ajustes, estado y publicación de los Wrapped (`wrapped_modelo.dart`).
//!
//! Los ajustes viven en `wrapped/ajustes.json` y el estado de avisos y
//! vistas en `wrapped/estado.json`; la guía de variables está en
//! `docs/WRAPPED.md`.

use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde_json::{json, Map, Value};

/// Tipos de Wrapped, en el orden de la ventana.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tipo {
    Libros,
    General,
    Pantalla,
    Juegos,
}

impl Tipo {
    pub const TODOS: [Tipo; 4] = [Tipo::Libros, Tipo::General, Tipo::Pantalla, Tipo::Juegos];

    /// Identificador estable en archivos y nombres de imagen.
    pub fn clave(self) -> &'static str {
        match self {
            Tipo::Libros => "libros",
            Tipo::General => "general",
            Tipo::Pantalla => "pantalla",
            Tipo::Juegos => "juegos",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Tipo::Libros => "Libros",
            Tipo::General => "Biblioteca",
            Tipo::Pantalla => "Series y películas",
            Tipo::Juegos => "Videojuegos",
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Tipo::Libros => "Tu año en libros",
            Tipo::General => "Tu año en Biblioteca",
            Tipo::Pantalla => "Tu año en series y películas",
            Tipo::Juegos => "Tu año en videojuegos",
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Tipo> {
        Tipo::TODOS.into_iter().find(|t| t.clave() == clave)
    }

    /// Pista que suena por defecto.
    pub fn pista(self) -> &'static str {
        match self {
            Tipo::Libros | Tipo::General => "aurora",
            Tipo::Pantalla => "cronica",
            Tipo::Juegos => "neon",
        }
    }
}

/// Variables de un Wrapped; todas opcionales (`AjustesWrappedTipo`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AjustesTipo {
    pub portada: Option<String>,
    pub destacado: Option<String>,
    pub excluir: Vec<String>,
    pub ocultar: Vec<String>,
    pub titulo: Option<String>,
    pub nombre: Option<String>,
    pub mensaje_final: Option<String>,
    pub cita: Option<String>,
    pub musica: Option<String>,
    pub paleta: Option<String>,
    pub segundos: Option<i64>,
}

fn unir(base: &[String], propio: &[String]) -> Vec<String> {
    let mut lista = base.to_vec();
    lista.extend(propio.iter().filter(|v| !base.contains(v)).cloned());
    lista
}

impl AjustesTipo {
    pub fn sin_musica(&self) -> bool {
        self.musica.as_deref().is_some_and(|m| m.trim().eq_ignore_ascii_case("ninguna"))
    }

    /// Segundos por diapositiva (7 si no se dice).
    pub fn segundos(&self) -> i64 {
        self.segundos.unwrap_or(7)
    }

    /// Los de un año sobre los generales del tipo.
    pub fn sobre(&self, base: &AjustesTipo) -> AjustesTipo {
        let o = |a: &Option<String>, b: &Option<String>| a.clone().or_else(|| b.clone());
        AjustesTipo {
            portada: o(&self.portada, &base.portada),
            destacado: o(&self.destacado, &base.destacado),
            excluir: unir(&base.excluir, &self.excluir),
            ocultar: unir(&base.ocultar, &self.ocultar),
            titulo: o(&self.titulo, &base.titulo),
            nombre: o(&self.nombre, &base.nombre),
            mensaje_final: o(&self.mensaje_final, &base.mensaje_final),
            cita: o(&self.cita, &base.cita),
            musica: o(&self.musica, &base.musica),
            paleta: o(&self.paleta, &base.paleta),
            segundos: self.segundos.or(base.segundos),
        }
    }

    pub fn desde_json(json: &Map<String, Value>) -> Self {
        let texto = |c: &str| json.get(c).and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned);
        let lista = |c: &str| {
            json.get(c).and_then(Value::as_array).map_or(Vec::new(), |l| l.iter().filter_map(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).collect())
        };
        AjustesTipo {
            portada: texto("portada"),
            destacado: texto("destacado"),
            excluir: lista("excluir"),
            ocultar: lista("ocultar"),
            titulo: texto("titulo"),
            nombre: texto("nombre"),
            mensaje_final: texto("mensajeFinal"),
            cita: texto("cita"),
            musica: texto("musica"),
            paleta: texto("paleta"),
            segundos: json.get("segundosPorDiapositiva").and_then(Value::as_f64).map(|s| (s.round() as i64).clamp(3, 30)),
        }
    }

    pub fn json(&self) -> Map<String, Value> {
        let mut m = Map::new();
        let textos = [
            ("portada", &self.portada),
            ("destacado", &self.destacado),
            ("titulo", &self.titulo),
            ("nombre", &self.nombre),
            ("mensajeFinal", &self.mensaje_final),
            ("cita", &self.cita),
            ("musica", &self.musica),
            ("paleta", &self.paleta),
        ];
        for (clave, valor) in textos {
            if let Some(v) = valor {
                m.insert(clave.into(), v.clone().into());
            }
        }
        for (clave, lista) in [("excluir", &self.excluir), ("ocultar", &self.ocultar)] {
            if !lista.is_empty() {
                m.insert(clave.into(), lista.clone().into());
            }
        }
        if let Some(s) = self.segundos {
            m.insert("segundosPorDiapositiva".into(), s.into());
        }
        m
    }
}

/// Fecha de publicación y variables por tipo y año (`AjustesWrapped`). La
/// clave `libros` vale para todos los años y `libros-2026` solo para ese.
#[derive(Clone, Debug, PartialEq)]
pub struct Ajustes {
    pub automatico: bool,
    pub mes: u32,
    pub dia: u32,
    pub hora: u32,
    pub por_clave: BTreeMap<String, AjustesTipo>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { automatico: true, mes: 12, dia: 31, hora: 10, por_clave: BTreeMap::new() }
    }
}

pub fn clave_de(tipo: Tipo, anio: i32) -> String {
    format!("{}-{anio}", tipo.clave())
}

impl Ajustes {
    pub fn para(&self, tipo: Tipo, anio: i32) -> AjustesTipo {
        let base = self.por_clave.get(tipo.clave()).cloned().unwrap_or_default();
        self.por_clave.get(&clave_de(tipo, anio)).map_or_else(|| base.clone(), |a| a.sobre(&base))
    }

    /// Momento en que el Wrapped de `anio` queda listo; en enero o febrero
    /// es el año siguiente (el año ya cerrado).
    pub fn publicacion(&self, anio: i32) -> NaiveDateTime {
        let mes = self.mes.clamp(1, 12);
        let real = if mes <= 2 { anio + 1 } else { anio };
        let siguiente = if mes == 12 { NaiveDate::from_ymd_opt(real + 1, 1, 1) } else { NaiveDate::from_ymd_opt(real, mes + 1, 1) };
        let ultimo = siguiente.and_then(|d| d.pred_opt()).map_or(28, |d| d.day());
        let dia = NaiveDate::from_ymd_opt(real, mes, self.dia.clamp(1, ultimo)).unwrap_or_default();
        dia.and_hms_opt(self.hora.min(23), 0, 0).unwrap_or_default()
    }

    /// Cambia las variables de un tipo para ese año o para todos.
    pub fn con_tipo(&mut self, tipo: Tipo, anio: i32, valor: AjustesTipo, todos_los_anios: bool) {
        let clave = if todos_los_anios { tipo.clave().to_owned() } else { clave_de(tipo, anio) };
        self.por_clave.insert(clave, valor);
    }

    pub fn desde_json(json: &Value) -> Self {
        let publicacion = json.get("publicacion");
        let leer = |c: &str, defecto: u32| publicacion.and_then(|p| p.get(c)).and_then(Value::as_f64).map_or(defecto, |v| v.round().max(0.0) as u32);
        let por_clave = json
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(clave, _)| Tipo::desde_clave(clave.split('-').next().unwrap_or_default()).is_some())
            .filter_map(|(clave, valor)| Some((clave.clone(), AjustesTipo::desde_json(valor.as_object()?))))
            .collect();
        Ajustes {
            automatico: json.get("automatico").and_then(Value::as_bool).unwrap_or(true),
            mes: leer("mes", 12),
            dia: leer("dia", 31),
            hora: leer("hora", 10),
            por_clave,
        }
    }

    pub fn json(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("automatico".into(), self.automatico.into());
        m.insert("publicacion".into(), json!({ "mes": self.mes, "dia": self.dia, "hora": self.hora }));
        for (clave, valor) in &self.por_clave {
            let valor = valor.json();
            if !valor.is_empty() {
                m.insert(clave.clone(), Value::Object(valor));
            }
        }
        m
    }

    /// El archivo nuevo sobre el que había: conserva las claves que alguien
    /// añadió a mano y quita las conocidas que ya no están.
    pub fn sobre_archivo(&self, previo: Option<&Value>) -> Value {
        let mut todo = previo.and_then(Value::as_object).cloned().unwrap_or_default();
        let nuevo = self.json();
        todo.retain(|clave, _| {
            let conocida = clave == "automatico" || clave == "publicacion" || Tipo::desde_clave(clave.split('-').next().unwrap_or_default()).is_some();
            !conocida || nuevo.contains_key(clave)
        });
        todo.extend(nuevo);
        Value::Object(todo)
    }
}

/// Cuándo se avisó y se vio cada Wrapped (`libros-2026` → fecha ISO).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EstadoWrapped {
    pub avisados: BTreeMap<String, String>,
    pub vistos: BTreeMap<String, String>,
}

impl EstadoWrapped {
    pub fn visto(&self, tipo: Tipo, anio: i32) -> bool {
        self.vistos.contains_key(&clave_de(tipo, anio))
    }

    pub fn avisado(&self, tipo: Tipo, anio: i32) -> bool {
        self.avisados.contains_key(&clave_de(tipo, anio))
    }

    pub fn marcar_visto(&mut self, tipo: Tipo, anio: i32, cuando: NaiveDateTime) {
        self.vistos.insert(clave_de(tipo, anio), iso(cuando));
    }

    pub fn marcar_avisado(&mut self, tipo: Tipo, anio: i32, cuando: NaiveDateTime) {
        self.avisados.insert(clave_de(tipo, anio), iso(cuando));
    }

    pub fn desde_json(json: &Value) -> Self {
        let fechas = |c: &str| {
            json.get(c)
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect()
        };
        EstadoWrapped { avisados: fechas("avisados"), vistos: fechas("vistos") }
    }

    pub fn json(&self) -> Value {
        json!({ "avisados": self.avisados, "vistos": self.vistos })
    }
}

fn iso(cuando: NaiveDateTime) -> String {
    cuando.format("%Y-%m-%dT%H:%M:%S%.3f").to_string()
}

/// Cuántos días sigue avisando la app de un Wrapped sin ver.
pub const DIAS_DE_AVISO: i64 = 45;

/// Wrapped publicados y sin ver en `ahora`; `con_datos` quita los años vacíos.
pub fn listos(ahora: NaiveDateTime, ajustes: &Ajustes, estado: &EstadoWrapped, con_datos: impl Fn(Tipo, i32) -> bool) -> Vec<(Tipo, i32)> {
    if !ajustes.automatico {
        return Vec::new();
    }
    let mut lista = Vec::new();
    for tipo in Tipo::TODOS {
        for anio in [ahora.year(), ahora.year() - 1] {
            let fecha = ajustes.publicacion(anio);
            if ahora < fecha || (ahora - fecha).num_days() > DIAS_DE_AVISO || estado.visto(tipo, anio) || !con_datos(tipo, anio) {
                continue;
            }
            lista.push((tipo, anio));
        }
    }
    lista
}

/// Título sin mayúsculas, tildes ni signos (`normalizarTituloWrapped`).
pub fn normalizar(texto: &str) -> String {
    let limpio: String = texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c if c.is_ascii_lowercase() || c.is_ascii_digit() => c,
            _ => ' ',
        })
        .collect();
    limpio.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Pista del catálogo propio del Wrapped (composiciones originales).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pista {
    pub id: &'static str,
    pub nombre: &'static str,
    pub estilo: &'static str,
    pub archivo: &'static str,
}

pub const PISTAS: [Pista; 6] = [
    Pista { id: "aurora", nombre: "Aurora", estilo: "Épica suave", archivo: "aurora.mp3" },
    Pista { id: "taberna", nombre: "Taberna del bardo", estilo: "Lofi medieval", archivo: "taberna.mp3" },
    Pista { id: "bardo", nombre: "Nocturno del bardo", estilo: "Lofi medieval con lluvia", archivo: "bardo.mp3" },
    Pista { id: "cafe", nombre: "Café y papel", estilo: "Lofi jazz", archivo: "cafe.mp3" },
    Pista { id: "cronica", nombre: "Crónica", estilo: "Épica orquestal", archivo: "cronica.mp3" },
    Pista { id: "neon", nombre: "Páginas de neón", estilo: "Synthwave", archivo: "neon.mp3" },
];

pub fn pista(valor: Option<&str>) -> Option<&'static Pista> {
    let clave = valor?.trim().to_lowercase();
    PISTAS.iter().find(|p| p.id == clave)
}

/// Qué suena con un valor de `musica`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Musica {
    Ninguna,
    /// Archivo de `assets/wrapped/musica`.
    Pista(&'static str),
    /// Ruta de un mp3 propio.
    Archivo(String),
}

pub fn musica(valor: Option<&str>, tipo: Tipo) -> Musica {
    match valor.map(str::trim).filter(|v| !v.is_empty()) {
        None => Musica::Pista(pista(Some(tipo.pista())).map_or("aurora.mp3", |p| p.archivo)),
        Some(v) if v.eq_ignore_ascii_case("ninguna") => Musica::Ninguna,
        Some(v) => pista(Some(v)).map_or_else(|| Musica::Archivo(v.to_owned()), |p| Musica::Pista(p.archivo)),
    }
}

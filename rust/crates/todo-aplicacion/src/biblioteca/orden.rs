//! Órdenes de Biblioteca (`LibrarySortOrder` y `_sortLibraryItems`).

use std::cmp::Ordering;
use std::collections::HashMap;

use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Orden {
    #[default]
    Recientes,
    Antiguos,
    TituloAsc,
    TituloDesc,
    Valoracion,
    SalidaDesc,
    SalidaAsc,
    Creador,
    Genero,
    Plataforma,
    Formato,
    MasPaginas,
    MenosPaginas,
    MasDuracion,
    MenosDuracion,
    Pais,
    Logros,
    LogrosCompletos,
}

const COMUNES: [Orden; 9] = [
    Orden::Recientes,
    Orden::Antiguos,
    Orden::TituloAsc,
    Orden::TituloDesc,
    Orden::Valoracion,
    Orden::SalidaDesc,
    Orden::SalidaAsc,
    Orden::Creador,
    Orden::Genero,
];

impl Orden {
    /// `_sortLabel`.
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Recientes => "Recientes",
            Self::Antiguos => "Más antiguo",
            Self::TituloAsc => "A-Z",
            Self::TituloDesc => "Z-A",
            Self::Valoracion => "Valoración",
            Self::SalidaDesc => "Año de salida",
            Self::SalidaAsc => "Año de salida antiguo",
            Self::Creador => "Creador / autor",
            Self::Genero => "Género",
            Self::Plataforma => "Plataforma",
            Self::Formato => "Formato",
            Self::MasPaginas => "Más páginas",
            Self::MenosPaginas => "Menos páginas",
            Self::MasDuracion => "Más duración",
            Self::MenosDuracion => "Menos duración",
            Self::Pais => "País",
            Self::Logros => "% de logros",
            Self::LogrosCompletos => "100 % de logros",
        }
    }

    /// `_sortLabelForType`.
    pub fn etiqueta_para(self, tipo: TipoBiblioteca) -> &'static str {
        use TipoBiblioteca::{Juego, Libro, PeliSerie};
        match (self, tipo) {
            (Self::SalidaDesc, Juego) => "Año de salida",
            (Self::SalidaDesc, Libro) => "Año de publicación",
            (Self::SalidaDesc, PeliSerie) => "Año de estreno",
            (Self::SalidaAsc, Juego) => "Salida más antigua",
            (Self::SalidaAsc, Libro) => "Publicación más antigua",
            (Self::SalidaAsc, PeliSerie) => "Estreno más antiguo",
            (Self::Creador, Juego) => "Desarrollador",
            (Self::Creador, Libro) => "Autor",
            (Self::Creador, PeliSerie) => "Director / creador",
            _ => self.etiqueta(),
        }
    }

    /// Órdenes de la vista «Todas» (`_sortOptionsForAll`).
    pub fn de_todas() -> &'static [Orden] {
        &COMUNES
    }

    /// Órdenes de un tipo (`_sortOptionsForType`).
    pub fn de_tipo(tipo: TipoBiblioteca) -> Vec<Orden> {
        let propios: &[Orden] = match tipo {
            TipoBiblioteca::Juego => &[Self::Plataforma, Self::Formato, Self::MasDuracion, Self::MenosDuracion, Self::Logros, Self::LogrosCompletos],
            TipoBiblioteca::Libro => &[Self::Formato, Self::MasPaginas, Self::MenosPaginas],
            TipoBiblioteca::PeliSerie => &[Self::MasDuracion, Self::MenosDuracion, Self::Pais],
        };
        COMUNES.iter().chain(propios).copied().collect()
    }

    /// El orden si la vista lo ofrece; si no, «Recientes».
    pub fn efectivo(self, tipo: Option<TipoBiblioteca>) -> Orden {
        let vale = tipo.map_or_else(|| COMUNES.contains(&self), |t| Self::de_tipo(t).contains(&self));
        if vale {
            self
        } else {
            Self::Recientes
        }
    }
}

/// `_sortText`.
pub fn texto_orden(valor: Option<&str>) -> String {
    valor.unwrap_or("").trim().to_lowercase()
}

/// Primer número de un texto (`_extractFirstNumber`).
pub fn primer_numero(valor: Option<&str>) -> i64 {
    let texto = valor.unwrap_or("");
    let cifras: String = texto.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect();
    cifras.parse().unwrap_or(0)
}

/// `_libraryCreator`.
pub fn creador(e: &ElementoBiblioteca) -> String {
    let f = &e.ficha;
    texto_orden(match e.tipo {
        TipoBiblioteca::Juego => f.developer.as_deref().or(f.creador.as_deref()),
        TipoBiblioteca::Libro => f.author.as_deref().or(f.creador.as_deref()),
        TipoBiblioteca::PeliSerie => f.creador.as_deref(),
    })
}

/// Momento para «Recientes»: la finalización o el último cambio (en milisegundos).
fn momento(e: &ElementoBiblioteca) -> i64 {
    e.completado.as_ref().or(e.actualizado.as_ref()).map_or(0, |f| f.instante().timestamp_millis())
}

pub fn comparar(a: &ElementoBiblioteca, b: &ElementoBiblioteca, orden: Orden, logros: &dyn Fn(&str) -> f64) -> Ordering {
    let (fa, fb) = (&a.ficha, &b.ficha);
    let texto = |x: &Option<String>, y: &Option<String>| texto_orden(x.as_deref()).cmp(&texto_orden(y.as_deref()));
    let numero = |x: &Option<String>, y: &Option<String>| primer_numero(x.as_deref()).cmp(&primer_numero(y.as_deref()));
    let resultado = match orden {
        Orden::Recientes => momento(b).cmp(&momento(a)),
        Orden::Antiguos => momento(a).cmp(&momento(b)),
        Orden::TituloAsc => texto_orden(Some(&a.titulo)).cmp(&texto_orden(Some(&b.titulo))),
        Orden::TituloDesc => texto_orden(Some(&b.titulo)).cmp(&texto_orden(Some(&a.titulo))),
        Orden::Valoracion => b.valoracion.unwrap_or(-1.0).total_cmp(&a.valoracion.unwrap_or(-1.0)),
        Orden::SalidaDesc => fb.anio_salida.unwrap_or(0).cmp(&fa.anio_salida.unwrap_or(0)),
        Orden::SalidaAsc => fa.anio_salida.unwrap_or(9999).cmp(&fb.anio_salida.unwrap_or(9999)),
        Orden::Creador => creador(a).cmp(&creador(b)),
        Orden::Genero => texto(&fa.genre, &fb.genre),
        Orden::Plataforma => texto(&fa.platform, &fb.platform),
        Orden::Formato => texto(&fa.format, &fb.format),
        Orden::MasPaginas => numero(&fb.pages, &fa.pages),
        Orden::MenosPaginas => numero(&fa.pages, &fb.pages),
        Orden::MasDuracion => numero(&fb.duration, &fa.duration),
        Orden::MenosDuracion => numero(&fa.duration, &fb.duration),
        Orden::Pais => texto(&fa.country, &fb.country),
        Orden::Logros | Orden::LogrosCompletos => logros(&b.id).total_cmp(&logros(&a.id)),
    };
    resultado.then_with(|| texto_orden(Some(&a.titulo)).cmp(&texto_orden(Some(&b.titulo))))
}

/// Autor de un libro para juntar sus obras; vacío en el resto de tipos.
fn autor_para_agrupar(e: &ElementoBiblioteca) -> String {
    if e.tipo == TipoBiblioteca::Libro {
        texto_orden(e.ficha.author.as_deref())
    } else {
        String::new()
    }
}

fn grupo(e: &ElementoBiblioteca) -> String {
    let universo = texto_orden(e.universo.as_deref());
    let saga = texto_orden(e.saga.as_deref());
    let autor = autor_para_agrupar(e);
    if !universo.is_empty() {
        format!("u:{universo}")
    } else if !saga.is_empty() {
        format!("s:{saga}")
    } else if !autor.is_empty() {
        format!("a:{autor}")
    } else {
        format!("i:{}", e.id)
    }
}

fn subgrupo(e: &ElementoBiblioteca) -> String {
    let saga = texto_orden(e.saga.as_deref());
    if saga.is_empty() {
        format!("a:{}", autor_para_agrupar(e))
    } else {
        format!("s:{saga}")
    }
}

/// Ordena; en «Recientes» junta universo, saga y autor en la posición de su
/// miembro más reciente. `logros` da el % de logros de un juego (-1 sin datos).
pub fn ordenar<'a>(fuente: impl IntoIterator<Item = &'a ElementoBiblioteca>, orden: Orden, logros: &dyn Fn(&str) -> f64) -> Vec<&'a ElementoBiblioteca> {
    let mut lista: Vec<&ElementoBiblioteca> = fuente.into_iter().collect();
    lista.sort_by(|a, b| comparar(a, b, orden, logros));
    if orden != Orden::Recientes {
        return lista;
    }
    let mut claves: Vec<String> = Vec::new();
    let mut grupos: HashMap<String, Vec<&ElementoBiblioteca>> = HashMap::new();
    for e in lista {
        let clave = grupo(e);
        if !grupos.contains_key(&clave) {
            claves.push(clave.clone());
        }
        grupos.entry(clave).or_default().push(e);
    }
    claves.into_iter().flat_map(|c| ordenar_grupo(grupos.remove(&c).unwrap_or_default())).collect()
}

/// Dentro de un grupo, cada saga junta y por número (estable).
fn ordenar_grupo(mut grupo: Vec<&ElementoBiblioteca>) -> Vec<&ElementoBiblioteca> {
    if grupo.len() < 2 {
        return grupo;
    }
    let mut primera: HashMap<String, usize> = HashMap::new();
    for (i, e) in grupo.iter().enumerate() {
        primera.entry(subgrupo(e)).or_insert(i);
    }
    grupo.sort_by_key(|e| (primera[&subgrupo(e)], e.numero_saga.unwrap_or(1 << 30)));
    grupo
}

/// Nombres distintos, sin vacíos y en orden alfabético (`_libraryDistinctNames`).
pub fn nombres_distintos<'a>(valores: impl IntoIterator<Item = Option<&'a str>>) -> Vec<String> {
    let mut nombres: Vec<String> = Vec::new();
    for v in valores.into_iter().flatten().map(str::trim).filter(|v| !v.is_empty()) {
        if !nombres.iter().any(|n| n == v) {
            nombres.push(v.to_owned());
        }
    }
    nombres.sort_by_key(|n| n.to_lowercase());
    nombres
}

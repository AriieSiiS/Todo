//! Lo que se escribe en el editor de Biblioteca (`_LibraryItemDialog`) y en
//! el de propósitos (`_LibraryGoalDialog`), y cómo pasa a la ficha.

use todo_dominio::biblioteca::{ElementoBiblioteca, Ficha};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoPublicacion, TipoBiblioteca, TipoMedio};
use todo_dominio::fecha::FechaHora;

use super::ficha::enlace_externo;

/// Tipos de libro y formatos que ofrecen los desplegables.
pub const TIPOS_LIBRO: [&str; 3] = ["Libro", "Manga", "Cómic"];
pub const FORMATOS_LIBRO: [&str; 2] = ["Físico", "eBook"];

/// Textos y opciones del editor, tal como están en los campos.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosObra {
    pub tipo: TipoBiblioteca,
    pub estado: EstadoBiblioteca,
    pub completado: Option<FechaHora>,
    pub medio: TipoMedio,
    pub titulo: String,
    pub plataforma: String,
    pub desarrollador: String,
    pub autor: String,
    pub anio_salida: String,
    /// Director o creador; en libros, el tipo («Libro», «Manga», «Cómic»).
    pub creador: String,
    pub formato: String,
    pub genero: String,
    pub duracion: String,
    pub pais: String,
    pub paginas: String,
    /// Página puesta a mano (solo al editar un libro).
    pub pagina: String,
    pub nota: String,
    pub valoracion: String,
    pub portada: String,
    pub enlace: String,
    pub universo: String,
    pub saga: String,
    pub numero_saga: String,
    pub ver_numero_saga: bool,
    pub temporadas: String,
    pub temporada: Option<i64>,
    pub nueva_temporada: bool,
    pub progreso_actual: String,
    pub progreso_total: String,
    pub progreso_temporada: String,
    pub publicacion: Option<EstadoPublicacion>,
}

fn texto(valor: Option<&str>) -> String {
    valor.unwrap_or("").to_owned()
}

fn numero(valor: Option<i64>) -> String {
    valor.map(|n| n.to_string()).unwrap_or_default()
}

/// Texto recortado, o `None` si queda vacío.
fn limpio(valor: &str) -> Option<String> {
    Some(valor.trim().to_owned()).filter(|v| !v.is_empty())
}

/// Entero mayor que `minimo`, si se puede leer.
fn entero_desde(valor: &str, minimo: i64) -> Option<i64> {
    valor.trim().parse().ok().filter(|n| *n >= minimo)
}

/// `_notaGuardada`: la nota entre 0 y 5, con coma o punto.
pub fn nota_guardada(valor: &str) -> Option<f64> {
    let nota: f64 = valor.trim().replace(',', ".").parse().ok()?;
    nota.is_finite().then(|| nota.clamp(0.0, 5.0))
}

/// `_LimiteNotaSobre5`: una cifra, coma o punto y hasta dos decimales, sin
/// pasar de 5.
pub fn nota_admitida(valor: &str) -> bool {
    if valor.is_empty() {
        return true;
    }
    let (entera, decimales) = match valor.split_once([',', '.']) {
        Some((e, d)) => (e, Some(d)),
        None => (valor, None),
    };
    let cifras = |t: &str, max: usize| t.len() <= max && t.chars().all(|c| c.is_ascii_digit());
    if !cifras(entera, 1) || !decimales.is_none_or(|d| cifras(d, 2)) {
        return false;
    }
    valor.replace(',', ".").parse::<f64>().map_or(true, |n| n <= 5.0)
}

impl DatosObra {
    /// Editor vacío para añadir.
    pub fn nuevo(tipo: TipoBiblioteca, estado: EstadoBiblioteca) -> Self {
        Self { tipo, estado, ..Self::default() }
    }

    /// `initState` al editar una obra.
    pub fn de(e: &ElementoBiblioteca) -> Self {
        let f = &e.ficha;
        let pagina = e.lectura().filter(|l| l.posicion().is_empty()).map_or(String::new(), |l| l.pagina().to_owned());
        Self {
            tipo: e.tipo,
            estado: e.estado,
            completado: e.completado.clone(),
            medio: f.medio.unwrap_or_default(),
            titulo: e.titulo.clone(),
            plataforma: texto(f.platform.as_deref()),
            desarrollador: texto(f.developer.as_deref()),
            autor: texto(f.author.as_deref()),
            anio_salida: numero(f.anio_salida),
            creador: texto(f.creador.as_deref()),
            formato: texto(f.format.as_deref()),
            genero: texto(f.genre.as_deref()),
            duracion: texto(f.duration.as_deref()),
            pais: texto(f.country.as_deref()),
            paginas: texto(f.pages.as_deref()),
            pagina,
            nota: texto(f.note.as_deref()),
            valoracion: e.valoracion.map(valoracion_dart).unwrap_or_default(),
            portada: texto(e.portada.as_deref()),
            enlace: texto(e.enlace.as_deref()),
            universo: texto(e.universo.as_deref()),
            saga: texto(e.saga.as_deref()),
            numero_saga: numero(e.numero_saga),
            ver_numero_saga: e.ver_numero_saga,
            temporadas: numero(e.temporadas),
            temporada: e.temporada,
            nueva_temporada: e.nueva_temporada,
            progreso_actual: numero(e.progreso_actual),
            progreso_total: numero(e.progreso_total),
            progreso_temporada: numero(e.progreso_temporada),
            publicacion: e.publicacion,
        }
    }

    pub fn manga(&self) -> bool {
        self.tipo == TipoBiblioteca::Libro && self.creador == "Manga"
    }

    pub fn serie(&self) -> bool {
        self.tipo == TipoBiblioteca::PeliSerie && self.medio == TipoMedio::Serie
    }

    /// `_admiteProgreso`: series y mangas llevan episodios o capítulos.
    pub fn admite_progreso(&self) -> bool {
        self.serie() || self.manga()
    }

    /// Tipo de libro o formato elegido; si no es una opción, la de reserva
    /// (`_dropdownTextField`).
    pub fn opcion<'a>(valor: &str, opciones: &[&'a str], reserva: &'a str) -> &'a str {
        opciones.iter().copied().find(|o| *o == valor).unwrap_or(reserva)
    }

    /// Ajusta el tipo de libro y el formato a una opción válida.
    pub fn normalizar_libro(&mut self) {
        if self.tipo == TipoBiblioteca::Libro {
            self.creador = Self::opcion(&self.creador, &TIPOS_LIBRO, "Libro").to_owned();
            self.formato = Self::opcion(&self.formato, &FORMATOS_LIBRO, "eBook").to_owned();
        }
    }

    pub fn numero_saga(&self) -> Option<i64> {
        entero_desde(&self.numero_saga, 1)
    }

    /// Ficha común a obras y propósitos, con los campos de su tipo.
    pub fn ficha(&self) -> Ficha {
        let de = |tipo: TipoBiblioteca, valor: &str| limpio(valor).filter(|_| self.tipo == tipo);
        let creador = limpio(&self.creador).filter(|_| self.tipo != TipoBiblioteca::Juego);
        let formato = if self.tipo == TipoBiblioteca::Juego { Some("Digital".to_owned()) } else { limpio(&self.formato) };
        Ficha {
            note: limpio(&self.nota),
            platform: de(TipoBiblioteca::Juego, &self.plataforma),
            developer: de(TipoBiblioteca::Juego, &self.desarrollador),
            author: de(TipoBiblioteca::Libro, &self.autor),
            medio: (self.tipo == TipoBiblioteca::PeliSerie).then_some(self.medio),
            anio_salida: self.anio_salida.trim().parse().ok(),
            creador,
            genre: limpio(&self.genero),
            format: formato,
            duration: limpio(&self.duracion),
            pages: de(TipoBiblioteca::Libro, &self.paginas),
            country: de(TipoBiblioteca::PeliSerie, &self.pais),
        }
    }

    /// `_save`: pasa los campos a la obra (al añadir, a una en blanco).
    pub fn aplicar(&self, e: &mut ElementoBiblioteca) {
        let completada = self.estado == EstadoBiblioteca::Completado;
        e.titulo = self.titulo.trim().to_owned();
        e.estado = self.estado;
        e.poner_completado(self.completado.clone().filter(|_| completada));
        e.portada = limpio(&self.portada);
        e.enlace = enlace_externo(Some(&self.enlace));
        e.valoracion = if self.valoracion.trim().is_empty() { None } else { nota_guardada(&self.valoracion).or(e.valoracion) };
        e.ficha = self.ficha();
        e.universo = limpio(&self.universo);
        e.saga = limpio(&self.saga);
        e.numero_saga = self.numero_saga();
        e.ver_numero_saga = e.numero_saga.is_some() && e.saga.is_some() && self.ver_numero_saga;
        e.temporadas = entero_desde(&self.temporadas, 1).filter(|_| self.serie());
        e.nueva_temporada = self.serie() && self.nueva_temporada;
        let progreso = self.admite_progreso();
        e.progreso_actual = entero_desde(&self.progreso_actual, 0).filter(|_| progreso);
        e.progreso_total = entero_desde(&self.progreso_total, 1).filter(|_| progreso);
        e.progreso_temporada = entero_desde(&self.progreso_temporada, 1).filter(|_| self.serie());
        e.temporada = None;
        if self.serie() {
            if let Some(numero) = self.temporada.or_else(|| super::temporadas::numero_del_titulo(&e.titulo)) {
                super::temporadas::fijar(e, numero);
            }
        }
        e.publicacion = self.publicacion.filter(|_| self.manga());
    }
}

/// `double.toString()` de Dart: «4.0», «4.5».
fn valoracion_dart(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{v:.1}")
    } else {
        v.to_string()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn notas() {
        assert_eq!(nota_guardada("4,5"), Some(4.5));
        assert_eq!(nota_guardada("7"), Some(5.0));
        assert_eq!(nota_guardada("x"), None);
        assert!(nota_admitida("4,25"));
        assert!(nota_admitida("5."));
        assert!(!nota_admitida("5,5"));
        assert!(!nota_admitida("12"));
        assert!(!nota_admitida("4,255"));
        assert_eq!(valoracion_dart(4.0), "4.0");
    }

    #[test]
    fn juego_sin_campos_de_libro() {
        let mut d = DatosObra::nuevo(TipoBiblioteca::Juego, EstadoBiblioteca::Pendiente);
        d.titulo = " Prey ".into();
        d.autor = "Nadie".into();
        d.enlace = "store.steampowered.com/app/480490/".into();
        let mut e = ElementoBiblioteca::default();
        d.aplicar(&mut e);
        assert_eq!(e.titulo, "Prey");
        assert_eq!(e.ficha.author, None);
        assert_eq!(e.ficha.format.as_deref(), Some("Digital"));
        assert_eq!(e.enlace.as_deref(), Some("https://store.steampowered.com/app/480490/"));
    }
}

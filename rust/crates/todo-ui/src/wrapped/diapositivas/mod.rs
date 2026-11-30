//! Diapositivas de cada Wrapped (`wrapped_diapositivas.dart`).
//!
//! - `piezas`: marco, marca de agua, cifras y portadas comunes.
//! - `comun`: las que comparten todos los tipos (portada, mes a mes…).
//! - `libros`, `pantalla`, `juegos`, `general`: las propias de cada tipo.

mod comun;
mod comun2;
mod comun3;
mod comun4;
mod extras;
mod graficas;
mod libros;
mod piezas;

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{AnyElement, Window};
use todo_aplicacion::wrapped::obras::Obra;
use todo_aplicacion::wrapped::{Resumen, Tipo};

use super::calculado::Calculado;
use super::diapositiva::{Construir, Diapositiva};
use super::lienzo::Lienzo;
use super::piezas::{color_de, Paleta};

/// Dibuja una diapositiva a partir del resumen.
type Pinta = fn(&Resumen<'_>, &Lienzo, &mut Window) -> AnyElement;

/// Identificadores y nombres de las diapositivas de cada tipo, en orden.
pub fn nombres(tipo: Tipo) -> &'static [(&'static str, &'static str)] {
    match tipo {
        Tipo::Libros => &[
            ("inicio", "Portada"),
            ("terminados", "Libros terminados"),
            ("adivina", "¿A que no lo adivinas?"),
            ("paginas", "Páginas"),
            ("kindle", "Tiempo en el Kindle"),
            ("calendario", "Calendario y racha"),
            ("dia-record", "Tu día más lector"),
            ("reloj", "Cuándo lees"),
            ("meses", "Mes a mes"),
            ("top", "Los que más tiempo te llevaron"),
            ("autor", "Autor del año"),
            ("sagas", "Sagas"),
            ("generos", "Géneros"),
            ("epocas", "Viaje en el tiempo"),
            ("curiosidades", "Datos curiosos"),
            ("notas", "Tus notas"),
            ("propositos", "Propósitos"),
            ("cita", "Cita del año"),
            ("libro-del-ano", "Libro del año"),
            ("comparativa", "Frente al año anterior"),
            ("perfil", "Perfil lector"),
            ("lo-que-viene", "Lo que viene"),
            ("resumen", "Resumen final"),
        ],
        Tipo::Pantalla => &[
            ("inicio", "Portada"),
            ("terminados", "Títulos vistos"),
            ("pantalla", "Horas frente a la pantalla"),
            ("adivina", "¿A que no lo adivinas?"),
            ("extremos", "La más larga y la más corta"),
            ("maraton", "Tu maratón"),
            ("semana", "Tu día de sofá"),
            ("meses", "Mes a mes"),
            ("creador", "Detrás de la cámara"),
            ("paises", "Vuelta al mundo"),
            ("sagas", "Sagas"),
            ("generos", "Géneros"),
            ("estrenos", "Estrenos del año"),
            ("epocas", "Viaje en el tiempo"),
            ("curiosidades", "Datos curiosos"),
            ("notas", "Tus notas"),
            ("propositos", "Propósitos"),
            ("destacado", "Lo mejor del año"),
            ("comparativa", "Frente al año anterior"),
            ("perfil", "Perfil"),
            ("lo-que-viene", "Lo que viene"),
            ("resumen", "Resumen final"),
        ],
        Tipo::Juegos => &[
            ("inicio", "Portada"),
            ("terminados", "Juegos completados"),
            ("logros", "Logros del año"),
            ("calendario", "Calendario de logros"),
            ("dia-record", "Tu día de vicio"),
            ("reloj", "Cuándo juegas"),
            ("raro", "Tu logro más raro"),
            ("adivina", "¿A que no lo adivinas?"),
            ("top-logros", "Los que más logros te dieron"),
            ("cien", "Al 100 %"),
            ("horas", "Horas en Steam"),
            ("meses", "Mes a mes"),
            ("creador", "El estudio de tu año"),
            ("sagas", "Sagas"),
            ("generos", "Géneros"),
            ("epocas", "Viaje en el tiempo"),
            ("curiosidades", "Datos curiosos"),
            ("notas", "Tus notas"),
            ("propositos", "Propósitos"),
            ("destacado", "Juego del año"),
            ("comparativa", "Frente al año anterior"),
            ("perfil", "Perfil"),
            ("lo-que-viene", "Lo que viene"),
            ("resumen", "Resumen final"),
        ],
        Tipo::General => &[
            ("inicio", "Portada"),
            ("terminados", "Obras terminadas"),
            ("adivina", "¿A que no lo adivinas?"),
            ("reparto", "Libros, pantalla y mando"),
            ("horas", "Horas de historias"),
            ("mejores", "Lo mejor de cada tipo"),
            ("meses", "Mes a mes"),
            ("dias", "Tus días clave"),
            ("universo", "Tu universo del año"),
            ("generos", "Géneros"),
            ("creador", "El nombre de tu año"),
            ("sagas", "Sagas"),
            ("epocas", "Viaje en el tiempo"),
            ("curiosidades", "Datos curiosos"),
            ("notas", "Tus notas"),
            ("propositos", "Propósitos"),
            ("destacado", "Lo mejor del año"),
            ("comparativa", "Frente al año anterior"),
            ("perfil", "Perfil"),
            ("lo-que-viene", "Lo que viene"),
            ("resumen", "Resumen final"),
        ],
    }
}

/// Todas las diapositivas del Wrapped calculado.
pub fn diapositivas_de(calc: &Rc<Calculado>) -> Vec<Diapositiva> {
    let mut d = Lista::new(calc);
    let r = calc.resumen();
    if !r.hay_datos() {
        d.anadir("inicio", Paleta::NOCHE, d.con(comun::sin_datos), 1.0);
        return d.lista;
    }
    match r.tipo() {
        Tipo::Libros => libros::lista(&mut d, r),
        _ => {
            for id in ["inicio", "terminados", "adivina", "meses", "creador", "sagas", "generos", "epocas", "curiosidades", "notas", "propositos", "destacado", "comparativa", "perfil", "lo-que-viene", "resumen"] {
                d.comunes(id);
            }
        }
    }
    d.lista
}

/// Portadas e iconos que conviene tener a mano (para sus colores).
pub fn portadas_de(r: &Resumen<'_>) -> Vec<String> {
    let c = r.comun();
    let mut fuentes: Vec<Option<&str>> = Vec::new();
    fuentes.extend(c.terminados.iter().chain(r.destacables().iter()).chain(c.en_curso.iter()).map(|o| o.portada.as_deref()));
    for s in &c.sagas {
        fuentes.push(s.en_curso.and_then(|o| o.portada.as_deref()));
        fuentes.push(s.siguiente.as_ref().and_then(|s| s.portada.as_deref()));
    }
    fuentes.extend(c.lista_propositos.iter().map(|p| p.portada.as_deref()));
    fuentes.push(c.portada.and_then(|o| o.portada.as_deref()));
    if let Resumen::Juegos(j) = r {
        fuentes.push(j.logro_mas_raro.as_ref().and_then(|l| l.icono.as_deref()));
        fuentes.extend(j.logros.iter().take(40).map(|l| l.icono.as_deref()));
    }
    let mut salida: Vec<String> = fuentes.into_iter().flatten().map(str::to_owned).collect();
    if let Resumen::General(g) = r {
        for otro in [Resumen::Libros(g.libros.clone()), Resumen::Pantalla(g.pantalla.clone()), Resumen::Juegos(g.juegos.clone())] {
            salida.extend(portadas_de(&otro));
        }
    }
    let mut vistas = std::collections::HashSet::new();
    salida.retain(|f| vistas.insert(f.clone()));
    salida
}

/// Ayuda para montar la lista con sus paletas (`_Lista`).
pub(super) struct Lista<'c> {
    calc: &'c Rc<Calculado>,
    nombres: &'static [(&'static str, &'static str)],
    pub lista: Vec<Diapositiva>,
    fija: Option<Paleta>,
    ciclo: usize,
    por_portadas: bool,
}

impl<'c> Lista<'c> {
    fn new(calc: &'c Rc<Calculado>) -> Self {
        let r = calc.resumen();
        let nombre = r.comun().ajustes.paleta.as_deref().map(|p| p.trim().to_lowercase()).unwrap_or_default();
        let fija = Paleta::por_nombre(&nombre);
        let ciclo = fija.and_then(|f| Paleta::CICLO.iter().position(|p| *p == f)).unwrap_or(0);
        Lista { calc, nombres: nombres(r.tipo()), lista: Vec::new(), fija, ciclo, por_portadas: fija.is_none() && nombre != "ciclo" }
    }

    /// Paleta de la siguiente diapositiva: la de su portada o la del ciclo.
    pub fn paleta(&mut self, destacado: Option<Obra<'_>>) -> Paleta {
        self.paleta_de(destacado.and_then(|o| o.portada.as_deref()))
    }

    pub fn paleta_de(&mut self, fuente: Option<&str>) -> Paleta {
        let c = self.ciclo;
        self.ciclo += 1;
        if self.por_portadas {
            if let Some(color) = color_de(fuente) {
                return Paleta::desde(color);
            }
        }
        Paleta::CICLO[c % Paleta::CICLO.len()]
    }

    /// Envuelve una función de dibujo con el resumen compartido.
    pub fn con(&self, pinta: Pinta) -> Construir {
        let calc = self.calc.clone();
        Rc::new(move |l, window, _| pinta(calc.resumen(), l, window))
    }

    pub fn anadir(&mut self, id: &'static str, paleta: Paleta, construir: Construir, duracion: f32) {
        if self.calc.resumen().comun().ajustes.ocultar.iter().any(|o| o == id) {
            return;
        }
        let nombre = self.nombres.iter().find(|(i, _)| *i == id).map_or(id, |(_, n)| n);
        self.lista.push(Diapositiva { id, nombre, paleta, duracion, construir });
    }

    /// Una diapositiva común con datos suficientes, con el identificador
    /// propio del tipo cuando lo tiene (p. ej. «autor» en libros).
    pub fn comunes(&mut self, id: &'static str) {
        let calc: &'c Rc<Calculado> = self.calc;
        let r = calc.resumen();
        let propio = match (r.tipo(), id) {
            (Tipo::Libros, "creador") => "autor",
            (Tipo::Libros, "destacado") => "libro-del-ano",
            _ => id,
        };
        match id {
            "adivina" => {
                if extras::pregunta(r).is_some() {
                    let (calc, elegida) = (calc.clone(), Rc::new(Cell::new(None)));
                    let construir: Construir = Rc::new(move |l, window, _| extras::adivina(calc.resumen(), l, window, &elegida));
                    self.anadir("adivina", Paleta::ORQUIDEA, construir, 1.3);
                }
                return;
            }
            "comparativa" => {
                if extras::hay_comparativa(calc.anterior()) {
                    let calc = calc.clone();
                    let construir: Construir = Rc::new(move |l, window, _| extras::comparativa(calc.resumen(), calc.anterior(), l, window));
                    self.anadir("comparativa", Paleta::OCEANO, construir, 1.15);
                }
                return;
            }
            _ => {}
        }
        if let Some((paleta, pinta, duracion)) = comun::elegir(self, r, id) {
            self.anadir(propio, paleta, self.con(pinta), duracion);
        }
    }
}

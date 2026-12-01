//! Estructura común de las diapositivas (`wrapped_comun.dart`, primera
//! parte): marco, marca de agua, etiqueta, titular, cifra y portadas.
//! Las diapositivas dibujan directamente desde el resumen compartido.

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, Div, Window};
use todo_aplicacion::wrapped::obras::Obra;
use todo_aplicacion::wrapped::textos::{Icono as IconoTexto, Rotulos};
use todo_aplicacion::wrapped::Resumen;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::texto::Texto;

use crate::wrapped::lienzo::{blanco, color, Lienzo, Mov};
use crate::wrapped::piezas::portada;

/// Datos de la cabecera y la marca de agua, comunes a todas.
#[derive(Clone, Copy, Debug)]
pub struct Marca {
    pub anio: i32,
    pub rotulos: &'static Rotulos,
    pub icono: IconoTexto,
}

impl Marca {
    pub fn de(r: &Resumen<'_>) -> Marca {
        Marca { anio: r.comun().anio, rotulos: r.rotulos(), icono: r.icono() }
    }
}

pub fn icono(i: IconoTexto) -> char {
    match i {
        IconoTexto::Libros => i::AUTO_STORIES_ROUNDED,
        IconoTexto::Pelicula => i::MOVIE_ROUNDED,
        IconoTexto::Mando => i::SPORTS_ESPORTS_ROUNDED,
        IconoTexto::Biblioteca => i::COLLECTIONS_BOOKMARK_ROUNDED,
        IconoTexto::Capas => i::LAYERS_ROUNDED,
        IconoTexto::Rayo => i::BOLT_ROUNDED,
        IconoTexto::Anadir => i::LIBRARY_ADD_ROUNDED,
        IconoTexto::Cita => i::FORMAT_QUOTE_ROUNDED,
        IconoTexto::Marcador => i::BOOKMARK_ROUNDED,
        IconoTexto::Fuego => i::LOCAL_FIRE_DEPARTMENT_ROUNDED,
        IconoTexto::Estreno => i::NEW_RELEASES_ROUNDED,
        IconoTexto::Cine => i::THEATERS_ROUNDED,
        IconoTexto::Repetir => i::REPLAY_ROUNDED,
        IconoTexto::Trofeo => i::EMOJI_EVENTS_ROUNDED,
        IconoTexto::Medalla => i::WORKSPACE_PREMIUM_ROUNDED,
        IconoTexto::Calendario => i::EVENT_AVAILABLE_ROUNDED,
        IconoTexto::Mundo => i::PUBLIC_ROUNDED,
        IconoTexto::Amanecer => i::WB_TWILIGHT_ROUNDED,
        IconoTexto::Sol => i::WB_SUNNY_ROUNDED,
        IconoTexto::Atardecer => i::NIGHTS_STAY_ROUNDED,
        IconoTexto::Luna => i::DARK_MODE_ROUNDED,
    }
}

/// `_Marco`: relleno 28/44/28/22, columna y la marca de agua al pie.
pub fn marco(l: &Lienzo, m: Marca, hijos: Vec<gpui_kit::AnyElement>, con_marca: bool) -> Div {
    div()
        .size_full()
        .pt(l.px(44.0))
        .px(l.px(28.0))
        .pb(l.px(22.0))
        .flex()
        .flex_col()
        .children(hijos)
        .when(con_marca, |d| d.child(l.alto(10.0)).child(marca_agua(l, m)))
}

/// `_MarcaAgua`: «TODO · WRAPPED 2026» y la sección.
pub fn marca_agua(l: &Lienzo, m: Marca) -> Div {
    let chapa = div()
        .size(l.px(14.0))
        .flex_none()
        .rounded(l.px(4.0))
        .bg(linear_gradient(90.0, linear_color_stop(color(0xFFFF_FFFF), 0.0), linear_color_stop(color(0x88FF_FFFF), 1.0)))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(icono(m.icono), color(0xDE00_0000)).tam(10.0 * l.k));
    div()
        .w_full()
        .flex()
        .items_center()
        .child(chapa)
        .child(l.ancho(7.0))
        .child(div().flex_1().min_w_0().child(l.etiqueta(&format!("Todo · Wrapped {}", m.anio), blanco(0.54)).tam(8.5 * l.k).una_linea()))
        // La sección va tal cual («Libros»), sin pasar a mayúsculas.
        .child(l.texto(m.rotulos.seccion, 8.5).peso(800).espaciado(2.6 * l.k).color(blanco(0.38)).una_linea())
}

/// Ancho útil dentro del marco (360 − 2 × 28).
pub const ANCHO_UTIL: f32 = 304.0;
/// Alto útil dentro del marco con la marca de agua (640 − 44 − 22 − 24).
pub const ALTO_UTIL: f32 = 550.0;
/// Alto de una etiqueta (11 × 1,3).
pub const ALTO_ETIQUETA: f32 = 14.3;

/// Alto lógico que ocupa un texto a todo el ancho útil (o en `ancho`).
pub fn alto_de(l: &Lienzo, texto: &Texto, ancho: Option<f32>, window: &mut Window) -> f32 {
    texto.medida(ancho.unwrap_or(ANCHO_UTIL) * l.k, window).0 / l.k
}

/// `_etiqueta`: mayúsculas espaciadas que aparecen.
pub fn etiqueta(l: &Lienzo, desde: f32, texto: &str) -> Div {
    etiqueta_de(l, desde, texto, blanco(0.7))
}

pub fn etiqueta_de(l: &Lienzo, desde: f32, texto: &str, c: gpui_kit::Rgba) -> Div {
    l.aparece(desde, l.etiqueta(texto, c))
}

/// `_titular`: titular revelado palabra a palabra.
pub fn titular(l: &Lienzo, desde: f32, texto: &str, tam: f32) -> Div {
    l.revelado(texto, desde, 0.025, |p| l.titular(p, tam).alto(1.0))
}

/// Texto que encoge para caber en `ancho` (`FittedBox.scaleDown`).
pub fn encoger(texto: Texto, ancho_max: f32, tam: f32, window: &mut Window) -> Texto {
    let ancho = texto.clone().una_linea().ancho(None, window);
    if ancho <= ancho_max || ancho <= 0.0 {
        return texto.una_linea();
    }
    let f = ancho_max / ancho;
    texto.tam(tam * f).una_linea()
}

/// `_cifra`: número grande que cuenta hacia arriba y encoge si no cabe.
pub fn cifra(l: &Lienzo, desde: f32, (valor, tam, ancho_max): (f64, f32, f32), formato: impl Fn(f64) -> String, window: &mut Window) -> Div {
    let v = l.tramo_con(desde, desde + 0.3, crate::wrapped::lienzo::Curva::SalidaExpo);
    let texto = l.titular(formato(valor * f64::from(v)), tam).alto(0.9).espaciado(-tam * 0.045 * l.k);
    let final_ = l.titular(formato(valor), tam).alto(0.9).espaciado(-tam * 0.045 * l.k);
    let ancho = final_.una_linea().ancho(None, window);
    let texto = if ancho > ancho_max * l.k && ancho > 0.0 { texto.tam(tam * l.k * ancho_max * l.k / ancho) } else { texto };
    div().opacity(l.tramo(desde, desde + 0.05)).child(texto.una_linea())
}

/// Entero redondeado con puntos de miles.
pub fn entero(v: f64) -> String {
    todo_aplicacion::wrapped::textos::miles(v.round() as i64)
}

/// `_libroTitulo`: título en Fraunces recta de peso 600.
pub fn titulo_obra(l: &Lienzo, titulo: &str, tam: f32, lineas: usize) -> Texto {
    l.serif_recta(titulo.to_owned(), tam).max_lineas(lineas)
}

/// `_portada`: portada de proporción 2:3.
pub fn portada_obra(l: &Lienzo, o: Obra<'_>, ancho: f32, radio: f32) -> Div {
    portada(l, o.portada.as_deref(), &o.titulo, (ancho, ancho * 1.5), radio)
}

/// Movimiento corto para piezas pequeñas.
pub const MOV_CORTO: Mov = Mov { duracion: 0.16, dy: 14.0, dx: 0.0 };

/// `_deriva`: leve vaivén continuo.
pub fn deriva(t: f32, fase: f32) -> f32 {
    (t * std::f32::consts::PI * 1.4 + fase).sin()
}

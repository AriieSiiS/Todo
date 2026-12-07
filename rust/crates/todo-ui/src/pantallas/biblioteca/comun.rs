//! Piezas comunes de Biblioteca: icono y color de cada tipo, portada y
//! miniatura (`_libraryIcon`, `_libraryColor`, `_LibraryCoverImage`).

use std::path::PathBuf;
use todo_ui_kit::imagen::nitida;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Corners, Div, MouseButton, MouseDownEvent, ObjectFit, Pixels, Rgba};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::tema::{argb, con_alfa};

use super::PantallaBiblioteca;

pub fn icono(tipo: TipoBiblioteca) -> char {
    match tipo {
        TipoBiblioteca::Juego => i::SPORTS_ESPORTS_ROUNDED,
        TipoBiblioteca::Libro => i::MENU_BOOK_ROUNDED,
        TipoBiblioteca::PeliSerie => i::MOVIE_CREATION_OUTLINED,
    }
}

pub fn color(tipo: TipoBiblioteca) -> Rgba {
    argb(match tipo {
        TipoBiblioteca::Juego => 0xFF70_835D,
        TipoBiblioteca::Libro => 0xFF8F_74D3,
        TipoBiblioteca::PeliSerie => 0xFFF1_A340,
    })
}

pub fn icono_estado(estado: EstadoBiblioteca) -> char {
    match estado {
        EstadoBiblioteca::Pendiente => i::BOOKMARK_BORDER_ROUNDED,
        EstadoBiblioteca::EnCurso => i::PLAY_CIRCLE_OUTLINE_ROUNDED,
        EstadoBiblioteca::Completado => i::CHECK_CIRCLE_OUTLINE_ROUNDED,
    }
}

/// Borde de la portada según el estado (`_libraryCoverBorderColor`).
pub fn color_borde(espacio: &todo_aplicacion::Espacio, estado: EstadoBiblioteca) -> Rgba {
    argb(espacio.color_marco_biblioteca(estado))
}

/// Ruta local de la portada (las de la app son rutas absolutas de Windows).
fn ruta(portada: Option<&str>) -> Option<PathBuf> {
    let valor = portada?.trim();
    let ruta = if valor.starts_with("assets/") { todo_almacen::rutas::recurso(valor) } else { PathBuf::from(valor) };
    (!valor.is_empty()).then_some(ruta).filter(|r| r.is_file())
}

/// Portada a todo el hueco (`BoxFit.cover`) o el icono del tipo si falta,
/// con las esquinas del hueco que la recorta (`ClipRRect`).
pub fn portada(e: &ElementoBiblioteca, tam_icono: f32, radio: f32) -> AnyElement {
    portada_de(e.portada.as_deref(), e.tipo, tam_icono, radio)
}

/// Portada de una ruta cualquiera (el editor, antes de guardar).
pub fn portada_de(fuente: Option<&str>, tipo: TipoBiblioteca, tam_icono: f32, radio: f32) -> AnyElement {
    portada_esquinas(fuente, tipo, tam_icono, Corners::all(px(radio)))
}

/// Como `portada_de`, con un radio para cada esquina (los mosaicos).
pub fn portada_esquinas(fuente: Option<&str>, tipo: TipoBiblioteca, tam_icono: f32, esquinas: Corners<Pixels>) -> AnyElement {
    let reserva = move |tipo| div().size_full().flex().items_center().justify_center().child(Icono::new(icono(tipo), color(tipo)).tam(tam_icono));
    match ruta(fuente) {
        Some(r) => nitida(r).object_fit(ObjectFit::Cover).esquinas(esquinas).with_fallback(move || reserva(tipo).into_any_element()).into_any_element(),
        None => reserva(tipo).into_any_element(),
    }
}

/// Miniatura cuadrada (`_LibraryThumbnail`): 34 con radio 10 o 52 con 12.
pub fn miniatura(e: &ElementoBiblioteca, pequena: bool) -> impl IntoElement {
    let (lado, radio, icono) = if pequena { (34.0, 10.0, 18.0) } else { (52.0, 12.0, 24.0) };
    div().size(px(lado)).flex_none().rounded(px(radio)).overflow_hidden().bg(con_alfa(color(e.tipo), 0.14)).child(portada(e, icono, radio))
}

/// Chapa compacta de colección (`_LibraryCollectionChip`): sobre una portada,
/// fondo blanco; en las listas, el color del tipo al 13 %.
///
/// Si la saga o el universo tiene colección, el clic la abre.
pub fn chapa_coleccion(texto: &str, tipo: TipoBiblioteca, sobre_oscuro: bool, cx: &Context<PantallaBiblioteca>) -> gpui_kit::Stateful<Div> {
    let color = color(tipo);
    let fondo = if sobre_oscuro { con_alfa(argb(0xFFFF_FFFF), 0.92) } else { con_alfa(color, 0.13) };
    let chapa = div()
        .id(gpui_kit::SharedString::from(format!("coleccion-abrir-{texto}")))
        .min_w_0()
        .px(px(8.0))
        .py(px(3.0))
        .rounded_full()
        .bg(fondo)
        .child(todo_ui_kit::texto::Texto::new(texto.to_owned(), color).tam(10.5).peso(700).una_linea());
    if super::colecciones::catalogo().por_nombre(texto).is_none() {
        return chapa;
    }
    let nombre = texto.to_owned();
    chapa.cursor_pointer().on_click(cx.listener(move |p, _, _, cx| {
        cx.stop_propagation();
        p.abrir_coleccion_de(&nombre, cx);
    }))
}

pub fn titulo_obra(e: &ElementoBiblioteca) -> &str {
    if todo_aplicacion::biblioteca::colecciones::es_tomo(e) {
        return todo_aplicacion::biblioteca::progreso::titulo_tomo(e);
    }
    todo_aplicacion::biblioteca::temporadas::titulo(e)
}

/// Número de temporada o tomo junto al título.
pub fn chapa_entrega(e: &ElementoBiblioteca, oscura: bool, cx: &Context<PantallaBiblioteca>) -> Option<gpui_kit::Stateful<Div>> {
    let numero = e.temporada.or_else(|| e.numero_saga.filter(|_| todo_aplicacion::biblioteca::colecciones::es_tomo(e)));
    numero.map(|n| chapa_coleccion(&format!("#{n}"), e.tipo, oscura, cx).flex_none())
}

/// Clic derecho sobre una obra: abre su menú junto al ratón.
pub fn con_menu<E: InteractiveElement>(elemento: E, id: &str, cx: &Context<PantallaBiblioteca>) -> E {
    let id = id.to_owned();
    elemento.on_mouse_down(
        MouseButton::Right,
        cx.listener(move |p, ev: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            p.abrir_menu_obra(&id, ev.position, cx);
        }),
    )
}

/// `_detailIcon`: el primer grupo con una palabra que esté en la etiqueta.
const ICONOS: [(&[&str], char); 18] = [
    (&["Título"], i::TITLE_ROUNDED),
    (&["Estado"], i::CHECK_CIRCLE_OUTLINE_ROUNDED),
    (&["Valoración"], i::STAR_OUTLINE_ROUNDED),
    (&["Autor"], i::PERSON_OUTLINE_ROUNDED),
    (&["Fecha"], i::CALENDAR_TODAY_OUTLINED),
    (&["Año"], i::EVENT_OUTLINED),
    (&["Formato"], i::MENU_BOOK_OUTLINED),
    (&["Saga", "colección"], i::COLLECTIONS_BOOKMARK_OUTLINED),
    (&["Número"], i::TAG_ROUNDED),
    (&["Mostrar"], i::VISIBILITY_OUTLINED),
    (&["Género"], i::LOCAL_OFFER_OUTLINED),
    (&["Páginas"], i::ARTICLE_OUTLINED),
    (&["Plataforma"], i::SPORTS_ESPORTS_OUTLINED),
    (&["Desarrollador"], i::CODE_OUTLINED),
    (&["Director", "creador"], i::MOVIE_FILTER_OUTLINED),
    (&["Duración", "Horas"], i::SCHEDULE_OUTLINED),
    (&["País"], i::PUBLIC_OUTLINED),
    (&["Notas"], i::NOTES_OUTLINED),
];

pub fn icono_campo(etiqueta: &str) -> char {
    ICONOS.iter().find(|(claves, _)| claves.iter().any(|c| etiqueta.contains(c))).map_or(i::INFO_OUTLINE_ROUNDED, |(_, icono)| *icono)
}

/// `Expanded(flex: n)`.
pub fn flexible(factor: f32) -> Div {
    let mut d = div().flex_basis(gpui_kit::relative(0.0)).min_w_0();
    d.style().flex_grow = Some(factor);
    d
}

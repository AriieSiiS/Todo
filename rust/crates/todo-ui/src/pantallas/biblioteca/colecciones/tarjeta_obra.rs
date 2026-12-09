//! Portada de una obra dentro de la saga (`_ColeccionObraTarjeta`): con el
//! ratón, el título, la fecha y los botones de quitar y añadir; al
//! seleccionar, la casilla.

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::{div, point, prelude::*, px, AnyElement, BoxShadow, Context, Div, MouseButton, MouseDownEvent, Rgba, SharedString, Stateful};
use todo_aplicacion::biblioteca::colecciones::{es_tomo, estado_obra, obra_en_biblioteca};
use todo_aplicacion::biblioteca::{progreso, textos};
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::{argb, con_alfa, hsla};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{globo, iconos as i};

use super::super::{chapas, comun, portadas, PantallaBiblioteca};
use super::detalle::{Detalle, Vista};
use super::obra::ObraAbierta;

const BLANCO: u32 = 0xFFFF_FFFF;
/// Verde de la selección y del hueco al arrastrar.
pub const VERDE_CLARO: u32 = 0xFF9D_CB7E;
const VERDE_BOTON: u32 = 0xFF60_7A4D;

/// Lo que comparten las portadas de la saga.
pub struct Contexto<'a> {
    pub d: &'a Detalle,
    pub v: &'a Vista<'a>,
    pub e: &'a Espacio,
    /// Las obras que se ven, para pasar de una a otra en su ficha.
    pub lista: Rc<Vec<ElementoBiblioteca>>,
    pub logros: &'a HashMap<String, (usize, usize)>,
    /// Portada bajo el ratón y la última que lo dejó.
    pub sobre: &'a (Option<String>, Option<String>),
}

impl Contexto<'_> {
    pub fn sobre_de(&self, id: &str) -> Option<bool> {
        let clave = format!("c-{id}");
        if self.sobre.0.as_deref() == Some(clave.as_str()) {
            Some(true)
        } else if self.sobre.1.as_deref() == Some(clave.as_str()) {
            Some(false)
        } else {
            None
        }
    }
}

fn sombra(alfa: f32, (y, difuminado): (f32, f32)) -> BoxShadow {
    BoxShadow {
        color: hsla(con_alfa(argb(0xFF00_0000), alfa)),
        offset: point(px(0.0), px(y)),
        blur_radius: px(difuminado),
        spread_radius: px(0.0),
        inset: false,
    }
}

/// `_ColeccionBotonCubierta`: botón redondo relleno de 40.
fn boton_cubierta(id: String, aviso: &'static str, icono: char, color: u32) -> Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .size(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(argb(color))
        .cursor_pointer()
        .tooltip(globo::de(aviso))
        .child(Icono::new(icono, argb(BLANCO)).tam(20.0))
}

/// Título y fecha, que aparecen con el ratón.
fn rotulo(obra: &ElementoBiblioteca, fecha: Option<String>, con_franja: bool, cx: &Context<PantallaBiblioteca>) -> Div {
    let fecha = fecha.map(|f| {
        div().pt(px(5.0)).opacity(0.0).group_hover("portada", |s| s.opacity(1.0)).child(Texto::new(f, con_alfa(argb(BLANCO), 0.70)).tam(12.0).peso(600))
    });
    div()
        .absolute()
        .left(px(12.0))
        .right(px(12.0))
        .bottom(px(if con_franja { 78.0 } else { 14.0 }))
        .flex()
        .flex_col()
        .items_center()
        .opacity(0.0)
        .group_hover("portada", |s| s.opacity(1.0))
        .child(
            div()
                .w_full()
                .flex()
                .justify_center()
                .items_center()
                .gap(px(5.0))
                .child(div().min_w_0().child(Texto::new(comun::titulo_obra(obra).to_owned(), argb(BLANCO)).tam(13.0).peso(800).max_lineas(2)))
                .children(comun::chapa_entrega(obra, true, cx)),
        )
        .children(fecha)
}

/// Fecha de la portada: la de completado o, si está en la Biblioteca, el año.
fn fecha(obra: &ElementoBiblioteca, estado: Option<EstadoBiblioteca>, ficha: Option<&ElementoBiblioteca>) -> Option<String> {
    if estado == Some(EstadoBiblioteca::Completado) {
        if let Some(f) = ficha.and_then(|f| f.completado.as_ref()) {
            return Some(textos::fecha(f));
        }
    }
    (estado.is_some() && !es_tomo(obra)).then(|| obra.ficha.anio_salida.map(|a| a.to_string())).flatten()
}

pub fn tarjeta(x: &Contexto, obra: &ElementoBiblioteca, (ancho, alto): (f32, f32), cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let estado = estado_obra(x.e, obra);
    let tomo = es_tomo(obra);
    let ficha = (!tomo).then(|| obra_en_biblioteca(x.e, obra)).flatten();
    let franja = ficha.and_then(|f| progreso::franja(f, x.logros.get(&f.id).copied()));
    let seleccionando = x.d.seleccionando && !x.v.ver_quitadas;
    let seleccionada = x.d.seleccion.contains(&obra.id);
    let borde: Option<Rgba> = if seleccionada { Some(argb(VERDE_CLARO)) } else { estado.map(|s| comun::color_borde(x.e, s)) };
    let avance = comun::color_borde(x.e, EstadoBiblioteca::EnCurso);
    let mut tarjeta = div()
        .id(SharedString::from(format!("coleccion-obra-{}", obra.id)))
        .group("portada")
        .relative()
        .flex_none()
        .w(px(ancho))
        .h(px(alto))
        .rounded(px(7.0))
        .bg(argb(0xFF18_202A))
        .cursor_pointer()
        .shadow(vec![sombra(0.18, (8.0, 16.0))])
        .hover(|s| s.shadow(vec![sombra(0.26, (11.0, 22.0))]))
        .child(div().absolute().inset_0().rounded(px(7.0)).overflow_hidden().child(comun::portada_de(obra.portada.as_deref(), obra.tipo, 44.0, 7.0)))
        .child(portadas::velo())
        .child(rotulo(obra, fecha(obra, estado, ficha), franja.is_some(), cx))
        .children(franja.map(|f| portadas::barra_progreso(f, avance)));
    if let Some(color) = borde {
        tarjeta = tarjeta.child(div().absolute().inset_0().rounded(px(7.0)).border(px(4.0)).border_color(color));
    }
    // Debajo de las esquinas: el botón de añadir la tapa al pasar el ratón.
    let temporada = obra.temporada.map(|n| div().absolute().top(px(8.0)).right(px(8.0)).child(chapas::chapa_temporada(n)));
    tarjeta = tarjeta.children(temporada).children(esquinas(x, obra, (estado, seleccionando, seleccionada), cx));
    acciones(x, obra, tarjeta, seleccionando, cx)
}

/// Casilla de selección o, con el ratón, quitar (izquierda) y añadir
/// (derecha).
fn esquinas(
    x: &Contexto,
    obra: &ElementoBiblioteca,
    (estado, seleccionando, seleccionada): (Option<EstadoBiblioteca>, bool, bool),
    cx: &Context<PantallaBiblioteca>,
) -> Vec<AnyElement> {
    let mut lista = Vec::new();
    if seleccionando {
        let fondo = if seleccionada { argb(VERDE_BOTON) } else { argb(0xB320_2732) };
        let casilla = div()
            .absolute()
            .top(px(8.0))
            .left(px(8.0))
            .size(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(fondo)
            .border_2()
            .border_color(argb(BLANCO))
            .children(seleccionada.then(|| Icono::new(i::CHECK_ROUNDED, argb(BLANCO)).tam(18.0)));
        lista.push(casilla.into_any_element());
        return lista;
    }
    let quitada = x.v.ver_quitadas;
    let (aviso, icono) = if quitada { ("Recuperar en la colección", i::UNDO_ROUNDED) } else { ("Quitar de la colección", i::CLOSE_ROUNDED) };
    let alternar = obra.clone();
    let quitar = boton_cubierta(format!("coleccion-quitar-{}", obra.id), aviso, icono, 0xE63B_4654).on_click(cx.listener(move |p, _, _, cx| {
        cx.stop_propagation();
        p.alternar_obra(&alternar, cx);
    }));
    lista.push(div().absolute().top(px(6.0)).left(px(6.0)).opacity(0.0).group_hover("portada", |s| s.opacity(1.0)).child(quitar).into_any_element());
    if estado.is_none() && !quitada {
        let tomo = es_tomo(obra);
        let (aviso, icono) = if tomo { ("Marcar como leído", i::CHECK_ROUNDED) } else { ("Añadir a Biblioteca", i::ADD_ROUNDED) };
        let nuevo = if tomo { EstadoBiblioteca::Completado } else { EstadoBiblioteca::Pendiente };
        let anadir = obra.clone();
        let boton = boton_cubierta(format!("coleccion-anadir-{}", obra.id), aviso, icono, VERDE_BOTON).on_click(cx.listener(move |p, _, window, cx| {
            cx.stop_propagation();
            p.estado_obra_coleccion(&anadir, (nuevo, true), window, cx);
        }));
        lista.push(div().absolute().top(px(6.0)).right(px(6.0)).opacity(0.0).group_hover("portada", |s| s.opacity(1.0)).child(boton).into_any_element());
    }
    lista
}

/// Clic: marca la selección o abre la ficha; clic derecho: el menú.
fn acciones(x: &Contexto, obra: &ElementoBiblioteca, tarjeta: Stateful<Div>, seleccionando: bool, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let (id, lista, quitada) = (obra.id.clone(), x.lista.clone(), x.v.ver_quitadas);
    let clic = cx.listener(move |p, evento, window, cx| {
        if super::arrastre::fue_arrastre(evento) {
            return;
        }
        if seleccionando {
            let id = id.clone();
            p.con_detalle(cx, |d| {
                if !d.seleccion.remove(&id) {
                    d.seleccion.insert(id);
                }
            });
        } else {
            let indice = lista.iter().position(|o| o.id == id).unwrap_or(0);
            p.abrir_obra_coleccion(ObraAbierta::new(lista.clone(), indice, quitada), window, cx);
        }
    });
    let menu = obra.clone();
    let clave = format!("c-{}", obra.id);
    tarjeta
        .on_hover(cx.listener({
            let clave = clave.clone();
            move |p, entra: &bool, _, cx| p.poner_sobre(&clave, *entra, cx)
        }))
        .on_click(clic)
        .on_mouse_down(MouseButton::Right, cx.listener(move |p, ev: &MouseDownEvent, _, cx| p.menu_obra_coleccion(&menu, ev.position, cx)))
}

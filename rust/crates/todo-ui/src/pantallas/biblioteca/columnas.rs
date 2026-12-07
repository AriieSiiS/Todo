//! Vista por columnas de «Todas» (`_LibraryTypeCard`): una tarjeta por tipo
//! con su lista (`_LibraryItemRow`) y «Ver los N…» al pie.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, MouseButton, SharedString};
use todo_aplicacion::biblioteca::progreso::{self, Chapas};
use todo_aplicacion::biblioteca::textos;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{TipoBiblioteca, TipoMedio};
use todo_ui_kit::chip::insignia;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::{comun, PantallaBiblioteca};

pub fn columnas(p: &PantallaBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let f = p.filtros(cx);
    let espacio = &p.datos.read(cx).espacio;
    let visibles = espacio.biblioteca_visible(&f, &|id| p.porcentaje_logros(id));
    let mut fila = div().size_full().flex();
    for (n, tipo) in TipoBiblioteca::TODOS.iter().copied().enumerate() {
        if n > 0 {
            fila = fila.child(div().w(px(14.0)).flex_none());
        }
        let lista: Vec<&ElementoBiblioteca> = visibles.iter().copied().filter(|e| e.tipo == tipo).collect();
        let ids: Rc<[String]> = lista.iter().map(|e| e.id.clone()).collect();
        let filas: Vec<AnyElement> =
            lista.iter().map(|e| fila_elemento(e, (progreso::chapas(e, &espacio.estado.biblioteca), ids.clone()), tema, cx).into_any_element()).collect();
        fila = fila.child(tarjeta_tipo(tipo, filas, f.estado, tema, cx));
    }
    fila.into_any_element()
}

type Estado = Option<todo_dominio::enumerados::EstadoBiblioteca>;

/// Cabecera con el icono, el nombre y la cuenta; la lista; y el pie.
fn tarjeta_tipo(tipo: TipoBiblioteca, filas: Vec<AnyElement>, estado: Estado, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let cuenta = filas.len();
    let cuerpo = if filas.is_empty() {
        div().p(px(18.0)).child(Texto::cuerpo(textos::vacio(estado), tema.texto_suave).centrado())
    } else {
        let mut lista = div().flex().flex_col();
        for (n, fila) in filas.into_iter().enumerate() {
            if n > 0 {
                lista = lista.child(divisor(tema));
            }
            lista = lista.child(fila);
        }
        lista
    };
    let id = SharedString::from(format!("columna-{}", tipo.texto()));
    superficie(tema)
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(cabecera(tipo, cuenta, estado, tema))
        .child(divisor(tema))
        .child(div().id(id).flex_1().min_h_0().overflow_y_scroll().child(cuerpo))
        .child(pie(tipo, (cuenta, estado), tema, cx))
}

fn cabecera(tipo: TipoBiblioteca, cuenta: usize, estado: Estado, tema: &Tema) -> Div {
    let color = comun::color(tipo);
    let cuadro = div()
        .size(px(42.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(14.0))
        .bg(con_alfa(color, 0.14))
        .child(Icono::new(comun::icono(tipo), color).tam(24.0));
    div()
        .pl(px(18.0))
        .pr(px(18.0))
        .pt(px(16.0))
        .pb(px(12.0))
        .flex()
        .items_center()
        .child(cuadro)
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(textos::tipo_plural(tipo), tema.texto_fuerte).tam(18.0).peso(700).una_linea()))
        .child(insignia(format!("{cuenta} {}", textos::estado_cuenta(estado, cuenta)), con_alfa(color, 0.12), color, tema))
}

/// «Ver los N…» con la flecha.
fn pie(tipo: TipoBiblioteca, (cuenta, estado): (usize, Estado), tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("ver-todos-{}", tipo.texto())))
        .pl(px(18.0))
        .pr(px(18.0))
        .pt(px(14.0))
        .pb(px(16.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(div().flex_1().child(Texto::cuerpo(textos::ver_todos(tipo, cuenta, estado), tema.texto_suave)))
        .child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.m3_icono).tam(24.0))
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |p, _, _, cx| p.ver_lista_tipo(Some(tipo), cx)))
}

/// Miniatura, título con sus chapas y el estado o la fecha a la derecha.
pub(super) fn fila_elemento(
    e: &ElementoBiblioteca,
    (chapas, ids): (Option<Chapas>, Rc<[String]>),
    tema: &Tema,
    cx: &Context<PantallaBiblioteca>,
) -> impl IntoElement {
    let id = e.id.clone();
    let titulo = comun::titulo_obra(e).to_owned();
    let mut texto = div().flex_1().min_w_0().flex().flex_col().child(
        div()
            .flex()
            .items_center()
            .gap(px(5.0))
            .child(div().min_w_0().child(Texto::cuerpo(titulo, tema.texto_fuerte).peso(600).una_linea()))
            .children(comun::chapa_entrega(e, false, cx)),
    );
    if let Some(fila) = chapas_de_fila(e, chapas.as_ref(), cx) {
        texto = texto.child(div().h(px(6.0))).child(fila);
    }
    let fila = div()
        .id(SharedString::from(format!("fila-{}", e.id)))
        .pl(px(18.0))
        .pr(px(18.0))
        .py(px(12.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(comun::miniatura(e, false))
        .child(div().w(px(12.0)).flex_none())
        .child(texto)
        .child(div().w(px(12.0)).flex_none())
        .child(Texto::new(textos::meta_estado(e), tema.texto_suave).tam(13.0).una_linea());
    comun::con_menu(fila, &e.id, cx).on_click(cx.listener(move |p, _, window, cx| p.abrir_ficha(&id, ids.clone(), window, cx)))
}

/// Saga y entrega, veces vista y temporadas, separadas 5.
fn chapas_de_fila(e: &ElementoBiblioteca, chapas: Option<&Chapas>, cx: &Context<PantallaBiblioteca>) -> Option<Div> {
    let veces = progreso::veces_vista(e);
    let temporadas = e.temporadas.filter(|_| e.tipo == TipoBiblioteca::PeliSerie && e.ficha.medio == Some(TipoMedio::Serie));
    if chapas.is_none() && veces <= 1 && temporadas.is_none() {
        return None;
    }
    let mut fila = div().flex().items_center().gap(px(5.0)).min_w_0();
    if let Some(c) = chapas {
        let entrega = c.entrega.as_deref().map(|n| comun::chapa_coleccion(n, e.tipo, false, cx).flex_none());
        fila = fila.child(div().flex().min_w_0().gap(px(5.0)).child(comun::chapa_coleccion(&c.saga, e.tipo, false, cx)).children(entrega));
    }
    if veces > 1 {
        let verde = argb(0xFF60_7A4D);
        fila = fila.child(
            div().flex_none().px(px(7.0)).py(px(4.0)).rounded_full().bg(argb(0xFFEF_F4E7)).child(Texto::new(format!("x{veces}"), verde).tam(11.0).peso(900)),
        );
    }
    if let Some(t) = temporadas {
        let proxima = e.nueva_temporada.then(|| chapa_temporada(format!("T{} ✓", t + 1)));
        fila = fila.child(chapa_temporada(format!("T{t}"))).children(proxima);
    }
    Some(fila)
}

/// `_LibrarySeriesChip`.
fn chapa_temporada(texto: String) -> Div {
    div().min_w_0().px(px(8.0)).py(px(3.0)).rounded_full().bg(argb(0xFFFF_F0D9)).child(Texto::new(texto, argb(0xFFC7_7721)).tam(10.5).peso(700).una_linea())
}

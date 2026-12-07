//! Vista «Por libro»: a la izquierda los libros con citas (el de la última
//! cita, los abiertos y los terminados por grupos, que se ordenan arrastrando)
//! y a la derecha las citas del elegido.

use std::collections::HashMap;

use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, Context, Div, SharedString, Stateful, Window};
use todo_aplicacion::biblioteca::citas::{Cita, OrdenLibros};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::super::comun;
use super::super::ficha_ui::superficie;
use super::{tarjeta, CitasCabecera};
use crate::pantallas::biblioteca::PantallaBiblioteca;

/// Las citas de un libro (o de todos), con su libro.
type Citas<'a> = [(&'a ElementoBiblioteca, Cita)];

/// Las citas encontradas de cada libro, por su id.
type PorLibro<'a, 'b> = HashMap<&'a str, &'b Citas<'a>>;

pub(super) fn vista(
    encontradas: &Citas<'_>,
    orden: &OrdenLibros<'_>,
    c: &CitasCabecera,
    (tema, ancho): (&Tema, f32),
    cx: &Context<PantallaBiblioteca>,
) -> AnyElement {
    let por_id: PorLibro = encontradas.chunk_by(|a, b| a.0.id == b.0.id).map(|g| (g[0].0.id.as_str(), g)).collect();
    let seleccion = elegida(c, orden, &por_id).unwrap_or_else(|| por_id[encontradas[0].0.id.as_str()]);
    let libro = seleccion[0].0;
    let derecha = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .pl(px(12.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(encabezado(libro, c, tema, cx))
        .child(div().flex_1().min_h_0().child(tarjeta::tarjetas(seleccion, c, tema, cx)));
    div()
        .size_full()
        .flex()
        .child(lateral(orden, &por_id, &libro.id, tema, cx).track_scroll(&c.libros).w(px((ancho * 0.28).clamp(170.0, 298.0))))
        .child(div().w(px(1.0)).flex_none().h_full().bg(tema.m3_divisor))
        .child(derecha)
        .into_any_element()
}

/// El libro elegido, o el primero de la lista si no hay ninguno (o ya no sale).
fn elegida<'a, 'b>(c: &CitasCabecera, orden: &OrdenLibros<'_>, por_id: &PorLibro<'a, 'b>) -> Option<&'b Citas<'a>> {
    let elegido = c.libro.as_deref().and_then(|id| por_id.get(id).copied());
    let es_destacado = |libro: &ElementoBiblioteca| orden.destacado.is_some_and(|e| e.id == libro.id);
    let terminados = orden.grupos.iter().flat_map(|g| g.libros.iter().copied()).filter(|e| !es_destacado(e));
    elegido.or_else(|| orden.destacado.into_iter().chain(orden.abiertos.iter().copied()).chain(terminados).find_map(|e| por_id.get(e.id.as_str()).copied()))
}

/// La columna de libros: «Última cita», los abiertos y los grupos de terminados.
fn lateral(orden: &OrdenLibros<'_>, por_id: &PorLibro, elegido: &str, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let es_destacado = |libro: &ElementoBiblioteca| orden.destacado.is_some_and(|e| e.id == libro.id);
    let fila = |e: &ElementoBiblioteca, grupo: Option<&str>| {
        let citas = por_id.get(e.id.as_str())?;
        let tarjeta = tarjeta_libro(e, citas.len(), e.id == elegido, tema, cx);
        Some(match grupo {
            Some(grupo) => arrastrable(tarjeta, e, grupo, tema, cx),
            None => tarjeta,
        })
    };
    let destacado = orden
        .destacado
        .and_then(|e| fila(e, None))
        .map(|tarjeta| div().flex_none().flex().flex_col().gap(px(5.0)).child(Texto::pequeno("Última cita", tema.m3_variante).peso(700)).child(tarjeta));
    let grupos = orden.grupos.iter().filter_map(|grupo| {
        let visibles: Vec<_> = grupo.libros.iter().filter(|e| !es_destacado(e) && por_id.contains_key(e.id.as_str())).collect();
        let arrastrable = (visibles.len() > 1).then_some(grupo.clave.as_str());
        (!visibles.is_empty()).then(|| {
            let titulo = Texto::pequeno(grupo.titulo.clone(), tema.m3_variante).peso(700);
            div().flex_none().flex().flex_col().gap(px(8.0)).pt(px(6.0)).child(titulo).children(visibles.into_iter().filter_map(|e| fila(e, arrastrable)))
        })
    });
    div()
        .id("libros-con-citas")
        .h_full()
        .flex_none()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .pr(px(12.0))
        .children(destacado)
        .children(orden.abiertos.iter().filter_map(|e| fila(e, None)))
        .children(grupos)
}

/// Título y autor del libro elegido, con el selector de orden.
fn encabezado(libro: &ElementoBiblioteca, c: &CitasCabecera, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let titulo = div().min_w_0().flex_1().flex().flex_col().child(Texto::titulo_medio(libro.titulo.clone(), tema.m3_sobre_menu)).children(autor(libro, tema));
    div().flex().items_center().gap(px(8.0)).child(titulo).child(selector_orden(c, tema, cx))
}

/// El botón del menú de orden, en «Por libro» y en «Todas».
pub(super) fn selector_orden(c: &CitasCabecera, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let medida = Medida::default();
    let capa = medida.capa();
    let etiqueta = match (c.por_libro, c.por_fecha) {
        (false, _) => c.orden_todas.nombre(),
        (true, true) => "Más recientes",
        (true, false) => "Por página",
    };
    let boton = boton::contorno("orden-citas", tema)
        .child(boton::etiqueta(etiqueta, tema.m3_sobre_menu))
        .child(Icono::new(i::EXPAND_MORE_ROUNDED, tema.m3_variante).tam(18.0))
        .on_click(cx.listener(move |p, _, _, cx| p.tocar_citas(cx, |c| c.menu_orden = Some(medida.ancla()))));
    div().relative().flex_none().child(boton).child(capa)
}

pub(super) fn autor(libro: &ElementoBiblioteca, tema: &Tema) -> Option<Texto> {
    libro.ficha.author.as_deref().map(str::trim).filter(|a| !a.is_empty()).map(|a| Texto::pequeno(a.to_owned(), tema.m3_variante).una_linea())
}

fn tarjeta_libro(libro: &ElementoBiblioteca, cantidad: usize, seleccionado: bool, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let id = libro.id.clone();
    let borde = if seleccionado { tema.m3_primario } else { tema.m3_divisor };
    let fondo = if seleccionado { con_alfa(tema.m3_primario, 0.16) } else { superficie(tema) };
    let hover = con_alfa(tema.m3_primario, 0.12);
    let total = if cantidad == 1 { "1 cita".into() } else { format!("{cantidad} citas") };
    let portada = div().w(px(42.0)).h(px(63.0)).flex_none().rounded(px(5.0)).overflow_hidden().bg(tema.panel_alt).child(comun::portada(libro, 18.0, 5.0));
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(Texto::new(libro.titulo.clone(), tema.m3_sobre_menu).tam(14.0).peso(700).max_lineas(2))
        .children(autor(libro, tema))
        .child(Texto::pequeno(total, tema.m3_primario));
    div()
        .id(SharedString::from(format!("citas-libro-{id}")))
        .relative()
        .flex_none()
        .w_full()
        .p(px(9.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(px(10.0))
        .bg(fondo)
        .hover(move |d| d.bg(hover))
        .cursor_pointer()
        .child(borde_de_color(borde, 10.0))
        .child(portada)
        .child(textos)
        .on_click(cx.listener(move |p, evento, _, cx| {
            if super::super::colecciones::fue_arrastre(evento) {
                return;
            }
            p.tocar_citas(cx, |c| {
                c.libro = Some(id.clone());
                c.volver_al_inicio();
            });
        }))
}

#[derive(Clone)]
struct LibroArrastrado {
    id: String,
    grupo: String,
    titulo: String,
}

impl Render for LibroArrastrado {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        div().px(px(12.0)).py(px(8.0)).rounded(px(8.0)).bg(tema.panel).child(Texto::pequeno(self.titulo.clone(), tema.m3_sobre_menu))
    }
}

/// La tarjeta de un libro que se puede arrastrar dentro de su grupo para ordenarlo.
fn arrastrable(tarjeta: Stateful<Div>, libro: &ElementoBiblioteca, grupo: &str, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let carga = LibroArrastrado { id: libro.id.clone(), grupo: grupo.to_owned(), titulo: libro.titulo.clone() };
    let destino = libro.id.clone();
    let aceptar = carga.grupo.clone();
    let otro_libro = destino.clone();
    let valido = move |libro: &LibroArrastrado| libro.grupo == aceptar && libro.id != otro_libro;
    let puede_soltar = valido.clone();
    let resalte = con_alfa(tema.m3_primario, 0.30);
    tarjeta
        .cursor(gpui_kit::CursorStyle::OpenHand)
        .child(Icono::new(i::DRAG_INDICATOR_ROUNDED, tema.m3_variante).tam(16.0))
        .on_drag(carga, |carga, _, _, cx| cx.new(|_| carga.clone()))
        .can_drop(move |carga, _, _| carga.downcast_ref::<LibroArrastrado>().is_some_and(&puede_soltar))
        .drag_over(move |estilo, libro: &LibroArrastrado, _, _| if valido(libro) { estilo.bg(resalte) } else { estilo })
        .on_drop(cx.listener(move |p, libro: &LibroArrastrado, _, cx| {
            p.cambiar(cx, |e| {
                e.mover_libro_citas(&libro.grupo, &libro.id, &destino);
            });
        }))
}

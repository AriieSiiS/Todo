//! La pestaña: chips de tipo y búsqueda, y las sagas por secciones
//! plegables (`_ColeccionesVista` y `_ColeccionTarjeta`).

use std::collections::HashMap;

use gpui_kit::{div, prelude::*, px, relative, AnyElement, Context, Corners, Div, MouseButton, MouseDownEvent, SharedString, Window};
use todo_aplicacion::biblioteca::colecciones::{clave_obra, clave_seccion, es_tomo, estado_obra, unidad, Catalogo, Coleccion};
use todo_aplicacion::biblioteca::textos;
use todo_aplicacion::busqueda::normalizar;
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Ancla;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{globo, iconos as i, marco, Tema};

use super::super::{barra, comun, PantallaBiblioteca};
use super::catalogo;

/// Verde del progreso y del borde al pasar el ratón.
pub const VERDE: u32 = 0xFF5F_7F49;
/// Radio de la portada de la tarjeta.
const RADIO: f32 = 12.0;

/// Lo que comparten las tarjetas.
struct Contexto<'a> {
    e: &'a Espacio,
    cat: &'a Catalogo,
    portadas: HashMap<String, String>,
    tema: &'a Tema,
}

/// Coincide con la búsqueda por nombre, alias o título de una obra.
fn coincide(cat: &Catalogo, c: &Coleccion, buscado: &str) -> bool {
    buscado.is_empty() || c.nombres().any(|n| normalizar(n).contains(buscado)) || c.obras().iter().any(|&i| normalizar(&cat.obras[i].titulo).contains(buscado))
}

/// Cada sección de tipo enseña la parte que le corresponde de la colección.
fn secciones(lista: &[&Coleccion], tipo: Option<TipoBiblioteca>, cat: &Catalogo) -> Vec<(Option<TipoBiblioteca>, Vec<Coleccion>)> {
    let tipos = tipo.as_slice();
    let tipos = if tipos.is_empty() { TipoBiblioteca::TODOS } else { tipos };
    let mut secciones: Vec<_> = tipos
        .iter()
        .map(|&t| {
            let colecciones = lista.iter().map(|c| c.de_tipo(Some(t), cat)).filter(|c| !c.grupos.is_empty()).collect::<Vec<_>>();
            (Some(t), colecciones)
        })
        .collect();
    if tipo.is_none() {
        let mixtas = lista
            .iter()
            .copied()
            .filter(|c| {
                let mut tipos = c.obras().into_iter().map(|i| cat.obras[i].tipo);
                tipos.next().is_some_and(|primero| tipos.any(|t| t != primero))
            })
            .cloned()
            .collect();
        secciones.push((None, mixtas));
    }
    secciones.into_iter().filter(|(_, l)| !l.is_empty()).collect()
}

pub fn vista(p: &PantallaBiblioteca, tema: &Tema, window: &Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let e = &p.datos.read(cx).espacio;
    let cat = catalogo();
    let tipo = p.filtros[0].tipo;
    let buscado = normalizar(p.colecciones.busqueda.read(cx).texto().trim());
    let lista: Vec<_> = cat.colecciones.iter().filter(|c| coincide(cat, c, &buscado) && cat.vigente(e, c)).collect();
    let secciones = secciones(&lista, tipo, cat);
    let enfocado = p.colecciones.busqueda.read(cx).enfocado(window);
    let buscar = div().w(px(280.0)).child(marco::campo(tema, enfocado, Some(i::SEARCH_ROUNDED), p.colecciones.busqueda.clone(), None));
    let barra = div().flex().flex_wrap().justify_between().items_center().gap_x(px(16.0)).gap_y(px(10.0)).child(barra::chips(tipo, tema, cx)).child(buscar);
    let cuerpo = if secciones.is_empty() {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Texto::cuerpo("No hay ninguna colección con ese nombre.", tema.texto_suave))
            .into_any_element()
    } else {
        let x = Contexto { e, cat, portadas: Catalogo::portadas_enlazadas(e), tema };
        let ancho = f32::from(p.colecciones.medida.limites().size.width);
        let mut lista = div().id("colecciones").absolute().top_0().left_0().size_full().overflow_y_scroll().flex().flex_col();
        if let [(tipo, colecciones)] = secciones.as_slice() {
            lista = lista.child(rejilla(&x, colecciones, *tipo, ancho, cx));
        } else {
            for (tipo, colecciones) in &secciones {
                lista = lista.child(seccion(&x, *tipo, colecciones, ancho, cx));
            }
        }
        lista.into_any_element()
    };
    let hueco = div().relative().flex_1().min_h_0().child(p.colecciones.medida.capa_viva()).child(cuerpo);
    div().size_full().flex().flex_col().child(barra).child(div().h(px(16.0)).flex_none()).child(hueco).into_any_element()
}

/// Cabecera plegable «Libros · 5» y, si está abierta, la rejilla.
fn seccion(x: &Contexto, tipo: Option<TipoBiblioteca>, lista: &[Coleccion], ancho: f32, cx: &Context<PantallaBiblioteca>) -> Div {
    let nombre = tipo.map_or("De varios tipos", textos::tipo_plural);
    let clave = clave_seccion(nombre);
    let plegada = x.e.coleccion_oculta(&clave);
    let aviso = if plegada { format!("Mostrar {nombre}") } else { format!("Ocultar {nombre}") };
    let cabecera = div()
        .id(SharedString::from(format!("colecciones-seccion-{nombre}")))
        .flex()
        .items_center()
        .pl(px(2.0))
        .pr(px(10.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(|s| s.bg(x.tema.velo_raton()))
        .tooltip(globo::de(aviso))
        .child(Icono::new(if plegada { i::CHEVRON_RIGHT_ROUNDED } else { i::EXPAND_MORE_ROUNDED }, x.tema.texto_suave).tam(24.0))
        .child(div().w(px(4.0)))
        .child(Texto::new(format!("{nombre} · {}", lista.len()), x.tema.texto_fuerte).tam(17.0).peso(800))
        .on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.poner_coleccion_oculta(&clave, !plegada))));
    let arriba = div().pb(px(12.0)).flex().child(cabecera);
    if plegada {
        return div().flex_none().child(arriba).child(div().h(px(14.0)));
    }
    div().flex_none().child(arriba).child(rejilla(x, lista, tipo, ancho, cx))
}

fn rejilla(x: &Contexto, lista: &[Coleccion], tipo: Option<TipoBiblioteca>, ancho: f32, cx: &Context<PantallaBiblioteca>) -> Div {
    let extension = if ancho >= 980.0 { 210.0 } else { 180.0 };
    let columnas = ((ancho / (extension + 20.0)).ceil() as usize).max(1);
    let lado = ((ancho - 20.0 * (columnas as f32 - 1.0)) / columnas as f32).max(1.0);
    let mut rejilla = div().pb(px(28.0)).flex().flex_col().gap(px(22.0));
    for fila in lista.chunks(columnas) {
        rejilla = rejilla.child(div().flex().gap(px(20.0)).children(fila.iter().map(|c| tarjeta(x, c, tipo, (lado, lado / 0.56), cx))));
    }
    rejilla.flex_none()
}

/// Obras de la tarjeta sin las quitadas, ya editadas.
fn visibles(x: &Contexto, c: &Coleccion) -> Vec<(usize, ElementoBiblioteca)> {
    let ocultas = x.e.colecciones_ocultas();
    c.obras().into_iter().filter(|&i| !ocultas.contains(&clave_obra(c, &x.cat.obras[i]).as_str())).map(|i| (i, x.cat.editada(x.e, c, i, &x.portadas))).collect()
}

/// Mosaico de 2 × 2 portadas, o una sola si son menos o hay una elegida.
fn mosaico(x: &Contexto, c: &Coleccion, visibles: &[(usize, ElementoBiblioteca)]) -> AnyElement {
    let orden: Vec<usize> = x.cat.obras_en_su_orden(x.e, c).into_iter().filter(|i| visibles.iter().any(|(j, _)| j == i)).collect();
    let fuente = if orden.is_empty() { c.obras() } else { orden };
    let portadas: Vec<ElementoBiblioteca> = fuente.iter().take(4).map(|&i| x.cat.editada(x.e, c, i, &x.portadas)).collect();
    let Some(primera) = portadas.first() else { return div().into_any_element() };
    if let Some(propia) = x.cat.portada_coleccion(x.e, c) {
        return comun::portada_de(Some(&propia), primera.tipo, 34.0, RADIO);
    }
    if portadas.len() < 4 {
        return comun::portada_de(primera.portada.as_deref(), primera.tipo, 34.0, RADIO);
    }
    // Cada cuarto redondea solo su esquina de fuera.
    let cuarto = |o: &ElementoBiblioteca, n: usize| {
        let r = px(RADIO);
        let mut esquinas = Corners::default();
        match n {
            0 => esquinas.top_left = r,
            1 => esquinas.top_right = r,
            2 => esquinas.bottom_left = r,
            _ => esquinas.bottom_right = r,
        }
        div().flex_1().min_w_0().h_full().child(comun::portada_esquinas(o.portada.as_deref(), o.tipo, 34.0, esquinas))
    };
    let fila = |n: usize| div().flex_1().min_h_0().w_full().flex().child(cuarto(&portadas[n], n)).child(cuarto(&portadas[n + 1], n + 1));
    div().size_full().flex().flex_col().child(fila(0)).child(fila(2)).into_any_element()
}

/// `_ColeccionTarjeta`: mosaico, nombre, cuántas hay y el progreso.
fn tarjeta(x: &Contexto, c: &Coleccion, tipo: Option<TipoBiblioteca>, (ancho, alto): (f32, f32), cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let obras = visibles(x, c);
    let estados: Vec<Option<EstadoBiblioteca>> = obras.iter().map(|(_, o)| estado_obra(x.e, o)).collect();
    let completadas = estados.iter().filter(|s| **s == Some(EstadoBiblioteca::Completado)).count();
    let tomos = !obras.is_empty() && obras.iter().all(|(_, o)| es_tomo(o));
    let texto = if tomos {
        format!("{} tomos · {completadas} leídos", obras.len())
    } else {
        format!("{} {} · {} en tu Biblioteca", obras.len(), unidad(obras.iter().map(|(_, o)| o)), estados.iter().flatten().count())
    };
    let parte = if obras.is_empty() { 0.0 } else { completadas as f32 / obras.len() as f32 };
    let grupo = SharedString::from(format!("coleccion-{}-{}", c.id, tipo.map_or("mixta", TipoBiblioteca::texto)));
    let borde = div()
        .absolute()
        .inset_0()
        .rounded(px(12.0))
        .border_1()
        .border_color(x.tema.borde_panel)
        .group_hover(grupo.clone(), |s| s.border_2().border_color(argb(VERDE)));
    let caja = div().relative().w_full().flex_1().min_h_0().rounded(px(12.0)).overflow_hidden().child(mosaico(x, c, &obras)).child(borde);
    let (id, id_menu) = (c.id.clone(), c.id.clone());
    div()
        .id(grupo.clone())
        .group(grupo.clone())
        .w(px(ancho))
        .h(px(alto))
        .flex_none()
        .flex()
        .flex_col()
        .cursor_pointer()
        .child(caja)
        .child(pie(c, format!("nombre-{grupo}"), texto, parte, x.tema))
        .on_click(cx.listener(move |p, _, _, cx| p.abrir_saga(&id, tipo, cx)))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |p, ev: &MouseDownEvent, _, cx| p.con_colecciones(cx, |c| c.menu = Some((id_menu.clone(), tipo, Ancla::Raton(ev.position))))),
        )
        .into_any_element()
}

/// Nombre, cuántas hay y la barra de las completadas.
fn pie(c: &Coleccion, id: String, texto: String, parte: f32, tema: &Tema) -> Div {
    let barra = div().h(px(5.0)).w_full().rounded_full().overflow_hidden().bg(tema.borde_panel).child(div().h_full().w(relative(parte)).bg(argb(VERDE)));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .pt(px(10.0))
        .child(Texto::new(c.nombre.clone(), tema.texto_fuerte).tam(15.0).peso(800).una_linea().seleccionable(id))
        .child(div().h(px(2.0)).flex_none())
        .child(Texto::new(texto, tema.texto_suave).tam(12.5).una_linea())
        .child(div().h(px(7.0)).flex_none())
        .child(barra)
}

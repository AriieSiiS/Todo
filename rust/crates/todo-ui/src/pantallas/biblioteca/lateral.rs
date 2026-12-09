//! Panel lateral de Biblioteca (`_LibrarySidePanel`): Recientes, Años y
//! Totales del año elegido.

use std::collections::BTreeMap;
use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Rgba, SharedString};
use todo_aplicacion::biblioteca::{progreso, textos};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::{comun, PantallaBiblioteca};

/// Recientes y años que se ven sin «Ver todos».
const RECIENTES: usize = 4;
const ANIOS: usize = 3;

pub fn panel(p: &PantallaBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let f = p.filtros(cx);
    let espacio = &p.datos.read(cx).espacio;
    let fuente = espacio.biblioteca_fuente(&f);
    let cuentas: BTreeMap<i32, usize> = if f.propositos {
        let anios = espacio.biblioteca_anios(true);
        anios.into_iter().map(|a| (a, espacio.estado.propositos.iter().filter(|g| g.anio == Some(i64::from(a))).count())).collect()
    } else {
        espacio.biblioteca_anios_explorables()
    };
    let anio = f.explorado.unwrap_or(f.anio);
    let del_anio: Vec<&ElementoBiblioteca> =
        fuente.iter().copied().filter(|e| if f.propositos { e.estado == EstadoBiblioteca::Completado } else { e.anio() == Some(anio) }).collect();
    // En Biblioteca no se marca ningún año («Todos») hasta elegirlo.
    let marcado = if f.propositos { Some(f.anio) } else { f.explorado.or((f.estado == Some(EstadoBiblioteca::Completado)).then_some(f.anio)) };
    div()
        .flex()
        .flex_col()
        .child(recientes(p, fuente.clone(), tema, cx))
        .child(div().h(px(14.0)))
        .child(anios(p, &cuentas, marcado, tema, cx))
        .child(div().h(px(10.0)))
        .child(totales(&del_anio, anio, tema))
}

fn tarjeta(titulo: &'static str, tema: &Tema) -> Div {
    superficie(tema).flex().flex_col().pl(px(16.0)).pr(px(16.0)).pt(px(14.0)).pb(px(14.0)).child(Texto::new(titulo, tema.texto_fuerte).tam(18.0).peso(700))
}

fn subtitulo(texto: impl Into<SharedString>, tema: &Tema) -> Div {
    div().pt(px(2.0)).child(Texto::cuerpo(texto, tema.texto_suave))
}

/// «Ver todos los…» con la flecha (`_LibrarySideLink`).
fn enlace(id: &'static str, texto: &'static str, tema: &Tema) -> gpui_kit::Stateful<Div> {
    div()
        .id(id)
        .pt(px(8.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(div().flex_1().child(Texto::cuerpo(texto, tema.texto_suave)))
        .child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.m3_icono).tam(24.0))
}

fn recientes(p: &PantallaBiblioteca, mut lista: Vec<&ElementoBiblioteca>, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    // La ficha pasa de obra en el orden de la fuente, como en Flutter.
    let ids: Rc<[String]> = lista.iter().map(|e| e.id.clone()).collect();
    lista.sort_by_key(|e| std::cmp::Reverse(progreso::actividad_reciente(e)));
    let mut tarjeta = tarjeta("Recientes", tema).child(div().h(px(12.0)));
    if lista.is_empty() {
        return tarjeta.child(Texto::cuerpo("No hay elementos recientes.", tema.texto_suave));
    }
    let cuantos = if p.ver_recientes { lista.len() } else { RECIENTES };
    for e in lista.iter().take(cuantos) {
        tarjeta = tarjeta.child(fila_reciente(e, (meta_reciente(p, e), ids.clone()), tema, cx));
    }
    if lista.len() > RECIENTES {
        let texto = if p.ver_recientes { "Ver menos recientes" } else { "Ver todos los recientes" };
        tarjeta = tarjeta.child(enlace("ver-recientes", texto, tema).on_click(cx.listener(|p, _, _, cx| {
            p.ver_recientes = !p.ver_recientes;
            cx.notify();
        })));
    }
    tarjeta
}

/// Estado o fecha y, en curso, el porcentaje leído o de logros.
fn meta_reciente(p: &PantallaBiblioteca, e: &ElementoBiblioteca) -> String {
    let estado = textos::meta_estado(e);
    if e.estado != EstadoBiblioteca::EnCurso {
        return estado;
    }
    match e.tipo {
        TipoBiblioteca::Libro => format!("{} % · {estado}", e.lectura().map_or(0, |l| l.porcentaje())),
        TipoBiblioteca::Juego => match p.logros.get(&e.id).filter(|(_, t)| *t > 0) {
            Some((h, t)) => format!("{} % · {estado}", (*h as f64 * 100.0 / *t as f64).round() as i64),
            None => estado,
        },
        TipoBiblioteca::PeliSerie => estado,
    }
}

fn fila_reciente(e: &ElementoBiblioteca, (meta, ids): (String, Rc<[String]>), tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let punto = div().size(px(6.0)).flex_none().rounded_full().bg(comun::color(e.tipo));
    let pie = div()
        .flex()
        .items_center()
        .child(Texto::new(textos::tipo_de(e), tema.texto_suave).tam(12.0))
        .child(div().w(px(8.0)))
        .child(punto)
        .child(div().w(px(8.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(meta, tema.texto_suave).tam(12.0).una_linea().a_la_derecha()));
    let textos =
        div().flex_1().min_w_0().flex().flex_col().child(Texto::cuerpo(e.titulo.clone(), tema.texto_fuerte).una_linea()).child(div().h(px(3.0))).child(pie);
    let fila = div()
        .id(SharedString::from(format!("reciente-{}", e.id)))
        .pb(px(10.0))
        .flex()
        .items_start()
        .rounded(px(12.0))
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(comun::miniatura(e, true))
        .child(div().w(px(12.0)).flex_none())
        .child(textos);
    comun::con_menu(fila, &e.id, cx).on_click({
        let id = e.id.clone();
        cx.listener(move |p, _, window, cx| p.abrir_ficha(&id, ids.clone(), window, cx))
    })
}

fn anios(p: &PantallaBiblioteca, cuentas: &BTreeMap<i32, usize>, marcado: Option<i32>, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let texto = if p.propositos() { "Propósitos por año" } else { "Explora tu biblioteca por año" };
    let mut tarjeta = tarjeta("Años", tema).child(subtitulo(texto, tema)).child(div().h(px(8.0)));
    if cuentas.is_empty() {
        return tarjeta.child(Texto::cuerpo("Aún no hay años registrados.", tema.texto_suave));
    }
    if !p.propositos() {
        let fila = fila_anio("anio-todos".into(), "Todos".into(), None, marcado.is_none(), tema);
        tarjeta = tarjeta.child(fila.on_click(cx.listener(|p, _, _, cx| p.explorar_anio(None, cx))));
    }
    let cuantos = if p.ver_anios { cuentas.len() } else { ANIOS };
    for (&anio, cuenta) in cuentas.iter().rev().take(cuantos) {
        let id = SharedString::from(format!("explorar-{anio}"));
        let fila = fila_anio(id, anio.to_string(), Some(*cuenta), marcado == Some(anio), tema);
        tarjeta = tarjeta.child(fila.on_click(cx.listener(move |p, _, _, cx| p.explorar_anio(Some(anio), cx))));
    }
    if cuentas.len() > ANIOS {
        let texto = if p.ver_anios { "Ver menos años" } else { "Ver todos los años" };
        tarjeta = tarjeta.child(enlace("ver-anios", texto, tema).on_click(cx.listener(|p, _, _, cx| {
            p.ver_anios = !p.ver_anios;
            cx.notify();
        })));
    }
    tarjeta
}

fn fila_anio(id: SharedString, texto: String, cuenta: Option<usize>, marcado: bool, tema: &Tema) -> gpui_kit::Stateful<Div> {
    let fondo = if marcado { con_alfa(tema.acento, 0.16) } else { argb(0) };
    div()
        .id(id)
        .mb(px(5.0))
        .px(px(12.0))
        .py(px(7.0))
        .flex()
        .rounded(px(12.0))
        .bg(fondo)
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(div().flex_1().child(Texto::cuerpo(texto, tema.texto_fuerte)))
        .children(cuenta.map(|n| Texto::cuerpo(n.to_string(), tema.texto_fuerte)))
}

fn totales(lista: &[&ElementoBiblioteca], anio: i32, tema: &Tema) -> Div {
    let total = fila_total((i::BOOKMARKS_OUTLINED, argb(0xFF7E_9BB4)), "Total completados", lista.len(), tema);
    let mut tarjeta = tarjeta("Totales", tema)
        .child(subtitulo(format!("Resumen de completados en {anio}"), tema))
        .child(div().h(px(10.0)))
        .child(total)
        .child(div().h(px(12.0)).flex().items_center().child(divisor(tema)));
    for tipo in TipoBiblioteca::TODOS.iter().copied() {
        let cuenta = lista.iter().filter(|e| e.tipo == tipo).count();
        tarjeta = tarjeta.child(fila_total((comun::icono(tipo), comun::color(tipo)), textos::tipo_plural(tipo), cuenta, tema));
    }
    tarjeta
}

/// Cuadro de color con el icono, el nombre y la cifra (`_LibraryTotalRow`).
fn fila_total((icono, color): (char, Rgba), texto: &'static str, cuenta: usize, tema: &Tema) -> AnyElement {
    let cuadro = div()
        .size(px(34.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(11.0))
        .bg(con_alfa(color, 0.14))
        .child(Icono::new(icono, color).tam(18.0));
    div()
        .py(px(6.0))
        .flex()
        .items_center()
        .child(cuadro)
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(texto, tema.texto_fuerte).peso(600).una_linea()))
        .child(Texto::new(cuenta.to_string(), tema.texto_fuerte).tam(20.0).peso(800))
        .into_any_element()
}

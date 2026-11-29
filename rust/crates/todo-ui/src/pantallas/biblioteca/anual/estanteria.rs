//! Pestaña Estantería: terminados y más tiempo dedicado (`_ReadingShelf`), o
//! las páginas por hora de cada libro (`_AnnualBookPaceChart`).

use gpui_kit::{div, prelude::*, px, relative, AnyElement, Context, Div, SharedString};
use todo_aplicacion::biblioteca::anual::{self, Anual, Detalles, RitmoLibro};
use todo_aplicacion::biblioteca::estadisticas as est;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::globo;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{fuentes, Tema};

use super::super::comun;
use super::super::graficas;
use super::PantallaBiblioteca;

/// Clic que abre la ficha del libro.
fn enlace(id: &str, nombre: String, aviso: String, cx: &Context<PantallaBiblioteca>) -> gpui_kit::Stateful<Div> {
    let obra = id.to_owned();
    div()
        .id(SharedString::from(nombre))
        .rounded(px(6.0))
        .cursor_pointer()
        .tooltip(globo::de(aviso))
        .on_click(cx.listener(move |p, _, window, cx| p.abrir_libro_anual(&obra, window, cx)))
}

fn titulo(texto: &str, tema: &Tema) -> Div {
    div().pb(px(10.0)).child(Texto::titulo_medio(texto.to_owned(), tema.m3_sobre_menu))
}

fn vacio(texto: &'static str, tema: &Tema) -> Div {
    div().size_full().flex().items_center().justify_center().child(Texto::cuerpo(texto, tema.m3_sobre_menu).centrado())
}

pub fn estanteria(datos: &Anual, ancho: f32, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let ancho_izquierda = ((ancho - 24.0) * 3.0 / 5.0).max(1.0);
    let columna = |texto, cuerpo: AnyElement, parte: f32| {
        div()
            .w(px((ancho - 24.0).max(0.0) * parte))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .child(titulo(texto, tema))
            .child(div().flex_1().min_h_0().child(cuerpo))
    };
    div()
        .size_full()
        .flex()
        .items_start()
        .child(columna("Terminados", terminados(datos, ancho_izquierda, tema, cx), 0.6))
        .child(div().w(px(24.0)).flex_none())
        .child(columna("Más tiempo dedicado", activos(datos, tema, cx), 0.4))
        .into_any_element()
}

/// Portadas de los terminados en rejilla.
fn terminados(datos: &Anual, ancho: f32, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    if datos.terminados.is_empty() {
        return vacio("Los libros que termines aparecerán aquí.", tema).into_any_element();
    }
    // `SliverGridDelegateWithMaxCrossAxisExtent` de 92 con 10 de hueco.
    let columnas = ((ancho / 102.0).ceil() as usize).max(1);
    let lado = (ancho - 10.0 * (columnas as f32 - 1.0)) / columnas as f32;
    let portada = |e: &&ElementoBiblioteca| {
        let fecha = e.completado.as_ref().map(|f| est::fecha(f.dia())).unwrap_or_default();
        let imagen = comun::portada_de(e.portada.as_deref(), TipoBiblioteca::Libro, 24.0, 6.0);
        let caja = div().w(px(lado)).h(px(lado * 1.5)).rounded(px(6.0)).overflow_hidden().bg(con_alfa(tema.m3_primario, 0.10)).child(imagen);
        enlace(&e.id, format!("terminado-{}", e.id), format!("{} · {fecha}", e.titulo), cx).child(caja)
    };
    let rejilla = div().flex().flex_wrap().gap(px(10.0)).children(datos.terminados.iter().map(portada));
    div().id("terminados-anual").size_full().overflow_y_scroll().child(rejilla).into_any_element()
}

/// Los libros con más tiempo, numerados.
fn activos(datos: &Anual, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    if datos.activos.is_empty() {
        return vacio("Los tiempos de tus próximas lecturas aparecerán aquí.", tema).into_any_element();
    }
    let fila = |(n, (e, segundos)): (usize, &(&ElementoBiblioteca, i64))| {
        let contenido = div()
            .flex()
            .items_center()
            .child(div().w(px(26.0)).flex_none().child(Texto::cuerpo((n + 1).to_string(), tema.m3_primario).peso(800)))
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(e.titulo.clone(), tema.m3_sobre_menu).peso(600).una_linea()))
            .child(div().w(px(12.0)).flex_none())
            .child(Texto::cuerpo(est::duracion(*segundos), tema.m3_sobre_menu).peso(700));
        enlace(&e.id, format!("activo-{}", e.id), format!("Abrir ficha de {}", e.titulo), cx).child(contenido)
    };
    let lista = div().id("activos-anual").size_full().overflow_y_scroll().flex().flex_col().gap(px(8.0));
    lista.children(datos.activos.iter().enumerate().map(fila)).into_any_element()
}

/// «Páginas por hora»: cada libro con su barra, de más rápido a más lento.
pub fn ritmos(d: &Detalles, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let contenido = if d.ritmos.is_empty() {
        vacio("Aún no hay páginas registradas para comparar.", tema).into_any_element()
    } else {
        let primero = d.ritmos[0].por_hora();
        let mut lista = div().id("ritmos-anual").size_full().overflow_y_scroll().flex().flex_col();
        for (n, r) in d.ritmos.iter().enumerate() {
            if n > 0 {
                lista = lista.child(div().py(px(10.5)).child(divisor(tema)));
            }
            lista = lista.child(fila_ritmo(r, primero, tema, cx));
        }
        lista.into_any_element()
    };
    graficas::tarjeta("Páginas por hora", Some("Ritmo calculado con el tiempo de lectura que tiene mapa de páginas"), contenido, tema).into_any_element()
}

fn fila_ritmo(r: &RitmoLibro, primero: f64, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let titulo_pequeno = |texto: String, color| Texto::new(texto, color).familia(fuentes::SANS).tam(14.0).alto(20.0 / 14.0).espaciado(0.1);
    let portada = div().w(px(36.0)).h(px(52.0)).flex_none().rounded(px(5.0)).overflow_hidden().child(comun::portada_de(
        r.portada.as_deref(),
        TipoBiblioteca::Libro,
        20.0,
        5.0,
    ));
    let paginas = format!("{} {}", anual::numero(r.paginas), if r.paginas == 1 { "página" } else { "páginas" });
    let mapa = if r.con_mapa == r.total { String::new() } else { format!(" · {} con mapa de páginas", est::duracion(r.con_mapa)) };
    let resumen = format!("{paginas} · {} en total{mapa}", est::duracion(r.total));
    let parte = (r.por_hora() / primero) as f32;
    let barra = div()
        .h(px(6.0))
        .rounded(px(3.0))
        .overflow_hidden()
        .bg(con_alfa(tema.m3_sobre_menu, 0.075))
        .child(div().h_full().w(relative(parte)).bg(tema.m3_primario));
    let arriba = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(titulo_pequeno(r.titulo.clone(), tema.m3_sobre_menu).peso(700).una_linea()))
        .child(div().w(px(12.0)).flex_none())
        .child(titulo_pequeno(format!("{} pág./h", anual::decimal(r.por_hora())), tema.m3_primario).peso(800));
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(arriba)
        .child(div().h(px(4.0)))
        .child(barra)
        .child(div().h(px(5.0)))
        .child(Texto::pequeno(resumen, tema.m3_variante));
    let contenido = div().flex().items_center().child(portada).child(div().w(px(12.0)).flex_none()).child(textos);
    enlace(&r.obra, format!("ritmo-{}", r.obra), format!("Abrir ficha de {}", r.titulo), cx).child(contenido)
}

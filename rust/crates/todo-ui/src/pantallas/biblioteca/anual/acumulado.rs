//! «Páginas acumuladas» (`_CumulativePagesChart`): las páginas desde el 1 de
//! enero en escalera, con el año anterior para comparar y el día bajo el
//! ratón marcado.

use std::rc::Rc;

use chrono::Datelike;
use gpui_kit::{
    canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*, px, size, AnyElement, Bounds, Context, Div, MouseDownEvent, MouseMoveEvent,
    PathBuilder, Pixels, Point, Rgba, Stateful, Window,
};
use todo_aplicacion::biblioteca::anual::{self, Detalles};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use super::super::graficas;
use super::PantallaBiblioteca;

const MESES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];
/// Márgenes del dibujo dentro de su hueco: izquierda, arriba, derecha, abajo.
const MARGENES: (f32, f32, f32, f32) = (54.0, 14.0, 16.0, 30.0);
const ALTO_ROTULO: f32 = 11.0 * 1.45;

fn paginas(n: i64) -> String {
    format!("{} {}", anual::numero(n), if n == 1 { "página" } else { "páginas" })
}

/// El rectángulo del dibujo en un hueco de `ancho × alto`.
fn marco_dibujo(ancho: f32, alto: f32) -> (f32, f32, f32, f32) {
    let (i, a, d, b) = MARGENES;
    (i, a, ancho - d, alto - b)
}

/// Escala vertical: paso y número de rayas para el mayor de los dos años.
fn escala(d: &Detalles) -> (i64, i64) {
    let pico = d.paginas.last().copied().unwrap_or(0).max(d.previas.last().copied().unwrap_or(0));
    anual::escala(pico as f64, 5.0)
}

pub fn grafica(d: &Detalles, (dia, medida): (Option<usize>, &Medida), tema: &Tema, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let comparable = d.previas.last().copied().unwrap_or(0) > 0;
    if d.paginas.last().copied().unwrap_or(0) == 0 && !comparable {
        let vacio = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Texto::cuerpo("Aún no hay páginas registradas en este intervalo.", tema.m3_sobre_menu));
        return graficas::tarjeta("Páginas acumuladas", Some("Desde el 1 de enero"), vacio, tema).into_any_element();
    }
    let ultimo = d.paginas.len().saturating_sub(1);
    let elegido = dia.unwrap_or(ultimo).min(ultimo);
    let fecha = anual::dia_del_eje(elegido);
    let total = |color: Rgba, anio: i32, n: i64| {
        div()
            .flex()
            .items_center()
            .child(div().w(px(15.0)).h(px(3.0)).rounded(px(2.0)).bg(color))
            .child(div().w(px(6.0)))
            .child(Texto::cuerpo(format!("{anio} · {}", paginas(n)), tema.m3_sobre_menu))
    };
    let cabecera = div()
        .flex()
        .flex_wrap()
        .gap_x(px(16.0))
        .gap_y(px(4.0))
        .child(Texto::cuerpo(format!("{} {}", fecha.day(), MESES[fecha.month0() as usize]), tema.m3_sobre_menu).peso(700))
        .child(total(tema.m3_primario, d.anio, d.paginas.get(elegido).copied().unwrap_or(0)))
        .children(comparable.then(|| total(tema.m3_terciario, d.anio - 1, d.previas.get(elegido).copied().unwrap_or(0))));
    let dibujo = hueco_dibujo(d, (dia.map(|_| elegido), medida, comparable), tema, window, cx);
    let contenido = div().size_full().flex().flex_col().child(cabecera).child(div().h(px(8.0))).child(dibujo);
    graficas::tarjeta("Páginas acumuladas", Some("Desde el 1 de enero"), contenido, tema).into_any_element()
}

/// El hueco que se mide, con el dibujo, los rótulos y el ratón.
fn hueco_dibujo(
    d: &Detalles,
    (marcado, medida, comparable): (Option<usize>, &Medida, bool),
    tema: &Tema,
    window: &mut Window,
    cx: &Context<PantallaBiblioteca>,
) -> Div {
    let tam = medida.limites().size;
    let marco = marco_dibujo(f32::from(tam.width), f32::from(tam.height));
    let hueco = div().id("acumulado").relative().flex_1().min_h_0().w_full().child(medida.capa_viva());
    if marco.2 - marco.0 < 24.0 || marco.3 - marco.1 < 24.0 {
        return div().flex_1().min_h_0().child(hueco);
    }
    let escala = escala(d);
    let hueco = rotulos(hueco, d, (marco, escala), tema, window);
    let datos = Rc::new((d.paginas.clone(), if comparable { d.previas.clone() } else { Vec::new() }));
    let colores = (*tema, marcado, escala);
    let dibujo = canvas(|_, _, _| {}, move |limites, _, window, _| pintar(limites, &datos, colores, window)).absolute().top_0().left_0().size_full();
    div().flex_1().min_h_0().flex().child(con_raton(hueco.child(dibujo), medida, d.paginas.len(), cx))
}

/// Números de la izquierda y meses de abajo.
fn rotulos(
    mut hueco: Stateful<Div>,
    d: &Detalles,
    (marco, (paso, rayas)): ((f32, f32, f32, f32), (i64, i64)),
    tema: &Tema,
    window: &mut Window,
) -> Stateful<Div> {
    let (izquierda, arriba, derecha, abajo) = marco;
    let tope = (paso * rayas) as f32;
    for raya in 0..=rayas {
        let y = abajo - (abajo - arriba) * (raya * paso) as f32 / tope;
        let texto = Texto::pequeno(anual::numero(raya * paso), tema.m3_variante).tam(11.0).a_la_derecha();
        hueco = hueco.child(div().absolute().left_0().w(px(izquierda - 8.0)).top(px(y - ALTO_ROTULO / 2.0)).child(texto));
    }
    let n = d.paginas.len();
    let x = |i: usize| izquierda + (derecha - izquierda) * i as f32 / (n.max(2) - 1) as f32;
    let cada = if derecha - izquierda < 480.0 { 2 } else { 1 };
    for mes in (1..=12u32).step_by(cada) {
        let i = anual::indice_dia(chrono::NaiveDate::from_ymd_opt(2000, mes, 1).unwrap_or_default());
        if i >= n {
            break;
        }
        let texto = Texto::pequeno(MESES[mes as usize - 1], tema.m3_variante).tam(11.0);
        let ancho_texto = texto.ancho(None, window);
        hueco = hueco.child(div().absolute().left(px(x(i).min(derecha - ancho_texto))).top(px(abajo + 8.0)).child(texto));
    }
    hueco
}

/// Marca el día bajo el ratón (o pulsado) y lo quita al salir.
fn con_raton(hueco: Stateful<Div>, medida: &Medida, n: usize, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let elegir = |medida: Medida| {
        move |x_raton: Pixels, p: &mut PantallaBiblioteca, cx: &mut Context<PantallaBiblioteca>| {
            let l = medida.limites();
            let ancho_dibujo = (f32::from(l.size.width) - MARGENES.0 - MARGENES.2).max(1.0);
            let parte = ((f32::from(x_raton - l.origin.x) - MARGENES.0) / ancho_dibujo).clamp(0.0, 1.0);
            let dia = (parte * (n.max(1) - 1) as f32).round() as usize;
            if p.anual.as_ref().is_some_and(|a| a.dia != Some(dia)) {
                p.con_anual(cx, |a| a.dia = Some(dia));
            }
        }
    };
    let (al_mover, al_pulsar) = (elegir(medida.clone()), elegir(medida.clone()));
    hueco
        .on_mouse_move(cx.listener(move |p, ev: &MouseMoveEvent, _, cx| al_mover(ev.position.x, p, cx)))
        .on_mouse_down(gpui_kit::MouseButton::Left, cx.listener(move |p, ev: &MouseDownEvent, _, cx| al_pulsar(ev.position.x, p, cx)))
        .on_hover(cx.listener(|p, encima: &bool, _, cx| {
            if !*encima && p.anual.as_ref().is_some_and(|a| a.dia.is_some()) {
                p.con_anual(cx, |a| a.dia = None);
            }
        }))
}

type Colores = (Tema, Option<usize>, (i64, i64));

/// Dónde cae cada día y cada número de páginas.
struct Geometria {
    origen: Point<Pixels>,
    marco: (f32, f32, f32, f32),
    n: usize,
    tope: f32,
}

impl Geometria {
    fn x(&self, i: usize) -> f32 {
        self.marco.0 + (self.marco.2 - self.marco.0) * i as f32 / (self.n.max(2) - 1) as f32
    }

    fn y(&self, v: i64) -> f32 {
        self.marco.3 - (self.marco.3 - self.marco.1) * v as f32 / self.tope
    }

    fn punto(&self, a: f32, b: f32) -> Point<Pixels> {
        point(self.origen.x + px(a), self.origen.y + px(b))
    }
}

/// Una escalera, con relleno degradado si es la del año.
fn serie(valores: &[i64], (color, relleno): (Rgba, bool), g: &Geometria, window: &mut Window) {
    let Some(&primero) = valores.first() else { return };
    let (izquierda, _, derecha, abajo) = g.marco;
    let mut puntos = vec![g.punto(izquierda, g.y(primero))];
    for i in 1..valores.len() {
        puntos.push(g.punto(g.x(i), g.y(valores[i - 1])));
        puntos.push(g.punto(g.x(i), g.y(valores[i])));
    }
    if relleno && valores.len() > 1 {
        let mut area = PathBuilder::fill();
        area.add_polygon(&puntos, false);
        area.line_to(g.punto(derecha, abajo));
        area.line_to(g.punto(izquierda, abajo));
        area.close();
        if let Ok(camino) = area.build() {
            window.paint_path(camino, linear_gradient(180.0, linear_color_stop(con_alfa(color, 0.24), 0.0), linear_color_stop(con_alfa(color, 0.035), 1.0)));
        }
    }
    let mut linea = PathBuilder::stroke(px(if relleno { 2.5 } else { 1.8 }));
    linea.add_polygon(&puntos, false);
    if let Ok(camino) = linea.build() {
        window.paint_path(camino, color);
    }
    if valores.len() == 1 {
        circulo(puntos[0], 3.5, color, window);
    }
}

/// Rejilla, las dos escaleras y el día marcado (`_CumulativePagesPainter`).
fn pintar(limites: Bounds<Pixels>, datos: &(Vec<i64>, Vec<i64>), (tema, marcado, (paso, rayas)): Colores, window: &mut Window) {
    let marco = marco_dibujo(f32::from(limites.size.width), f32::from(limites.size.height));
    let (paginas, previas) = datos;
    let g = Geometria { origen: limites.origin, marco, n: paginas.len(), tope: (paso * rayas) as f32 };
    let (izquierda, arriba, derecha, abajo) = marco;
    for raya in 0..=rayas {
        let caja = Bounds::new(g.punto(izquierda, g.y(raya * paso)), size(px(derecha - izquierda), px(1.0)));
        window.paint_quad(fill(caja, con_alfa(tema.m3_divisor, 0.65)));
    }
    if !previas.is_empty() {
        serie(previas, (tema.m3_terciario, false), &g, window);
    }
    serie(paginas, (tema.m3_primario, true), &g, window);
    if let Some(dia) = marcado {
        window.paint_quad(fill(Bounds::new(g.punto(g.x(dia), arriba), size(px(1.0), px(abajo - arriba))), con_alfa(tema.m3_variante, 0.45)));
        if let Some(&v) = previas.get(dia) {
            circulo(g.punto(g.x(dia), g.y(v)), 3.5, tema.m3_terciario, window);
        }
        circulo(g.punto(g.x(dia), g.y(paginas.get(dia).copied().unwrap_or(0))), 4.0, tema.m3_primario, window);
    }
}

fn circulo(centro: Point<Pixels>, radio: f32, color: Rgba, window: &mut Window) {
    let caja = Bounds::new(point(centro.x - px(radio), centro.y - px(radio)), size(px(radio * 2.0), px(radio * 2.0)));
    window.paint_quad(fill(caja, color).corner_radii(px(radio)));
}

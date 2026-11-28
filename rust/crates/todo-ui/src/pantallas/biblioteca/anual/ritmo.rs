//! «Ritmo de lectura» (`ReadingRhythmChart`): páginas al día de cada semana
//! en una curva suave, coloreada por el libro que más se leyó esa semana.

use std::rc::Rc;

use chrono::{Datelike, NaiveDate};
use gpui_kit::{
    canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*, px, size, AnyElement, Bounds, ContentMask, Div, PathBuilder, Pixels, Point, Rgba,
    SharedString, Window,
};
use todo_aplicacion::biblioteca::anual::{self, Ritmo, Semana};
use todo_ui_kit::globo;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use super::super::ficha_ui::superficie;

const MESES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];
const CLAROS: [u32; 6] = [0xFF21_8477, 0xFFB9_6526, 0xFF76_58AA, 0xFF32_6E9C, 0xFF96_7019, 0xFFA6_4F73];
const OSCUROS: [u32; 6] = [0xFF70_C9B3, 0xFFEF_AC76, 0xFFBC_9DE9, 0xFF86_BCE8, 0xFFE3_C268, 0xFFE9_9AB9];
const ALTO_ROTULO: f32 = 11.0 * 1.45;

fn fecha(d: NaiveDate) -> String {
    format!("{} {}", d.day(), MESES[d.month0() as usize])
}

fn paginas(n: i64) -> String {
    format!("{} {}", anual::cantidad(n), if n == 1 { "página" } else { "páginas" })
}

/// Lo que dice el globo de una semana (`_detail`).
fn detalle(s: &Semana) -> String {
    let fechas = if s.dias == 1 { fecha(s.inicio) } else { format!("{} – {}", fecha(s.inicio), fecha(s.fin())) };
    let ritmo = anual::decimal(s.ritmo());
    let mut lineas = vec![format!("{fechas} · {ritmo} {}/día", if ritmo == "1" { "página" } else { "páginas" })];
    if s.libros.is_empty() {
        lineas.push("Sin páginas registradas".to_owned());
    }
    lineas.extend(s.libros.iter().map(|(_, titulo, n)| format!("{titulo} · {}", paginas(*n))));
    lineas.join("\n")
}

/// La gráfica dentro de su tarjeta; al menos 245 de alto (con scroll).
pub fn grafica(r: &Ritmo, ((_, alto), medida): ((f32, f32), &Medida), tema: &Tema, window: &mut Window) -> AnyElement {
    let vacio = r.paginas == 0;
    let resumen =
        (!vacio).then(|| Texto::pequeno(format!("{} · {} {}", paginas(r.paginas), r.libros, if r.libros == 1 { "libro" } else { "libros" }), tema.m3_variante));
    let cabecera = div()
        .flex()
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap_x(px(16.0))
        .gap_y(px(6.0))
        .child(Texto::titulo_medio("Ritmo de lectura", tema.m3_sobre_menu).peso(800))
        .children(resumen);
    let cuerpo = if vacio {
        div().flex_1().flex().items_center().justify_center().child(Texto::cuerpo("Aún no hay páginas registradas este año.", tema.m3_variante).centrado())
    } else {
        div().flex_1().min_h_0().pt(px(12.0)).child(trazado(r, medida, tema, window))
    };
    let tarjeta = div()
        .relative()
        .h(px(alto.max(245.0)))
        .pl(px(21.0))
        .pr(px(21.0))
        .pt(px(17.0))
        .pb(px(9.0))
        .flex()
        .flex_col()
        .rounded(px(16.0))
        .bg(superficie(tema))
        .child(borde_de_color(tema.m3_divisor, 16.0))
        .child(cabecera)
        .child(cuerpo);
    div().id("ritmo-anual").size_full().overflow_y_scroll().child(tarjeta).into_any_element()
}

/// Escala horizontal: del primer mes con lectura al siguiente del último.
struct Escala {
    inicio: NaiveDate,
    dias: f32,
    izquierda: f32,
    derecha: f32,
}

impl Escala {
    fn x(&self, d: NaiveDate, extra: f32) -> f32 {
        self.izquierda + (self.derecha - self.izquierda) * ((d - self.inicio).num_days() as f32 + extra) / self.dias
    }

    fn desde(&self, s: &Semana) -> f32 {
        self.x(s.inicio, 0.0).max(self.izquierda)
    }

    fn hasta(&self, s: &Semana) -> f32 {
        self.x(s.inicio, s.dias as f32).min(self.derecha)
    }
}

/// Un tramo de semanas seguidas con el mismo libro en cabeza.
struct Tramo {
    desde: f32,
    hasta: f32,
    color: Rgba,
    libro: bool,
}

/// Todo lo que se pinta a mano, ya en coordenadas del hueco.
struct Dibujo {
    rayas: Vec<f32>,
    izquierda: f32,
    derecha: f32,
    arriba: f32,
    abajo: f32,
    /// Punto de inicio, puntos de cada semana y punto final.
    curva: (Point<f32>, Vec<Point<f32>>, Point<f32>),
    tramos: Vec<Tramo>,
    /// Rayitas de los rótulos: x, y de arriba, y de abajo y color.
    guias: Vec<(f32, f32, f32, Rgba)>,
}

fn trazado(r: &Ritmo, medida: &Medida, tema: &Tema, window: &mut Window) -> Div {
    let tam = medida.limites().size;
    let (ancho, alto) = (f32::from(tam.width), f32::from(tam.height));
    let mut hueco = div().relative().size_full().child(medida.capa_viva());
    let semanas = r.semanas_del_tramo();
    if ancho < 100.0 || alto < 100.0 || semanas.is_empty() {
        return hueco;
    }
    let (inicio, fin) = r.tramo();
    let e = Escala { inicio, dias: (fin - inicio).num_days() as f32, izquierda: 38.0, derecha: ancho - 16.0 };
    let (arriba, abajo) = (48.0, alto - 44.0);
    let pico = semanas.iter().map(|s| s.ritmo()).fold(0.0, f64::max);
    let (paso, rayas) = anual::escala(pico, 4.0);
    let (hueco_ejes, lineas) = ejes(hueco, r, &e, ((arriba, abajo), (paso, rayas)), tema);
    hueco = hueco_ejes;
    let tope = (rayas * paso) as f32;
    let puntos: Vec<Point<f32>> =
        semanas.iter().map(|s| point(e.x(s.inicio, s.dias as f32 / 2.0), abajo - (abajo - arriba) * s.ritmo() as f32 / tope)).collect();
    let primera = semanas[0];
    let ultima = semanas[semanas.len() - 1];
    let curva = (point(e.x(primera.inicio, 0.0), puntos[0].y), puntos.clone(), point(e.x(ultima.inicio, ultima.dias as f32), puntos[puntos.len() - 1].y));
    let (tramos, nombres) = tramos(&semanas, &e, tema);
    let mut dibujo = Dibujo { rayas: lineas, izquierda: e.izquierda, derecha: e.derecha, arriba, abajo, curva, tramos, guias: Vec::new() };
    hueco = rotulos_libros(hueco, (nombres, &puntos), &mut dibujo, (tema, window));
    hueco = zonas(hueco, &semanas, &e, (arriba, abajo));
    let dibujo = Rc::new(dibujo);
    let divisor = tema.m3_divisor;
    let lienzo = canvas(|_, _, _| {}, move |limites, _, window, _| pintar(limites, &dibujo, divisor, window)).absolute().top_0().left_0().size_full();
    // El lienzo va debajo de los rótulos y de las zonas del globo.
    div().relative().size_full().child(lienzo).child(hueco)
}

/// Rótulos de las rayas, «Páginas/día» y los meses; devuelve la altura de
/// cada raya.
fn ejes(mut hueco: Div, r: &Ritmo, e: &Escala, ((arriba, abajo), (paso, rayas)): ((f32, f32), (i64, i64)), tema: &Tema) -> (Div, Vec<f32>) {
    let rotulo = |texto: String| Texto::pequeno(texto, tema.m3_variante).tam(11.0).una_linea();
    let mut lineas = Vec::new();
    for i in 0..=rayas {
        let y = abajo - (abajo - arriba) * i as f32 / rayas as f32;
        lineas.push(y);
        let texto = rotulo((i * paso).to_string()).a_la_derecha();
        hueco = hueco.child(div().absolute().left_0().w(px(e.izquierda - 8.0)).top(px(y - ALTO_ROTULO / 2.0)).child(texto));
    }
    hueco = hueco.child(div().absolute().left(px(e.izquierda)).top_0().child(rotulo("Páginas/día".to_owned())));
    let meses = r.ultimo_mes - r.primer_mes + 1;
    let cada = if e.derecha - e.izquierda < meses as f32 * 37.0 { 2 } else { 1 };
    for mes in (r.primer_mes..=r.ultimo_mes).step_by(cada) {
        let x = e.x(NaiveDate::from_ymd_opt(r.anio, mes, 1).unwrap_or(e.inicio), 0.0);
        hueco = hueco.child(div().absolute().left(px(x)).top(px(abajo + 22.0)).child(rotulo(MESES[mes as usize - 1].to_owned())));
    }
    (hueco, lineas)
}

/// Zonas invisibles de cada semana con su globo.
fn zonas(mut hueco: Div, semanas: &[&Semana], e: &Escala, (arriba, abajo): (f32, f32)) -> Div {
    for (n, s) in semanas.iter().enumerate() {
        let (desde, hasta) = (e.desde(s), e.hasta(s));
        let zona = div()
            .id(SharedString::from(format!("semana-ritmo-{n}")))
            .absolute()
            .left(px(desde))
            .top(px(arriba - 14.0))
            .w(px((hasta - desde).max(0.0)))
            .h(px(abajo - arriba + 32.0));
        hueco = hueco.child(zona.tooltip(globo::de(detalle(s))));
    }
    hueco
}

/// Rótulo pendiente de un libro: título, primera semana, semana siguiente a
/// la última y color.
type Nombre = (String, usize, usize, Rgba);

/// Los tramos con su color y, de los que tienen libro, el rótulo pendiente
/// (título, primera semana, semana siguiente a la última y color).
fn tramos(semanas: &[&Semana], e: &Escala, tema: &Tema) -> (Vec<Tramo>, Vec<Nombre>) {
    let paleta = if tema.oscuro { OSCUROS } else { CLAROS };
    let mut colores: Vec<String> = Vec::new();
    let (mut lista, mut nombres) = (Vec::new(), Vec::new());
    let mut inicio = 0;
    while inicio < semanas.len() {
        let libro = semanas[inicio].libros.first().map(|l| (l.0.clone(), l.1.clone()));
        let mut fin = inicio + 1;
        while fin < semanas.len() && semanas[fin].libros.first().map(|l| &l.0) == libro.as_ref().map(|l| &l.0) {
            fin += 1;
        }
        let color = match &libro {
            None => tema.m3_divisor,
            Some((id, _)) => {
                let i = colores.iter().position(|c| c == id).unwrap_or_else(|| {
                    colores.push(id.clone());
                    colores.len() - 1
                });
                argb(paleta[i % paleta.len()])
            }
        };
        lista.push(Tramo { desde: e.desde(semanas[inicio]), hasta: e.hasta(semanas[fin - 1]), color, libro: libro.is_some() });
        if let Some((_, titulo)) = libro {
            nombres.push((titulo, inicio, fin, color));
        }
        inicio = fin;
    }
    (lista, nombres)
}

/// Coloca los títulos encima de la curva sin que se pisen (los tramos más
/// largos primero) y apunta sus rayitas.
fn rotulos_libros(mut hueco: Div, (mut nombres, puntos): (Vec<Nombre>, &[Point<f32>]), d: &mut Dibujo, (tema, window): (&Tema, &mut Window)) -> Div {
    nombres.sort_by_key(|n| std::cmp::Reverse(n.2 - n.1));
    let mut ocupados: Vec<Bounds<f32>> = Vec::new();
    for (titulo, inicio, fin, color) in nombres {
        let mut ancla = puntos[(inicio + fin - 1) / 2];
        for p in &puntos[inicio..fin] {
            if p.y < ancla.y {
                ancla = *p;
            }
        }
        let texto = Texto::pequeno(titulo, tema.m3_sobre_menu).tam(11.0).peso(600).una_linea();
        let ancho = texto.ancho(Some(148f32.min(d.derecha - d.izquierda)), window);
        ancla.x = ancla.x.clamp(d.izquierda, d.derecha);
        let x = (ancla.x - ancho / 2.0).clamp(d.izquierda, (d.derecha - ancho).max(d.izquierda));
        let techo = puntos.iter().filter(|p| p.x >= x - 5.0 && p.x <= x + ancho + 5.0).map(|p| p.y).fold(ancla.y, f32::min);
        for distancia in [12.0, 28.0] {
            let y = techo - ALTO_ROTULO - distancia;
            let caja = Bounds::new(point(x, y), size(ancho, ALTO_ROTULO));
            if y < 16.0 || ocupados.iter().any(|o| o.intersects(&caja)) {
                continue;
            }
            hueco = hueco.child(div().absolute().left(px(x)).top(px(y)).w(px(ancho + 1.0)).child(texto.clone()));
            d.guias.push((ancla.x, y + ALTO_ROTULO + 2.0, ancla.y - 4.0, con_alfa(color, 0.55)));
            ocupados.push(Bounds::new(point(x - 4.0, y - 4.0), size(ancho + 8.0, ALTO_ROTULO + 8.0)));
            break;
        }
    }
    hueco
}

/// La curva suave (`cubicTo` con los controles en el punto medio).
fn camino(d: &Dibujo, origen: Point<Pixels>, mut c: PathBuilder, cerrar: bool) -> PathBuilder {
    let p = |q: Point<f32>| point(origen.x + px(q.x), origen.y + px(q.y));
    let (inicio, puntos, fin) = &d.curva;
    c.move_to(p(*inicio));
    c.line_to(p(puntos[0]));
    for par in puntos.windows(2) {
        let (a, b) = (par[0], par[1]);
        let medio = (a.x + b.x) / 2.0;
        c.cubic_bezier_to(p(b), p(point(medio, a.y)), p(point(medio, b.y)));
    }
    c.line_to(p(*fin));
    if cerrar {
        c.line_to(p(point(fin.x, d.abajo)));
        c.line_to(p(point(inicio.x, d.abajo)));
        c.close();
    }
    c
}

fn pintar(limites: Bounds<Pixels>, d: &Dibujo, divisor: Rgba, window: &mut Window) {
    let o = limites.origin;
    let caja = |x: f32, y: f32, w: f32, h: f32| Bounds::new(point(o.x + px(x), o.y + px(y)), size(px(w), px(h)));
    for &y in &d.rayas {
        window.paint_quad(fill(caja(d.izquierda, y, d.derecha - d.izquierda, 1.0), con_alfa(divisor, 0.55)));
    }
    for t in &d.tramos {
        let mascara = ContentMask { bounds: caja(t.desde, d.arriba - 2.0, t.hasta - t.desde, d.abajo - d.arriba + 4.0) };
        window.with_content_mask(Some(mascara), |window| {
            if let Ok(area) = camino(d, o, PathBuilder::fill(), true).build() {
                window.paint_path(
                    area,
                    linear_gradient(180.0, linear_color_stop(con_alfa(t.color, 0.35), 0.0), linear_color_stop(con_alfa(t.color, 0.025), 1.0)),
                );
            }
            if let Ok(linea) = camino(d, o, PathBuilder::stroke(px(2.2)), false).build() {
                window.paint_path(linea, t.color);
            }
        });
        if t.libro {
            window.paint_quad(fill(caja(t.desde, d.abajo + 10.0, t.hasta - t.desde, 4.0), t.color).corner_radii(px(2.0)));
        }
    }
    for &(x, y1, y2, color) in &d.guias {
        if y2 > y1 {
            window.paint_quad(fill(caja(x, y1, 1.0, y2 - y1), color));
        }
    }
}

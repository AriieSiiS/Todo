//! Vista de 360° con las fotos oficiales (`_MiniGiro`): arrastrar en
//! horizontal gira la figura, en vertical cambia la altura de la cámara y la
//! rueda acerca (de 1 a 3, sin mover).

use gpui_kit::{
    div, img, prelude::*, px, AnyElement, Context, CursorStyle, Div, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, ObjectFit, Pixels, Point,
    SharedString, Stateful, Window,
};
use todo_dominio::miniaturas::Giro as DatosGiro;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::visor::Visor;
use todo_ui_kit::{iconos as i, Tema};

use super::comun::{boton_cristal, escenario, hueco_imagen, ruta, BLANCO, TINTA_ORO};
use crate::datos::Datos;

const PASO_X: f32 = 14.0;
const PASO_Y: f32 = 45.0;
const RADIO: f32 = 24.0;

pub struct Giro {
    datos: Entity<Datos>,
    caja: String,
    titulo: &'static str,
    figura: usize,
    fila: usize,
    columna: usize,
    /// Arrastre acumulado que aún no llega a un paso.
    resto: (f32, f32),
    /// Última posición del ratón mientras se arrastra.
    raton: Option<Point<Pixels>>,
    visor: Visor,
    medida: Medida,
}

impl Giro {
    pub fn new(datos: Entity<Datos>, caja: String, titulo: &'static str, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, caja, titulo, figura: 0, fila: 0, columna: 0, resto: (0.0, 0.0), raton: None, visor: Visor::new(3.0, false), medida: Medida::default() }
    }

    fn giros(&self, cx: &Context<Self>) -> Vec<DatosGiro> {
        self.datos.read(cx).espacio.caja(&self.caja).map(|c| c.giros.clone()).unwrap_or_default()
    }

    fn arrastrar(&mut self, giro: &DatosGiro, dx: f32, dy: f32, cx: &mut Context<Self>) {
        self.resto.0 += dx;
        self.resto.1 += dy;
        let mut cambio = false;
        let columnas = giro.columnas();
        while self.resto.0.abs() >= PASO_X {
            // Hacia la derecha se ve la figura girar hacia la izquierda.
            self.columna = if self.resto.0 > 0.0 { (self.columna + columnas - 1) % columnas } else { (self.columna + 1) % columnas };
            self.resto.0 -= PASO_X * self.resto.0.signum();
            cambio = true;
        }
        while self.resto.1.abs() >= PASO_Y {
            self.fila = if self.resto.1 > 0.0 { (self.fila + 1).min(giro.filas() - 1) } else { self.fila.saturating_sub(1) };
            self.resto.1 -= PASO_Y * self.resto.1.signum();
            cambio = true;
        }
        if cambio {
            cx.notify();
        }
    }

    fn elegir_figura(&mut self, n: usize, giro: &DatosGiro, cx: &mut Context<Self>) {
        self.figura = n;
        self.fila = self.fila.min(giro.filas() - 1);
        self.columna %= giro.columnas();
        cx.notify();
    }
}

impl Render for Giro {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let giros = self.giros(cx);
        if giros.is_empty() {
            return div().size_full().rounded(px(RADIO)).overflow_hidden().child(hueco_imagen().rounded(px(RADIO))).into_any_element();
        }
        self.figura = self.figura.min(giros.len() - 1);
        let giro = giros[self.figura].clone();
        self.fila = self.fila.min(giro.filas() - 1);
        self.columna %= giro.columnas();
        // En modo oscuro, las fotos sin fondo si existen.
        let sin_fondo = tema.oscuro && ruta(&giro.foto(0, 0, "webp")).is_some();
        let tinta = if sin_fondo { BLANCO } else { TINTA_ORO };
        let (fondo, dibujo) = self.capas(&giro, sin_fondo);
        let arrastrando = self.raton.is_some();
        let vista = div()
            .id(SharedString::from(format!("giro-{}", self.titulo)))
            .relative()
            .size_full()
            .rounded(px(RADIO))
            .overflow_hidden()
            .cursor(if arrastrando { CursorStyle::ClosedHand } else { CursorStyle::OpenHand })
            .child(self.medida.capa())
            .children(fondo)
            .child(self.visor.dibujar(SharedString::from(format!("zoom-giro-{}", self.titulo)), dibujo))
            .child(cabecera(self, &giros, tinta, cx))
            .child(pie(&giro, self.fila, tinta));
        con_arrastre(vista, giro, cx).into_any_element()
    }
}

impl Giro {
    /// El fondo (escenario oscuro o blanco) y la foto del ángulo actual con
    /// los demás de esa altura precargados.
    fn capas(&self, giro: &DatosGiro, sin_fondo: bool) -> (Option<AnyElement>, Div) {
        let extension = if sin_fondo { "webp" } else { "jpg" };
        let marco = self.medida.limites();
        let (ancho, alto) = (f32::from(marco.size.width), f32::from(marco.size.height));
        let fondo = if sin_fondo {
            escenario(ancho, alto).map(|e| img(e).absolute().top_0().left_0().size_full().object_fit(ObjectFit::Fill).rounded(px(RADIO)).into_any_element())
        } else {
            Some(div().absolute().top_0().left_0().size_full().rounded(px(RADIO)).bg(BLANCO).into_any_element())
        };
        let foto = ruta(&giro.foto(self.fila, self.columna, extension))
            .map(|r| img(r).absolute().top_0().left_0().size_full().object_fit(ObjectFit::Contain).into_any_element());
        // Se cargan de antemano los ángulos de esta altura para que el giro
        // no espere a leer cada foto.
        let precarga = (0..giro.columnas())
            .filter(|c| *c != self.columna)
            .filter_map(|c| ruta(&giro.foto(self.fila, c, extension)))
            .map(|r| img(r).absolute().top_0().left_0().size(px(1.0)).opacity(0.0));
        let dibujo = div().size_full().pt(px(54.0)).pb(px(46.0)).px(px(20.0)).child(div().relative().size_full().children(foto).children(precarga));
        (fondo, dibujo)
    }
}

/// Arrastrar con el botón izquierdo gira la figura (y cambia de altura).
fn con_arrastre(vista: Stateful<Div>, giro: DatosGiro, cx: &mut Context<Giro>) -> Stateful<Div> {
    vista
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, ev: &MouseDownEvent, _, cx| {
                g.raton = Some(ev.position);
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(move |g, ev: &MouseMoveEvent, _, cx| {
            let Some(antes) = g.raton else { return };
            if ev.pressed_button != Some(MouseButton::Left) {
                g.raton = None;
                cx.notify();
                return;
            }
            g.raton = Some(ev.position);
            let (dx, dy) = (f32::from(ev.position.x - antes.x), f32::from(ev.position.y - antes.y));
            g.arrastrar(&giro, dx, dy, cx);
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|g, _, _, cx| {
                g.raton = None;
                cx.notify();
            }),
        )
}

/// Título, nombre del giro y un botón por figura.
fn cabecera(g: &Giro, giros: &[DatosGiro], tinta: gpui_kit::Rgba, cx: &mut Context<Giro>) -> Div {
    let titulo = div()
        .flex()
        .flex_col()
        .child(Texto::new(g.titulo, tinta).tam(17.0).peso(800).una_linea())
        .child(Texto::new(giros[g.figura].nombre.clone(), con_alfa(tinta, 0.6)).tam(12.5).una_linea());
    let botones = giros.iter().enumerate().map(|(n, giro)| {
        let giro = giro.clone();
        let id = SharedString::from(format!("figura-giro-{}-{n}", g.titulo));
        div().pl(px(6.0)).child(boton_cristal(id, i::PERSON_ROUNDED, format!("Figura {}", n + 1), n == g.figura).on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.elegir_figura(n, &giro, cx);
        })))
    });
    div().absolute().top(px(14.0)).left(px(16.0)).right(px(14.0)).flex().items_center().child(titulo).child(div().flex_1()).children(botones)
}

/// Cápsula con la ayuda y un punto por altura.
fn pie(giro: &DatosGiro, fila: usize, tinta: gpui_kit::Rgba) -> Div {
    let fondo = if tinta == BLANCO { con_alfa(BLANCO, 0.08) } else { con_alfa(gpui_kit::Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, 0.06) };
    let puntos = (0..giro.filas()).map(|f| div().ml(px(3.0)).size(px(7.0)).flex_none().rounded_full().bg(if f == fila { tinta } else { con_alfa(tinta, 0.2) }));
    let capsula = div()
        .flex()
        .items_center()
        .min_w_0()
        .px(px(12.0))
        .py(px(6.0))
        .rounded_full()
        .bg(fondo)
        .child(Icono::new(i::THREESIXTY_ROUNDED, con_alfa(tinta, 0.6)).tam(16.0))
        .child(div().w(px(6.0)))
        .child(
            div()
                .min_w_0()
                .child(Texto::new("Arrastra para girar · arriba y abajo cambia la altura · rueda para acercar", con_alfa(tinta, 0.6)).tam(12.0).una_linea()),
        )
        .child(div().w(px(10.0)))
        .children(puntos);
    div().absolute().left_0().right_0().bottom(px(12.0)).px(px(16.0)).flex().justify_center().child(capsula)
}

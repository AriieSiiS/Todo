//! Rejilla de tarjetas que se ordenan arrastrándolas (`_AnimatedCatalogGrid`).
//!
//! Las tarjetas tienen alto fijo y van en columnas con 12 px de separación.
//! Al arrastrar el asa (en cuanto el ratón se mueve), la tarjeta queda casi
//! transparente en su sitio, una copia con elevación 8 sigue al ratón y las
//! demás se apartan con una animación de 220 ms. Cerca del borde de arriba o
//! de abajo la rejilla se desplaza sola. Soltar fuera la deja como estaba.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui_kit::{
    anchored, canvas, deferred, div, point, prelude::*, px, AnyElement, Context, DispatchPhase, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, ScrollHandle, Window,
};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::sombra::elevacion_8;

const SEPARACION: f32 = 12.0;
const DURACION: Duration = Duration::from_millis(220);
/// `kPrecisePointerHitSlop`.
const HOLGURA: f32 = 1.0;
/// Franja de los bordes que desplaza la rejilla y velocidad máxima (px/s).
const FRANJA: f32 = 48.0;
const VELOCIDAD: f32 = 550.0;
/// Encima de la página y de sus menús, debajo de los diálogos.
const PRIORIDAD: usize = 15;

/// Página que tiene una rejilla ordenable.
pub trait ConRejilla: Sized + 'static {
    fn rejilla(&mut self) -> &mut Rejilla;
    /// Se soltó dentro de la rejilla: el orden nuevo de todas las tarjetas.
    fn ordenar(&mut self, ids: Vec<String>, cx: &mut Context<Self>);
    /// Empieza un arrastre (`onDragStarted`).
    fn al_empezar(&mut self, _id: &str, _cx: &mut Context<Self>) {}
}

struct Arrastre {
    id: String,
    activo: bool,
    inicio: Point<Pixels>,
    puntero: Point<Pixels>,
    /// Dónde se cogió la tarjeta, desde su esquina.
    ancla: Point<Pixels>,
}

#[derive(Clone, Copy)]
struct Movimiento {
    desde: Point<f32>,
    hasta: Point<f32>,
    inicio: Instant,
}

impl Movimiento {
    fn ahora(&self, ahora: Instant) -> (Point<f32>, bool) {
        let t = (ahora - self.inicio).as_secs_f32() / DURACION.as_secs_f32();
        if t >= 1.0 {
            return (self.hasta, false);
        }
        // `Curves.easeOutCubic`.
        let k = 1.0 - (1.0 - t).powi(3);
        let p = point(self.desde.x + (self.hasta.x - self.desde.x) * k, self.desde.y + (self.hasta.y - self.desde.y) * k);
        (p, true)
    }
}

pub struct Rejilla {
    columnas: usize,
    alto: f32,
    margen_derecho: f32,
    borrador: Vec<String>,
    arrastre: Option<Arrastre>,
    pub desplazamiento: ScrollHandle,
    vista: Medida,
    pila: Medida,
    ancho_tarjeta: f32,
    movimientos: HashMap<String, Movimiento>,
    velocidad: f32,
    ultimo_paso: Option<Instant>,
    /// `groupKey`: las primeras `grupo` tarjetas forman un grupo y el resto
    /// otro; una tarjeta no sale del suyo. Cero si no hay grupos.
    grupo: usize,
}

impl Rejilla {
    pub fn new(columnas: usize, alto: f32, margen_derecho: f32) -> Self {
        Self {
            columnas,
            alto,
            margen_derecho,
            borrador: Vec::new(),
            arrastre: None,
            desplazamiento: ScrollHandle::new(),
            vista: Medida::default(),
            pila: Medida::default(),
            ancho_tarjeta: 0.0,
            movimientos: HashMap::new(),
            velocidad: 0.0,
            ultimo_paso: None,
            grupo: 0,
        }
    }

    /// Id de la tarjeta que flota (para que la página dibuje su copia).
    pub fn flotante(&self) -> Option<&str> {
        self.arrastre.as_ref().filter(|a| a.activo).map(|a| a.id.as_str())
    }

    /// Cuántas tarjetas forman el primer grupo (ver `grupo`).
    pub fn poner_grupo(&mut self, primeras: usize) {
        if self.arrastre.is_none() {
            self.grupo = primeras;
        }
    }

    /// Orden con el que se dibuja: el borrador mientras se arrastra.
    pub fn orden(&mut self, ids: &[String]) -> Vec<String> {
        let mismo_grupo = self.borrador.len() == ids.len() && ids.iter().all(|id| self.borrador.contains(id));
        if self.arrastre.is_none() || !mismo_grupo {
            if self.arrastre.is_some() {
                self.arrastre = None;
            }
            self.borrador = ids.to_vec();
        }
        self.borrador.clone()
    }

    /// Dónde va ahora la tarjeta `id` (y si aún se mueve): si su destino
    /// cambió, empieza a moverse desde donde esté.
    fn colocar(&mut self, indice: usize, id: &str, ahora: Instant) -> (Point<f32>, bool) {
        let destino = self.sitio(indice);
        let movimiento = self.movimientos.entry(id.to_owned()).or_insert(Movimiento { desde: destino, hasta: destino, inicio: ahora });
        if movimiento.hasta != destino {
            let (actual, _) = movimiento.ahora(ahora);
            *movimiento = Movimiento { desde: actual, hasta: destino, inicio: ahora };
        }
        movimiento.ahora(ahora)
    }

    fn sitio(&self, indice: usize) -> Point<f32> {
        let (fila, columna) = (indice / self.columnas, indice % self.columnas);
        point(columna as f32 * (self.ancho_tarjeta + SEPARACION), fila as f32 * (self.alto + SEPARACION))
    }

    /// `_updateDestination`: la tarjeta pasa a la casilla bajo el ratón.
    fn actualizar_destino(&mut self) {
        let Some(a) = &self.arrastre else { return };
        let Some(origen) = self.borrador.iter().position(|id| *id == a.id) else {
            return;
        };
        let pila = self.pila.limites();
        let x = f32::from(a.puntero.x - pila.origin.x);
        let y = f32::from(a.puntero.y - pila.origin.y);
        let columna = ((x / (self.ancho_tarjeta + SEPARACION)).floor().max(0.0) as usize).min(self.columnas - 1);
        let fila = (y / (self.alto + SEPARACION)).floor().max(0.0) as usize;
        let (primera, ultima) = match self.grupo {
            0 => (0, self.borrador.len() - 1),
            g if origen < g => (0, g - 1),
            g => (g, self.borrador.len() - 1),
        };
        let destino = (fila * self.columnas + columna).clamp(primera, ultima.max(primera));
        if destino != origen {
            let id = self.borrador.remove(origen);
            self.borrador.insert(destino, id);
        }
    }

    /// `_updatePointer`: velocidad del desplazamiento solo según la franja.
    fn calcular_velocidad(&mut self) {
        let Some(a) = &self.arrastre else { return };
        let vista = self.vista.limites();
        let y = f32::from(a.puntero.y - vista.origin.y);
        let alto = f32::from(vista.size.height);
        self.velocidad = if y < FRANJA {
            -VELOCIDAD * ((FRANJA - y) / FRANJA).clamp(0.0, 1.0)
        } else if y > alto - FRANJA {
            VELOCIDAD * ((y - alto + FRANJA) / FRANJA).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.velocidad == 0.0 {
            self.ultimo_paso = None;
        }
    }

    /// `_scrollDuringDrag`: un paso de desplazamiento por fotograma.
    fn desplazar(&mut self, window: &mut Window) {
        if self.velocidad == 0.0 || self.flotante().is_none() {
            return;
        }
        let ahora = Instant::now();
        let segundos = self.ultimo_paso.map_or(0.0, |u| (ahora - u).as_secs_f32().clamp(0.0, 0.05));
        self.ultimo_paso = Some(ahora);
        let actual = -f32::from(self.desplazamiento.offset().y);
        let maximo = f32::from(self.desplazamiento.max_offset().y);
        let siguiente = (actual + self.velocidad * segundos).clamp(0.0, maximo);
        if siguiente == actual && segundos > 0.0 {
            self.velocidad = 0.0;
            return;
        }
        let x = self.desplazamiento.offset().x;
        self.desplazamiento.set_offset(point(x, px(-siguiente)));
        self.actualizar_destino();
        window.request_animation_frame();
    }

    /// Dibuja la rejilla con las tarjetas ya hechas (en el orden de `orden`)
    /// y, debajo, el pie si lo hay.
    pub fn dibujar(&mut self, tarjetas: Vec<(String, AnyElement)>, pie: Option<AnyElement>, window: &mut Window) -> AnyElement {
        let ancho = f32::from(self.vista.limites().size.width) - self.margen_derecho;
        let ancho_tarjeta = ((ancho - (self.columnas - 1) as f32 * SEPARACION) / self.columnas as f32).max(0.0);
        if (ancho_tarjeta - self.ancho_tarjeta).abs() > 0.1 {
            // Primer dibujo o ventana nueva: sin animar, y otra pasada ya con la medida.
            self.ancho_tarjeta = ancho_tarjeta;
            self.movimientos.clear();
            // `refresh` no hace nada mientras se dibuja: se pide al acabar.
            window.on_next_frame(|window, _| window.refresh());
        }
        self.desplazar(window);
        let (pila, animando) = self.colocar_todas(tarjetas);
        if animando {
            window.request_animation_frame();
        }
        let contenido = div()
            .pr(px(self.margen_derecho))
            .pb(px(4.0))
            .flex()
            .flex_col()
            .child(pila)
            .when_some(pie, |d, pie| d.child(div().h(px(14.0)).flex_none()).child(pie));
        div()
            .relative()
            .size_full()
            .child(div().id("rejilla").size_full().overflow_y_scroll().track_scroll(&self.desplazamiento).child(contenido))
            .child(self.vista.capa_viva())
            .into_any_element()
    }

    /// Coloca cada tarjeta en su sitio (animando si se mueve); dice si sigue alguna animación.
    fn colocar_todas(&mut self, tarjetas: Vec<(String, AnyElement)>) -> (Div, bool) {
        let ahora = Instant::now();
        let mut animando = false;
        let filas = tarjetas.len().div_ceil(self.columnas);
        let alto_pila = (filas as f32 * (self.alto + SEPARACION) - SEPARACION).max(0.0);
        let mut pila = div().relative().w_full().h(px(alto_pila)).child(self.pila.capa());
        let flotante = self.flotante().map(str::to_owned);
        for (indice, (id, tarjeta)) in tarjetas.into_iter().enumerate() {
            let (sitio, sigue) = self.colocar(indice, &id, ahora);
            animando |= sigue;
            let casilla = div()
                .absolute()
                .left(px(sitio.x))
                .top(px(sitio.y))
                .w(px(self.ancho_tarjeta))
                .h(px(self.alto))
                .when(flotante.as_deref() == Some(id.as_str()), |d| d.opacity(0.18))
                .child(tarjeta);
            pila = pila.child(casilla);
        }
        (pila, animando)
    }

    /// Copia que sigue al ratón (`feedback`): Material de elevación 8 y radio 18.
    pub fn copia(&self, tarjeta: AnyElement) -> Option<AnyElement> {
        let a = self.arrastre.as_ref().filter(|a| a.activo)?;
        let esquina = a.puntero - a.ancla;
        let copia =
            div().absolute().left(esquina.x).top(esquina.y).w(px(self.ancho_tarjeta)).h(px(self.alto)).rounded(px(18.0)).shadow(elevacion_8()).child(tarjeta);
        Some(copia.into_any_element())
    }
}

/// Asa de una tarjeta: al pulsarla se prepara el arrastre.
pub fn asa<P: ConRejilla>(id: &str, contenido: impl IntoElement, cx: &Context<P>) -> impl IntoElement {
    let id = id.to_owned();
    div().child(contenido).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |p: &mut P, e: &MouseDownEvent, _, cx| {
            let r = p.rejilla();
            let Some(indice) = r.borrador.iter().position(|x| *x == id) else {
                return;
            };
            let pila = r.pila.limites();
            let sitio = r.sitio(indice);
            let esquina = point(pila.origin.x + px(sitio.x), pila.origin.y + px(sitio.y));
            r.arrastre = Some(Arrastre { id: id.clone(), activo: false, inicio: e.position, puntero: e.position, ancla: e.position - esquina });
            cx.notify();
        }),
    )
}

/// Capa del arrastre: escucha el ratón en toda la ventana y dibuja la copia.
pub fn capa<P: ConRejilla>(copia: Option<AnyElement>, activa: bool, cx: &Context<P>) -> Option<AnyElement> {
    if !activa {
        return None;
    }
    let pagina = cx.weak_entity();
    let oyente = canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let movida = pagina.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, fase, _, cx| {
                if fase == DispatchPhase::Bubble {
                    let _ = movida.update(cx, |p, cx| mover(p, e, cx));
                }
            });
            let soltada = pagina.clone();
            window.on_mouse_event(move |e: &MouseUpEvent, fase, _, cx| {
                if fase == DispatchPhase::Bubble && e.button == MouseButton::Left {
                    let _ = soltada.update(cx, |p, cx| soltar(p, cx));
                }
            });
        },
    )
    .size(px(1.0));
    let capa = div().child(oyente).children(copia);
    Some(deferred(anchored().position(point(px(0.0), px(0.0))).child(capa)).with_priority(PRIORIDAD).into_any_element())
}

/// ¿Hay algo pulsado en un asa? (la página dibuja la capa solo entonces).
pub fn pulsada<P: ConRejilla>(p: &mut P) -> bool {
    p.rejilla().arrastre.is_some()
}

fn mover<P: ConRejilla>(p: &mut P, e: &MouseMoveEvent, cx: &mut Context<P>) {
    if e.pressed_button != Some(MouseButton::Left) {
        soltar(p, cx);
        return;
    }
    let r = p.rejilla();
    let Some(a) = r.arrastre.as_mut() else { return };
    a.puntero = e.position;
    let empieza = !a.activo && {
        let d = e.position - a.inicio;
        let (dx, dy) = (f32::from(d.x), f32::from(d.y));
        (dx * dx + dy * dy).sqrt() > HOLGURA
    };
    if empieza {
        a.activo = true;
        let id = a.id.clone();
        p.al_empezar(&id, cx);
    }
    let r = p.rejilla();
    if r.flotante().is_some() {
        r.actualizar_destino();
        r.calcular_velocidad();
        cx.notify();
    }
}

fn soltar<P: ConRejilla>(p: &mut P, cx: &mut Context<P>) {
    let r = p.rejilla();
    let Some(a) = r.arrastre.take() else { return };
    r.velocidad = 0.0;
    r.ultimo_paso = None;
    cx.notify();
    if !a.activo {
        return;
    }
    // `DragTarget`: solo cuenta si se suelta sobre la rejilla.
    if r.vista.limites().contains(&a.puntero) {
        let ids = r.borrador.clone();
        p.ordenar(ids, cx);
    } else {
        r.borrador.clear();
    }
}

//! Lista vertical que se ordena arrastrando un asa (`SliverReorderableList`
//! con `ReorderableDragStartListener`).
//!
//! Al pulsar el asa y mover el ratón más de 1 px, la entrada sale de la
//! lista: en su sitio queda un hueco de su alto y una copia la sigue en
//! vertical. Las demás se apartan en 250 ms (`easeInOut`) para dejar el hueco
//! donde caería. Al soltar, la copia vuelve en 250 ms (`easeOut`) a su sitio
//! nuevo y entonces se aplica el orden.
//! Diferencia: la copia no crece al 102 % (GPUI no escala elementos).

use std::time::{Duration, Instant};

use gpui_kit::{
    anchored, canvas, deferred, div, point, prelude::*, px, AnyElement, Context, CursorStyle, DispatchPhase, Div, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Window,
};
use todo_ui_kit::menu::Medida;

const DURACION: Duration = Duration::from_millis(250);
/// `kPrecisePointerHitSlop`.
const HOLGURA: f32 = 1.0;
/// Encima de la página y de sus menús, debajo de los diálogos.
const PRIORIDAD: usize = 15;

/// Vista que tiene una lista ordenable.
pub trait ConLista: Sized + 'static {
    fn lista(&mut self) -> &mut ListaOrdenable;
    /// `onReorder`: `hasta` cuenta la entrada aún en su sitio.
    fn ordenar(&mut self, desde: usize, hasta: usize, cx: &mut Context<Self>);
    /// Con varias listas (p. ej. «Fijadas» y «Todas»), la que se arrastra
    /// pasa a ser la que devuelve `lista`.
    fn elegir_lista(&mut self, _cual: usize) {}
}

fn progreso(inicio: Instant, ahora: Instant) -> f32 {
    ((ahora - inicio).as_secs_f32() / DURACION.as_secs_f32()).min(1.0)
}

fn ease_in_out(t: f32) -> f32 {
    // `Curves.easeInOut` = Cubic(0.42, 0, 0.58, 1).
    cubica(0.42, 0.0, 0.58, 1.0, t)
}

fn ease_out(t: f32) -> f32 {
    // `Curves.easeOut` = Cubic(0.0, 0, 0.58, 1).
    cubica(0.0, 0.0, 0.58, 1.0, t)
}

/// Curva de Bézier cúbica como `Cubic.transform` de Flutter.
fn cubica(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let punto = |p1: f32, p2: f32, m: f32| 3.0 * p1 * (1.0 - m) * (1.0 - m) * m + 3.0 * p2 * (1.0 - m) * m * m + m * m * m;
    let (mut inicio, mut fin) = (0.0_f32, 1.0_f32);
    loop {
        let medio = (inicio + fin) / 2.0;
        let x = punto(a, c, medio);
        if (t - x).abs() < 0.0001 || fin - inicio < 0.00001 {
            return punto(b, d, medio);
        }
        if x < t {
            inicio = medio;
        } else {
            fin = medio;
        }
    }
}

/// Desplazamiento vertical de una entrada para dejar el hueco.
#[derive(Clone, Copy, Default)]
struct Desvio {
    desde: f32,
    hasta: f32,
    inicio: Option<Instant>,
}

impl Desvio {
    fn ahora(&self, ahora: Instant) -> (f32, bool) {
        let Some(inicio) = self.inicio else {
            return (self.hasta, false);
        };
        let t = progreso(inicio, ahora);
        (self.desde + (self.hasta - self.desde) * ease_in_out(t), t < 1.0)
    }

    fn ir_a(&mut self, hasta: f32, ahora: Instant) {
        if hasta != self.hasta {
            self.desde = self.ahora(ahora).0;
            self.hasta = hasta;
            self.inicio = Some(ahora);
        }
    }
}

struct Soltada {
    inicio: Instant,
    /// Valor de la animación de la copia al soltar (vuelve de ahí a 0).
    valor: f32,
    destino: f32,
}

struct Arrastre {
    indice: usize,
    activo: bool,
    inicio: Point<Pixels>,
    raton: f32,
    /// Del borde de arriba de la entrada al ratón (`dragOffset`).
    ancla: f32,
    izquierda: f32,
    ancho: f32,
    /// Arriba y alto de cada entrada al empezar.
    sitios: Vec<(f32, f32)>,
    hueco: usize,
    empezo: Instant,
    soltada: Option<Soltada>,
}

impl Arrastre {
    fn alto(&self) -> f32 {
        self.sitios[self.indice].1
    }

    /// `targetGeometry`: arriba y alto con el desvío final.
    fn sitio(&self, i: usize, desvios: &[Desvio]) -> (f32, f32) {
        let (arriba, alto) = self.sitios[i];
        let desvio = if i == self.indice { 0.0 } else { desvios[i].hasta };
        (arriba + desvio, alto)
    }

    fn arriba_copia(&self, ahora: Instant) -> f32 {
        let arriba = self.raton - self.ancla;
        let Some(s) = &self.soltada else {
            return arriba;
        };
        let valor = (s.valor - (ahora - s.inicio).as_secs_f32() / DURACION.as_secs_f32()).max(0.0);
        s.destino + (arriba - s.destino) * ease_out(valor)
    }

    /// `_dragUpdateItems`, sin la variante invertida.
    fn hueco_nuevo(&self, desvios: &[Desvio]) -> usize {
        let inicio = self.raton - self.ancla;
        let fin = inicio + self.alto();
        let mut nuevo = self.hueco;
        for i in 0..self.sitios.len() {
            let (arriba, alto) = self.sitio(i, desvios);
            let (abajo, medio) = (arriba + alto, arriba + alto / 2.0);
            if i == self.indice {
                if medio <= fin && fin <= abajo {
                    nuevo = self.indice;
                }
            } else if arriba <= inicio && inicio <= medio {
                return i;
            } else if medio <= fin && fin <= abajo {
                return i + 1;
            } else if abajo < inicio && nuevo < i + 1 {
                nuevo = i + 1;
            } else if fin < arriba && nuevo > i {
                nuevo = i;
            }
        }
        nuevo
    }

    /// `updateForGap`: cuánto se aparta la entrada `i`.
    fn desvio(&self, i: usize) -> f32 {
        let (arrastrada, hueco, alto) = (self.indice, self.hueco, self.alto());
        if hueco < arrastrada && i < arrastrada && i >= hueco {
            alto
        } else if hueco > arrastrada && i > arrastrada && i < hueco {
            -alto
        } else {
            0.0
        }
    }

    /// `_dragEnd`: dónde acaba la copia.
    fn destino(&self, desvios: &[Desvio]) -> f32 {
        let (indice, hueco) = (self.indice, self.hueco);
        if hueco == indice + 1 {
            self.sitio(indice, desvios).0
        } else if hueco == indice {
            self.sitio(hueco, desvios).0
        } else if hueco == 0 {
            self.sitio(0, desvios).0 - self.alto()
        } else {
            let (arriba, alto) = self.sitio(hueco - 1, desvios);
            arriba + alto
        }
    }
}

#[derive(Default)]
pub struct ListaOrdenable {
    medidas: Vec<Medida>,
    desvios: Vec<Desvio>,
    arrastre: Option<Arrastre>,
}

impl ListaOrdenable {
    /// Índice de la entrada que flota, para dibujar su copia.
    pub fn flotante(&self) -> Option<usize> {
        self.arrastre.as_ref().filter(|a| a.activo).map(|a| a.indice)
    }

    /// Dibuja las entradas en columna, cada una con su desvío.
    pub fn dibujar(&mut self, entradas: Vec<AnyElement>, window: &mut Window) -> Div {
        let n = entradas.len();
        if self.medidas.len() != n {
            self.medidas = (0..n).map(|_| Medida::default()).collect();
            self.desvios = vec![Desvio::default(); n];
            self.arrastre = None;
        }
        let ahora = Instant::now();
        let mut animando = self.arrastre.as_ref().is_some_and(|a| a.soltada.is_some());
        let flotante = self.flotante();
        let mut columna = div().flex().flex_col();
        for (i, entrada) in entradas.into_iter().enumerate() {
            if flotante == Some(i) {
                let alto = self.arrastre.as_ref().map_or(0.0, Arrastre::alto);
                columna = columna.child(div().flex_none().h(px(alto)));
                continue;
            }
            let (desvio, sigue) = self.desvios[i].ahora(ahora);
            animando |= sigue;
            columna = columna.child(div().relative().top(px(desvio)).child(entrada).child(self.medidas[i].capa()));
        }
        if animando {
            window.request_animation_frame();
        }
        columna
    }

    /// Copia que sigue al ratón (`proxyDecorator`: sin sombra y con la mano cerrada).
    pub fn copia(&self, entrada: AnyElement) -> Option<AnyElement> {
        let a = self.arrastre.as_ref().filter(|a| a.activo)?;
        let copia = div()
            .absolute()
            .left(px(a.izquierda))
            .top(px(a.arriba_copia(Instant::now())))
            .w(px(a.ancho))
            .child(entrada)
            // Como `AbsorbPointer`: nada se resalta debajo ni dentro.
            .child(div().absolute().inset_0().occlude().cursor(CursorStyle::ClosedHand));
        Some(copia.into_any_element())
    }

    fn empezar(&mut self) {
        let Some(a) = self.arrastre.as_mut() else {
            return;
        };
        a.sitios = self
            .medidas
            .iter()
            .map(|m| {
                let b = m.limites();
                (f32::from(b.top()), f32::from(b.size.height))
            })
            .collect();
        let propia = self.medidas[a.indice].limites();
        a.izquierda = f32::from(propia.left());
        a.ancho = f32::from(propia.size.width);
        a.ancla = f32::from(a.inicio.y) - a.sitios[a.indice].0;
        a.hueco = a.indice;
        a.empezo = Instant::now();
        a.activo = true;
        self.desvios.fill(Desvio::default());
    }

    fn actualizar_hueco(&mut self) {
        let Some(a) = self.arrastre.as_mut() else {
            return;
        };
        let nuevo = a.hueco_nuevo(&self.desvios);
        if nuevo == a.hueco {
            return;
        }
        a.hueco = nuevo;
        let ahora = Instant::now();
        for (i, desvio) in self.desvios.iter_mut().enumerate() {
            if i != a.indice {
                desvio.ir_a(a.desvio(i), ahora);
            }
        }
    }
}

/// Asa de una entrada: al pulsarla se prepara el arrastre.
pub fn asa<P: ConLista>(indice: usize, contenido: impl IntoElement, cx: &Context<P>) -> impl IntoElement {
    asa_de(0, indice, contenido, cx)
}

/// Asa de una entrada de la lista `cual` (ver `ConLista::elegir_lista`).
pub fn asa_de<P: ConLista>(cual: usize, indice: usize, contenido: impl IntoElement, cx: &Context<P>) -> impl IntoElement {
    div().cursor(CursorStyle::OpenHand).child(contenido).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |p: &mut P, e: &MouseDownEvent, _, cx| {
            if p.lista().arrastre.is_some() {
                return;
            }
            p.elegir_lista(cual);
            let lista = p.lista();
            if lista.arrastre.is_some() || indice >= lista.medidas.len() {
                return;
            }
            lista.arrastre = Some(Arrastre {
                indice,
                activo: false,
                inicio: e.position,
                raton: f32::from(e.position.y),
                ancla: 0.0,
                izquierda: 0.0,
                ancho: 0.0,
                sitios: Vec::new(),
                hueco: indice,
                empezo: Instant::now(),
                soltada: None,
            });
            cx.notify();
        }),
    )
}

/// Capa del arrastre: escucha el ratón en toda la ventana y dibuja la copia.
pub fn capa<P: ConLista>(p: &mut P, copia: Option<AnyElement>, cx: &Context<P>) -> Option<AnyElement> {
    p.lista().arrastre.as_ref()?;
    let vista = cx.weak_entity();
    let oyente = canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let movida = vista.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, fase, _, cx| {
                if fase == DispatchPhase::Bubble {
                    let _ = movida.update(cx, |p, cx| mover(p, e, cx));
                }
            });
            let soltada = vista.clone();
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

fn mover<P: ConLista>(p: &mut P, e: &MouseMoveEvent, cx: &mut Context<P>) {
    if e.pressed_button != Some(MouseButton::Left) {
        soltar(p, cx);
        return;
    }
    let lista = p.lista();
    let Some(a) = lista.arrastre.as_mut().filter(|a| a.soltada.is_none()) else {
        return;
    };
    a.raton = f32::from(e.position.y);
    if !a.activo {
        let d = e.position - a.inicio;
        let (dx, dy) = (f32::from(d.x), f32::from(d.y));
        if (dx * dx + dy * dy).sqrt() <= HOLGURA {
            return;
        }
        lista.empezar();
    }
    lista.actualizar_hueco();
    cx.notify();
}

fn soltar<P: ConLista>(p: &mut P, cx: &mut Context<P>) {
    let lista = p.lista();
    let Some(a) = lista.arrastre.as_mut() else {
        return;
    };
    if a.soltada.is_some() {
        return;
    }
    if !a.activo {
        lista.arrastre = None;
        cx.notify();
        return;
    }
    let ahora = Instant::now();
    let valor = progreso(a.empezo, ahora);
    a.soltada = Some(Soltada { inicio: ahora, valor, destino: a.destino(&lista.desvios) });
    cx.notify();
    cx.spawn(async move |vista, cx| {
        cx.background_executor().timer(DURACION.mul_f32(valor)).await;
        let _ = vista.update(cx, |p, cx| terminar(p, cx));
    })
    .detach();
}

/// `_dropCompleted`: la copia ya llegó; se aplica el orden.
fn terminar<P: ConLista>(p: &mut P, cx: &mut Context<P>) {
    let lista = p.lista();
    let Some(a) = lista.arrastre.take() else {
        return;
    };
    lista.desvios.fill(Desvio::default());
    cx.notify();
    // Soltar en su sitio (o justo debajo, que es lo mismo) no cambia nada.
    if a.hueco != a.indice && a.hueco != a.indice + 1 {
        p.ordenar(a.indice, a.hueco, cx);
    }
}

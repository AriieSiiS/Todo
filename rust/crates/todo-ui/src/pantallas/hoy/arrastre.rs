//! Arrastrar tareas por el asa para ordenarlas (`ReorderableListView` con
//! `ReorderableDragStartListener` en `drag_indicator`).
//!
//! Al pulsar el asa se apuntan la posición y el alto de cada bloque (fila y
//! divisor). El arrastre empieza al mover el ratón más de 1 px, como en
//! Flutter; si no se mueve, la pulsación queda como un clic en la fila.
//! Mientras dura, la fila flota con elevación 6 siguiendo al ratón en
//! vertical y en la lista queda un hueco donde caería. Al soltarla en otro
//! sitio, el orden de Hoy pasa a manual con el orden nuevo.

use std::cell::RefCell;

use gpui_kit::{
    anchored, canvas, deferred, div, point, prelude::*, px, AnyElement, Context, DispatchPhase, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point,
};
use todo_dominio::enumerados::OrdenHoy;
use todo_dominio::tarea::Tarea;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::sombra::elevacion_6;
use todo_ui_kit::superficie::divisor;

use super::{fila, PantallaHoy, Vista};

/// Encima de los menús de la pantalla y debajo del editor.
const PRIORIDAD: usize = 15;
/// `kPrecisePointerHitSlop`: lo que hay que mover el ratón para empezar.
const HOLGURA: f32 = 1.0;

/// Bloques medidos en el último dibujo, en el orden de la lista.
#[derive(Default)]
pub(super) struct Medidas(RefCell<Vec<(String, Medida)>>);

impl Medidas {
    pub fn vaciar(&self) {
        self.0.borrow_mut().clear();
    }

    /// Capa que mide el bloque de una tarea; va dentro del bloque, que es relativo.
    pub fn medir(&self, id: &str) -> impl IntoElement {
        let medida = Medida::default();
        let capa = medida.capa();
        self.0.borrow_mut().push((id.to_owned(), medida));
        capa
    }
}

struct Bloque {
    id: String,
    arriba: f32,
    alto: f32,
}

pub(super) struct Arrastre {
    pub id: String,
    activo: bool,
    inicio: Point<Pixels>,
    raton: f32,
    bloques: Vec<Bloque>,
    izquierda: f32,
    ancho: f32,
}

impl Arrastre {
    fn nuevo(id: &str, inicio: Point<Pixels>, medidas: &Medidas) -> Option<Self> {
        let medidas = medidas.0.borrow();
        let (_, propia) = medidas.iter().find(|(otro, _)| otro == id)?;
        let limites = propia.limites();
        let bloques = medidas
            .iter()
            .map(|(id, m)| {
                let b = m.limites();
                Bloque { id: id.clone(), arriba: f32::from(b.top()), alto: f32::from(b.size.height) }
            })
            .collect();
        Some(Self {
            id: id.to_owned(),
            activo: false,
            inicio,
            raton: f32::from(inicio.y),
            bloques,
            izquierda: f32::from(limites.left()),
            ancho: f32::from(limites.size.width),
        })
    }

    fn mover(&mut self, raton: Point<Pixels>) {
        self.raton = f32::from(raton.y);
        let (dx, dy) = (f32::from(raton.x - self.inicio.x), f32::from(raton.y - self.inicio.y));
        if (dx * dx + dy * dy).sqrt() > HOLGURA {
            self.activo = true;
        }
    }

    fn propio(&self) -> &Bloque {
        self.bloques.iter().find(|b| b.id == self.id).unwrap_or(&self.bloques[0])
    }

    /// Hueco en la lista mientras dura el arrastre: dónde y de qué alto.
    pub fn hueco(&self) -> Option<(usize, f32)> {
        self.activo.then(|| (self.destino(), self.propio().alto))
    }

    pub fn arrastrando(&self, id: &str) -> bool {
        self.activo && self.id == id
    }

    fn arriba(&self) -> f32 {
        self.propio().arriba + self.raton - f32::from(self.inicio.y)
    }

    /// Cuántas de las demás quedan por encima del centro de la fila que flota.
    fn destino(&self) -> usize {
        let centro = self.arriba() + self.propio().alto / 2.0;
        let mut y = self.bloques.first().map_or(0.0, |b| b.arriba);
        let mut encima = 0;
        for bloque in self.bloques.iter().filter(|b| b.id != self.id) {
            if y + bloque.alto / 2.0 < centro {
                encima += 1;
            }
            y += bloque.alto;
        }
        encima
    }

    fn orden(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.bloques.iter().filter(|b| b.id != self.id).map(|b| b.id.clone()).collect();
        ids.insert(self.destino().min(ids.len()), self.id.clone());
        ids
    }

    fn sin_cambios(&self, orden: &[String]) -> bool {
        self.bloques.iter().map(|b| &b.id).eq(orden.iter())
    }
}

impl PantallaHoy {
    /// Ratón abajo en el asa (fuera del modo selección, donde no hay asa).
    pub(super) fn pulsar_asa(&mut self, id: &str, raton: Point<Pixels>, cx: &mut Context<Self>) {
        self.arrastre = Arrastre::nuevo(id, raton, &self.medidas);
        cx.notify();
    }

    fn mover_arrastre(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        // Si el botón se soltó fuera de la ventana, se suelta aquí.
        if e.pressed_button != Some(MouseButton::Left) {
            self.soltar(cx);
            return;
        }
        if let Some(arrastre) = self.arrastre.as_mut() {
            arrastre.mover(e.position);
            if arrastre.activo {
                self.cancelar_pulsacion();
                cx.notify();
            }
        }
    }

    fn soltar(&mut self, cx: &mut Context<Self>) {
        let Some(arrastre) = self.arrastre.take() else {
            return;
        };
        cx.notify();
        if !arrastre.activo {
            return;
        }
        let orden = arrastre.orden();
        if !arrastre.sin_cambios(&orden) {
            self.cambiar(cx, |e| {
                e.poner_orden_hoy(OrdenHoy::Manual);
                e.cambiar_orden(&orden);
            });
        }
    }
}

/// Bloque de una tarea en la lista: la fila con su divisor, medido.
pub(super) fn bloque(v: &Vista, tarea: &Tarea, con_divisor: bool, cx: &Context<PantallaHoy>) -> impl IntoElement {
    div()
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .child(fila::tarea(v, tarea, cx))
        .when(con_divisor, |d| d.child(divisor(&v.tema)))
        .child(v.pantalla.medidas.medir(&tarea.id))
}

/// Capa del arrastre: sigue al ratón por toda la ventana y dibuja la fila que flota.
pub(super) fn capa(v: &Vista, cx: &Context<PantallaHoy>) -> Option<AnyElement> {
    let arrastre = v.pantalla.arrastre.as_ref()?;
    let mut capa = div().child(oyente(cx));
    if arrastre.activo {
        let tareas = v.tareas();
        let ultima = tareas.last().map(|t| t.id.clone());
        if let Some(tarea) = tareas.into_iter().find(|t| t.id == arrastre.id) {
            let flotante = div()
                .absolute()
                .left(px(arrastre.izquierda))
                .top(px(arrastre.arriba()))
                .w(px(arrastre.ancho))
                .flex()
                .flex_col()
                .bg(v.tema.panel)
                .shadow(elevacion_6())
                .child(fila::tarea(v, tarea, cx))
                .when(ultima.as_deref() != Some(tarea.id.as_str()), |d| d.child(divisor(&v.tema)))
                // Tapa la fila para que no se resalte bajo el ratón, como en Flutter.
                .child(div().absolute().inset_0().occlude());
            capa = capa.child(flotante);
        }
    }
    Some(deferred(anchored().position(point(px(0.0), px(0.0))).child(capa)).with_priority(PRIORIDAD).into_any_element())
}

/// Escucha el ratón en toda la ventana mientras el asa está pulsada.
fn oyente(cx: &Context<PantallaHoy>) -> impl IntoElement {
    let pantalla = cx.weak_entity();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let movida = pantalla.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, fase, _, cx| {
                if fase == DispatchPhase::Bubble {
                    let _ = movida.update(cx, |p, cx| p.mover_arrastre(e, cx));
                }
            });
            let soltada = pantalla.clone();
            window.on_mouse_event(move |e: &MouseUpEvent, fase, _, cx| {
                if fase == DispatchPhase::Bubble && e.button == MouseButton::Left {
                    let _ = soltada.update(cx, |p, cx| p.soltar(cx));
                }
            });
        },
    )
    .size(px(1.0))
}

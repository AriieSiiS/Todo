//! El asa, la copia flotante y lo que hace el ratón al arrastrar y soltar.

use super::*;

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

pub(super) fn mover<P: ConLista>(p: &mut P, e: &MouseMoveEvent, cx: &mut Context<P>) {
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

pub(super) fn soltar<P: ConLista>(p: &mut P, cx: &mut Context<P>) {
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
pub(super) fn terminar<P: ConLista>(p: &mut P, cx: &mut Context<P>) {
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
